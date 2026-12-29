// SPDX-License-Identifier: Apache-2.0

//! Fixed-capacity, zero-allocation ring buffer for [`FrameSample`] telemetry.

use frameline_core::FrameSample;

/// Pre-allocated FIFO ring buffer backed by `Box<[FrameSample]>`.
///
/// Performance invariant: after construction, `push`, `try_push`, `pop`, and `drain_into`
/// perform **zero** heap allocations and never shift elements (`O(1)` per sample).
#[derive(Debug, Clone)]
pub struct FrameRingBuffer {
    buf: Box<[FrameSample]>,
    head: usize,
    len: usize,
    pushed_total: u64,
    dropped_total: u64,
}

impl FrameRingBuffer {
    /// Allocates a new ring buffer with fixed `capacity` (clamped to at least `1`).
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        let buf = vec![FrameSample::default(); cap].into_boxed_slice();
        Self {
            buf,
            head: 0,
            len: 0,
            pushed_total: 0,
            dropped_total: 0,
        }
    }

    /// Maximum number of samples held without overwriting.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Current number of buffered samples.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if no samples are buffered.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns `true` if the buffer is at capacity.
    #[inline]
    pub fn is_full(&self) -> bool {
        self.len == self.buf.len()
    }

    /// Total number of push attempts accepted (including overwriting pushes).
    #[inline]
    pub fn pushed_total(&self) -> u64 {
        self.pushed_total
    }

    /// Total number of samples lost due to ring overflow.
    #[inline]
    pub fn dropped_total(&self) -> u64 {
        self.dropped_total
    }

    /// Clears buffered samples without deallocating storage or resetting lifetime counters.
    #[inline]
    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
    }

    /// Clears buffered samples and resets `pushed_total` and `dropped_total` to `0`.
    #[inline]
    pub fn reset_counters(&mut self) {
        self.head = 0;
        self.len = 0;
        self.pushed_total = 0;
        self.dropped_total = 0;
    }

    /// Pushes `sample` onto the tail, overwriting the oldest sample if full.
    ///
    /// Returns `true` if stored without overwriting, or `false` if the oldest sample was evicted
    /// (incrementing `dropped_total`). Never allocates.
    #[inline]
    pub fn push(&mut self, sample: FrameSample) -> bool {
        let cap = self.buf.len();
        self.pushed_total = self.pushed_total.saturating_add(1);
        if self.len == cap {
            self.buf[self.head] = sample;
            self.head += 1;
            if self.head == cap {
                self.head = 0;
            }
            self.dropped_total = self.dropped_total.saturating_add(1);
            false
        } else {
            let mut tail = self.head + self.len;
            if tail >= cap {
                tail -= cap;
            }
            self.buf[tail] = sample;
            self.len += 1;
            true
        }
    }

    /// Pushes `sample` only if space is available (does not overwrite oldest).
    ///
    /// Returns `true` if stored, or `false` if full (incrementing `dropped_total`). Never allocates.
    #[inline]
    pub fn try_push(&mut self, sample: FrameSample) -> bool {
        let cap = self.buf.len();
        if self.len == cap {
            self.dropped_total = self.dropped_total.saturating_add(1);
            return false;
        }
        let mut tail = self.head + self.len;
        if tail >= cap {
            tail -= cap;
        }
        self.buf[tail] = sample;
        self.len += 1;
        self.pushed_total = self.pushed_total.saturating_add(1);
        true
    }

    /// Pops the oldest buffered sample, if any. Never allocates.
    #[inline]
    pub fn pop(&mut self) -> Option<FrameSample> {
        if self.len == 0 {
            return None;
        }
        let sample = self.buf[self.head];
        self.head += 1;
        if self.head == self.buf.len() {
            self.head = 0;
        }
        self.len -= 1;
        Some(sample)
    }

    /// Drains up to `out.len()` oldest samples into `out` in FIFO order.
    ///
    /// Uses at most two contiguous slice copies. Never allocates.
    #[inline]
    pub fn drain_into(&mut self, out: &mut [FrameSample]) -> usize {
        let to_copy = self.len.min(out.len());
        if to_copy == 0 {
            return 0;
        }
        let cap = self.buf.len();
        let first_len = to_copy.min(cap - self.head);
        out[..first_len].copy_from_slice(&self.buf[self.head..self.head + first_len]);
        let second_len = to_copy - first_len;
        if second_len > 0 {
            out[first_len..to_copy].copy_from_slice(&self.buf[..second_len]);
        }
        let mut new_head = self.head + to_copy;
        if new_head >= cap {
            new_head -= cap;
        }
        self.head = new_head;
        self.len -= to_copy;
        to_copy
    }

    /// Copies up to `out.len()` oldest samples into `out` without removing them. Never allocates.
    #[inline]
    pub fn copy_to_slice(&self, out: &mut [FrameSample]) -> usize {
        let to_copy = self.len.min(out.len());
        if to_copy == 0 {
            return 0;
        }
        let cap = self.buf.len();
        let first_len = to_copy.min(cap - self.head);
        out[..first_len].copy_from_slice(&self.buf[self.head..self.head + first_len]);
        let second_len = to_copy - first_len;
        if second_len > 0 {
            out[first_len..to_copy].copy_from_slice(&self.buf[..second_len]);
        }
        to_copy
    }
}
