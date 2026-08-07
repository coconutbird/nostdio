//! Integration tests for read-only and mutable cursors.

use nostdio::*;

#[test]
fn slice_cursor_read_exact() {
    let data = [1, 2, 3, 4];
    let mut cur = SliceCursor::new(&data);
    let mut buf = [0u8; 4];
    cur.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [1, 2, 3, 4]);
    assert_eq!(cur.position(), 4);
}

#[test]
fn slice_cursor_read_partial() {
    let data = [1, 2, 3, 4];
    let mut cur = SliceCursor::new(&data);
    let mut buf = [0u8; 2];
    cur.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [1, 2]);
    assert_eq!(cur.remaining(), &[3, 4]);
}

#[test]
fn slice_cursor_read_eof() {
    let data = [1, 2];
    let mut cur = SliceCursor::new(&data);
    let mut buf = [0u8; 4];
    assert!(cur.read_exact(&mut buf).is_err());
}

#[test]
fn slice_cursor_seek_start() {
    let data = [10, 20, 30];
    let mut cur = SliceCursor::new(&data);
    cur.read_exact(&mut [0u8; 2]).unwrap();
    cur.seek(SeekFrom::Start(0)).unwrap();
    assert_eq!(cur.position(), 0);
}

#[test]
fn slice_cursor_seek_current_forward() {
    let data = [0u8; 10];
    let mut cur = SliceCursor::new(&data);
    cur.seek(SeekFrom::Current(5)).unwrap();
    assert_eq!(cur.position(), 5);
}

#[test]
fn slice_cursor_seek_current_backward() {
    let data = [0u8; 10];
    let mut cur = SliceCursor::new(&data);
    cur.seek(SeekFrom::Start(5)).unwrap();
    cur.seek(SeekFrom::Current(-3)).unwrap();
    assert_eq!(cur.position(), 2);
}

#[test]
fn slice_cursor_seek_end() {
    let data = [0u8; 10];
    let mut cur = SliceCursor::new(&data);
    cur.seek(SeekFrom::End(-2)).unwrap();
    assert_eq!(cur.position(), 8);
}

#[test]
fn slice_cursor_seek_past_end() {
    let data = [0u8; 4];
    let mut cur = SliceCursor::new(&data);
    assert!(cur.seek(SeekFrom::Start(100)).is_err());
}

#[test]
fn slice_cursor_seek_negative_overflow() {
    let data = [0u8; 4];
    let mut cur = SliceCursor::new(&data);
    assert!(cur.seek(SeekFrom::Current(-1)).is_err());
    assert!(cur.seek(SeekFrom::Current(i64::MIN)).is_err());
    assert!(cur.seek(SeekFrom::End(i64::MIN)).is_err());
}

#[test]
fn slice_cursor_clone() {
    let data = [1, 2, 3, 4];
    let mut cur = SliceCursor::new(&data);
    cur.seek(SeekFrom::Start(2)).unwrap();
    let mut clone = cur.clone();
    assert_eq!(clone.position(), 2);
    let mut buf = [0u8; 2];
    clone.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [3, 4]);
    // original unchanged
    assert_eq!(cur.position(), 2);
}

#[test]
fn slice_cursor_empty() {
    let data: &[u8] = &[];
    let cur = SliceCursor::new(data);
    assert!(cur.is_empty());
    assert_eq!(cur.len(), 0);
    assert_eq!(cur.remaining().len(), 0);
}

#[test]
fn mut_cursor_write_and_read_back() {
    let mut buf = Vec::new();
    let mut cur = MutCursor::new(&mut buf);
    cur.write_all(b"hello").unwrap();
    cur.seek(SeekFrom::Start(0)).unwrap();
    let mut out = [0u8; 5];
    cur.read_exact(&mut out).unwrap();
    assert_eq!(&out, b"hello");
}

#[test]
fn mut_cursor_grows_buffer() {
    let mut buf = Vec::new();
    {
        let mut cur = MutCursor::new(&mut buf);
        cur.write_all(&[0u8; 100]).unwrap();
        assert_eq!(cur.position(), 100);
    }
    assert_eq!(buf.len(), 100);
}

#[test]
fn mut_cursor_read_past_end_returns_eof() {
    let mut buf = vec![1, 2];
    let mut cur = MutCursor::new(&mut buf);
    cur.seek(SeekFrom::Start(4)).unwrap();

    let mut out = [0u8; 1];
    assert_eq!(cur.read(&mut out).unwrap(), 0);
    assert_eq!(cur.position(), 4);
}

#[test]
fn mut_cursor_write_past_end_zero_fills_gap() {
    let mut buf = Vec::new();
    {
        let mut cur = MutCursor::new(&mut buf);
        cur.seek(SeekFrom::Start(3)).unwrap();
        cur.write_all(&[7, 8]).unwrap();
        assert_eq!(cur.position(), 5);
    }
    assert_eq!(buf, [0, 0, 0, 7, 8]);
}

#[test]
fn mut_cursor_write_position_overflow_is_an_error() {
    let mut buf = Vec::new();
    let mut cur = MutCursor::new(&mut buf);
    cur.seek(SeekFrom::Start(usize::MAX as u64)).unwrap();
    assert!(cur.write(&[1]).is_err());
}

#[test]
fn mut_cursor_overwrite() {
    let mut buf = Vec::new();
    let mut cur = MutCursor::new(&mut buf);
    cur.write_all(b"aaaa").unwrap();
    cur.seek(SeekFrom::Start(1)).unwrap();
    cur.write_all(b"BB").unwrap();
    assert_eq!(&buf, b"aBBa");
}

#[test]
fn mut_cursor_seek_and_position() {
    let mut buf = vec![0u8; 10];
    let mut cur = MutCursor::new(&mut buf);
    cur.seek(SeekFrom::End(-2)).unwrap();
    assert_eq!(cur.position(), 8);
    assert_eq!(cur.stream_position().unwrap(), 8);
}

#[test]
fn mut_cursor_read_eof() {
    let mut buf = vec![1, 2];
    let mut cur = MutCursor::new(&mut buf);
    cur.seek(SeekFrom::Start(2)).unwrap();
    let mut out = [0u8; 1];
    let n = cur.read(&mut out).unwrap();
    assert_eq!(n, 0);
}
