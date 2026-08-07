//! Integration tests for progress reporting.

use nostdio::*;

#[test]
fn closure_progress() {
    let mut count = 0u32;
    let mut p = |_done: u64, _total: u64| -> bool {
        count += 1;
        true
    };
    assert!(p.report(0, 100));
    assert!(p.report(50, 100));
    assert!(p.report(100, 100));
    assert_eq!(count, 3);
}

#[test]
fn closure_cancellation() {
    let mut p = |done: u64, total: u64| -> bool { done < total };
    assert!(p.report(0, 10));
    assert!(p.report(5, 10));
    assert!(!p.report(10, 10));
}

#[test]
fn no_progress_always_continues() {
    let mut np = NoProgress;
    assert!(np.report(0, 0));
    assert!(np.report(999, 999));
}
