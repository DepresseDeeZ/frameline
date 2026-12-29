// SPDX-License-Identifier: Apache-2.0

//! Integration test verifying strictly **0 heap allocations** in the ring buffer and
//! `MetricsBackend::drain_batch` hot paths.
//!
//! Lives in its own integration test binary with a single `#[test]` so no parallel test
//! threads pollute the global counting allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use frameline_core::{CaptureOpts, FrameSample, FrameType, MetricsBackend, TargetFilter};
use frameline_metrics::{
    FrameRingBuffer, LinuxProcSysfsBackend, MacosReadOnlyBackend, ReplayFixtureBackend,
};

struct CountingAllocator;

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

#[allow(unsafe_code)]
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn sample(idx: u64) -> FrameSample {
    FrameSample {
        present_ts_ns: idx * 16_666_667,
        frame_ms: 16.666_667,
        display_ms: 16.666_667,
        gpu_busy_ms: 12.0,
        cpu_busy_ms: 6.0,
        cpu_wait_ms: 4.0,
        gpu_wait_ms: 1.0,
        pc_latency_ms: Some(28.0),
        frame_type: FrameType::Application,
        dropped: false,
        layer_index: 0,
    }
}

#[test]
fn hot_path_push_and_drain_perform_zero_heap_allocations() {
    // Pre-allocate all structures outside the measured hot path.
    let mut ring = FrameRingBuffer::new(256);
    let mut out = [FrameSample::default(); 64];

    let fixture: Vec<FrameSample> = (0..512).map(sample).collect();
    let mut replay = ReplayFixtureBackend::from_samples(fixture);
    let opts = CaptureOpts {
        ring_capacity: 128,
        ..CaptureOpts::default()
    };
    replay
        .start_capture(TargetFilter::default(), opts.clone())
        .expect("replay start");

    let mut linux = LinuxProcSysfsBackend::new();
    linux
        .start_capture(TargetFilter::default(), opts.clone())
        .expect("linux start");

    let mut macos = MacosReadOnlyBackend::new(None);
    macos
        .start_capture(TargetFilter::default(), opts)
        .expect("macos start");

    // Measure strictly the hot path.
    ALLOC_COUNT.store(0, Ordering::SeqCst);
    COUNTING.store(true, Ordering::SeqCst);

    // Ring buffer push (including wrap + overwrite), pop, copy, and drain_into.
    for i in 0..1024u64 {
        let _ = ring.push(sample(i));
    }
    let mut total_ring_drained = 0usize;
    if ring.pop().is_some() {
        total_ring_drained += 1;
    }
    let _ = ring.copy_to_slice(&mut out);
    loop {
        let n = ring.drain_into(&mut out);
        if n == 0 {
            break;
        }
        total_ring_drained += n;
    }
    for i in 0..100u64 {
        let _ = ring.try_push(sample(i));
    }
    let _ = ring.drain_into(&mut out);

    // ReplayFixtureBackend drain_batch hot path.
    let mut replay_drained = 0usize;
    loop {
        let n = replay.drain_batch(&mut out);
        if n == 0 {
            break;
        }
        replay_drained += n;
    }

    // LinuxProcSysfsBackend push + drain_batch hot path.
    for i in 0..64u64 {
        let _ = linux.push_sample(sample(i));
    }
    let linux_drained = linux.drain_batch(&mut out);

    // MacosReadOnlyBackend drain_batch hot path.
    let macos_drained = macos.drain_batch(&mut out);

    COUNTING.store(false, Ordering::SeqCst);
    let allocs = ALLOC_COUNT.load(Ordering::SeqCst);

    assert_eq!(allocs, 0, "expected 0 heap allocations in hot path, got {allocs}");
    assert_eq!(total_ring_drained, 256);
    assert_eq!(ring.dropped_total(), 768);
    assert_eq!(replay_drained, 512);
    assert_eq!(linux_drained, 64);
    assert_eq!(macos_drained, 0);

    let health = replay.stop_capture().expect("replay stop");
    assert_eq!(health.frames_captured, 512);
    assert_eq!(health.lost_events, 0);
}
