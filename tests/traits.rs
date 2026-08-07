//! Integration tests for the core I/O traits.

use nostdio::*;

#[test]
fn unexpected_eof_helper() {
    let err = unexpected_eof();
    assert!(is_unexpected_eof(&err));
}

#[test]
fn invalid_seek_is_not_eof() {
    let err = invalid_seek();
    assert!(!is_unexpected_eof(&err));
}

#[test]
fn read_slice_impl() {
    let data: &[u8] = &[1, 2, 3, 4, 5];
    let mut slice = data;
    let mut buf = [0u8; 3];
    slice.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [1, 2, 3]);
    // slice has advanced
    assert_eq!(slice.len(), 2);
}

#[test]
fn read_slice_eof() {
    let data: &[u8] = &[1];
    let mut slice = data;
    let mut buf = [0u8; 5];
    assert!(slice.read_exact(&mut buf).is_err());
}

#[test]
fn write_vec_impl() {
    let mut v = Vec::new();
    v.write_all(b"hello").unwrap();
    v.write_all(b" world").unwrap();
    assert_eq!(v, b"hello world");
}

#[test]
fn write_via_mut_ref() {
    let mut v = Vec::new();
    let w: &mut dyn Write = &mut v;
    w.write_all(b"test").unwrap();
    w.flush().unwrap();
    assert_eq!(v, b"test");
}

#[test]
fn read_via_mut_ref() {
    let data = [10, 20, 30];
    let mut cur = SliceCursor::new(&data);
    let r: &mut dyn Read = &mut cur;
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [10, 20]);
}
