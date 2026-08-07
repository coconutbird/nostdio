//! Integration tests for reading helpers.

use nostdio::*;

#[test]
fn null_terminated_basic() {
    assert_eq!(read_null_terminated_string(b"hello\0world"), "hello");
}

#[test]
fn null_terminated_no_null() {
    assert_eq!(read_null_terminated_string(b"no null"), "no null");
}

#[test]
fn null_terminated_leading_null() {
    assert_eq!(read_null_terminated_string(b"\0rest"), "");
}

#[test]
fn null_terminated_empty() {
    assert_eq!(read_null_terminated_string(b""), "");
}

#[test]
fn null_terminated_all_nulls() {
    assert_eq!(read_null_terminated_string(b"\0\0\0"), "");
}

#[test]
fn null_terminated_invalid_utf8() {
    let data = [0xFF, 0xFE, 0x00];
    let s = read_null_terminated_string(&data);
    assert!(s.contains('\u{FFFD}')); // replacement character
    assert!(!s.contains('\0'));
}
