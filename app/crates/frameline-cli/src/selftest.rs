// SPDX-License-Identifier: Apache-2.0

//! Offline core math, statistics, PCIe link, and IPC v1 protocol self-tests.

use frameline_core::ipc::{
    IPC_VERSION, IpcCommand, IpcError, IpcResponseBody, RequestEnvelope, ResponseEnvelope,
    decode_response_frame, encode_frame,
};
use frameline_core::pcie::{
    DualGpuLinkRequest, PcieVerdict, evaluate_dual_gpu_link, sharpness_pct_to_gamescope,
};
use frameline_core::stats::{
    ComparisonInput, ComparisonVerdict, OutlierFilter, compute_frame_stats_filtered,
    evaluate_paired_comparison, harmonic_avg_fps,
};
use serde::{Deserialize, Serialize};

/// Single check entry produced by [`run_self_test`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfTestCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

/// Complete offline self-test report for `frameline bench self-test`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfTestReport {
    pub passed: bool,
    pub checks: Vec<SelfTestCheck>,
    pub note: String,
}

/// Executes deterministic offline checks over `frameline-core` math and IPC v1 framing.
pub fn run_self_test() -> SelfTestReport {
    let mut checks = Vec::new();

    // 1. PCIe Gen 3 x4 4K 8 B/px @ 60 FPS -> ~19.15 ms hard overflow.
    let req = DualGpuLinkRequest::new(3, 4, 3840, 2160, 8, 60.0);
    let pcie = evaluate_dual_gpu_link(&req);
    let pcie_ok = pcie.verdict == PcieVerdict::HardOverflow
        && (pcie.serialization_ms - 19.15).abs() < 0.05;
    checks.push(SelfTestCheck {
        name: "dual_gpu_pcie3_x4_4k".to_string(),
        passed: pcie_ok,
        detail: format!(
            "{:.2} ms ({:?}; budget {:.2} ms)",
            pcie.serialization_ms, pcie.verdict, pcie.frame_budget_ms
        ),
    });

    // 2. Harmonic average FPS: [10, 20, 30] ms -> 50.0 FPS.
    let harm = harmonic_avg_fps(&[10.0, 20.0, 30.0]).unwrap_or(0.0);
    checks.push(SelfTestCheck {
        name: "harmonic_avg_fps".to_string(),
        passed: (harm - 50.0).abs() < 1e-9,
        detail: format!("{harm:.4} FPS (expected 50.0000)"),
    });

    // 3. Outlier filters remove an extreme spike while preserving raw stats.
    let mut samples = vec![16.0; 20];
    samples.push(250.0);
    let deci = compute_frame_stats_filtered(&samples, OutlierFilter::DeciPercentile);
    let iqr = compute_frame_stats_filtered(&samples, OutlierFilter::Iqr);
    let sigma = compute_frame_stats_filtered(&samples, OutlierFilter::ThreeSigma);
    let filters_ok = deci.as_ref().is_some_and(|r| r.removed_count > 0 && r.raw.count == 21)
        && iqr.as_ref().is_some_and(|r| r.removed_count >= 1 && r.raw.count == 21)
        && sigma.as_ref().is_some_and(|r| r.removed_count >= 1 && r.raw.count == 21);
    checks.push(SelfTestCheck {
        name: "outlier_filters_all_three".to_string(),
        passed: filters_ok,
        detail: format!(
            "removed: deci={}, iqr={}, 3sigma={}",
            deci.map(|r| r.removed_count).unwrap_or(0),
            iqr.map(|r| r.removed_count).unwrap_or(0),
            sigma.map(|r| r.removed_count).unwrap_or(0)
        ),
    });

    // 4. Paired Student-t 95% CI claim gating (Verified & Mixed/Trade-off).
    let verified = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![6.0, 5.5, 6.2, 5.8, 6.5],
        low_1pct_delta_pct: 1.0,
        added_latency_ms: 0.2,
    });
    let mixed = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![8.0, 7.5, 8.2, 7.8, 8.5],
        low_1pct_delta_pct: -7.0,
        added_latency_ms: 0.5,
    });
    let ci_ok = verified
        .as_ref()
        .is_some_and(|r| r.verdict == ComparisonVerdict::Verified)
        && mixed
            .as_ref()
            .is_some_and(|r| r.verdict == ComparisonVerdict::MixedTradeOff);
    checks.push(SelfTestCheck {
        name: "paired_student_t_ci_gating".to_string(),
        passed: ci_ok,
        detail: format!(
            "verified={:?}, mixed={:?}",
            verified.map(|r| r.verdict),
            mixed.map(|r| r.verdict)
        ),
    });

    // 5. IPC v1 framing round-trip + version mismatch rejection.
    let req_env = RequestEnvelope::new(1, IpcCommand::Healthcheck);
    let resp_env = ResponseEnvelope {
        v: IPC_VERSION,
        id: 1,
        result: IpcResponseBody::Ok {
            session_id: None,
            effective_tier: None,
            applied: Vec::new(),
            skipped: Vec::new(),
            conflicts: Vec::new(),
            plan: None,
            dual_gpu: None,
            payload: None,
        },
    };
    let bad_env = ResponseEnvelope {
        v: IPC_VERSION + 1,
        id: 1,
        result: resp_env.result.clone(),
    };
    let ipc_ok = encode_frame(&req_env).is_ok()
        && encode_frame(&resp_env)
            .and_then(|f| decode_response_frame(&f))
            .is_ok_and(|d| d.v == IPC_VERSION && d.id == 1)
        && encode_frame(&bad_env)
            .and_then(|f| decode_response_frame(&f))
            .is_err_and(|e| e == IpcError::VersionMismatch(IPC_VERSION + 1));
    checks.push(SelfTestCheck {
        name: "ipc_v1_frame_and_version_gate".to_string(),
        passed: ipc_ok,
        detail: format!("IPC_VERSION={IPC_VERSION}; rejects v={}", IPC_VERSION + 1),
    });

    // 6. Sharpness canonical mapping (0..=100 -> gamescope 20..=0).
    let sharp_ok = sharpness_pct_to_gamescope(0) == 20
        && sharpness_pct_to_gamescope(50) == 10
        && sharpness_pct_to_gamescope(100) == 0;
    checks.push(SelfTestCheck {
        name: "gamescope_sharpness_scale".to_string(),
        passed: sharp_ok,
        detail: "0->20, 50->10, 100->0".to_string(),
    });

    let passed = checks.iter().all(|c| c.passed);
    SelfTestReport {
        passed,
        checks,
        note: "Offline core math and IPC v1 protocol checks only; live ETW/sysfs/Metal capture, FFT soak, and hardware checks require live system runs.".to_string(),
    }
}
