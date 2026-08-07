//! Integration tests for the generic in-memory cursor.

use nostdio::*;

const EMPTY_CURSOR: Cursor<[u8; 0]> = Cursor::new([]);

#[test]
fn cursor_construction_is_const() {
    assert_eq!(EMPTY_CURSOR.position(), 0);
    assert!(EMPTY_CURSOR.get_ref().is_empty());
}

#[test]
fn cursor_reads_exactly() {
    let data = [1, 2, 3, 4];
    let mut cursor = Cursor::new(&data);
    let mut buf = [0u8; 4];

    cursor.read_exact(&mut buf).unwrap();

    assert_eq!(buf, [1, 2, 3, 4]);
    assert_eq!(cursor.position(), 4);
}

#[test]
fn cursor_reads_partially() {
    let data = [1, 2, 3, 4];
    let mut cursor = Cursor::new(&data);
    let mut buf = [0u8; 2];

    cursor.read_exact(&mut buf).unwrap();

    assert_eq!(buf, [1, 2]);
    assert_eq!(cursor.fill_buf().unwrap(), &[3, 4]);
}

#[test]
fn cursor_reports_eof() {
    let data = [1, 2];
    let mut cursor = Cursor::new(&data);
    let mut buf = [0u8; 4];

    assert!(cursor.read_exact(&mut buf).is_err());
}

#[test]
fn cursor_seeks_from_start() {
    let data = [10, 20, 30];
    let mut cursor = Cursor::new(&data);
    cursor.read_exact(&mut [0u8; 2]).unwrap();

    cursor.seek(SeekFrom::Start(0)).unwrap();

    assert_eq!(cursor.position(), 0);
}

#[test]
fn cursor_seeks_forward_from_current_position() {
    let data = [0u8; 10];
    let mut cursor = Cursor::new(&data);

    cursor.seek(SeekFrom::Current(5)).unwrap();

    assert_eq!(cursor.position(), 5);
}

#[test]
fn cursor_seeks_backward_from_current_position() {
    let data = [0u8; 10];
    let mut cursor = Cursor::new(&data);
    cursor.seek(SeekFrom::Start(5)).unwrap();

    cursor.seek(SeekFrom::Current(-3)).unwrap();

    assert_eq!(cursor.position(), 2);
}

#[test]
fn cursor_seeks_from_end() {
    let data = [0u8; 10];
    let mut cursor = Cursor::new(&data);

    cursor.seek(SeekFrom::End(-2)).unwrap();

    assert_eq!(cursor.position(), 8);
}

#[test]
fn cursor_can_seek_past_end() {
    let data = [0u8; 4];
    let mut cursor = Cursor::new(&data);

    assert_eq!(cursor.seek(SeekFrom::Start(100)).unwrap(), 100);
    assert!(cursor.fill_buf().unwrap().is_empty());
    assert_eq!(cursor.read(&mut [0u8; 1]).unwrap(), 0);
}

#[test]
fn cursor_rejects_negative_and_overflowing_seeks() {
    let data = [0u8; 4];
    let mut cursor = Cursor::new(&data);

    assert!(cursor.seek(SeekFrom::Current(-1)).is_err());
    assert!(cursor.seek(SeekFrom::Current(i64::MIN)).is_err());
    assert!(cursor.seek(SeekFrom::End(i64::MIN)).is_err());

    cursor.set_position(u64::MAX);
    assert!(cursor.seek(SeekFrom::Current(1)).is_err());
}

#[test]
fn cursor_clone_has_an_independent_position() {
    let data = [1, 2, 3, 4];
    let mut cursor = Cursor::new(&data);
    cursor.seek(SeekFrom::Start(2)).unwrap();
    let mut clone = cursor;
    let mut buf = [0u8; 2];

    clone.read_exact(&mut buf).unwrap();

    assert_eq!(buf, [3, 4]);
    assert_eq!(clone.position(), 4);
    assert_eq!(cursor.position(), 2);
}

#[test]
fn cursor_exposes_its_storage() {
    let mut cursor = Cursor::new(vec![1, 2]);

    assert_eq!(cursor.get_ref(), &[1, 2]);
    cursor.get_mut().push(3);
    cursor.set_position(1);

    assert_eq!(cursor.position(), 1);
    assert_eq!(cursor.into_inner(), [1, 2, 3]);
}

#[test]
fn cursor_default_and_empty_storage() {
    let empty = Cursor::new(&[] as &[u8]);
    assert!(empty.get_ref().is_empty());

    let default = Cursor::<Vec<u8>>::default();
    assert!(default.get_ref().is_empty());
    assert_eq!(default.position(), 0);
}

#[test]
fn cursor_exact_read_failure_preserves_output_and_moves_to_eof() {
    let data = [1, 2, 3, 4];
    let mut cursor = Cursor::new(&data);
    cursor.set_position(2);
    let mut buf = [0xAA; 3];

    assert!(cursor.read_exact(&mut buf).is_err());
    assert_eq!(buf, [0xAA; 3]);
    assert_eq!(cursor.position(), 4);
}

#[test]
fn cursor_supports_bulk_and_buffered_reads() {
    let mut cursor = Cursor::new(b"hello");
    cursor.consume(1);
    assert_eq!(cursor.fill_buf().unwrap(), b"ello");

    let mut bytes = vec![b'>'];
    assert_eq!(cursor.read_to_end(&mut bytes).unwrap(), 4);
    assert_eq!(bytes, b">ello");
    assert_eq!(cursor.position(), 5);

    let mut cursor = Cursor::new("hé".as_bytes());
    let mut string = String::from(">");
    assert_eq!(cursor.read_to_string(&mut string).unwrap(), 3);
    assert_eq!(string, ">hé");
}

#[test]
fn cursor_rejects_invalid_utf8_without_advancing() {
    let mut cursor = Cursor::new(&[0xFF]);
    let mut string = String::new();

    let error = cursor.read_to_string(&mut string).unwrap_err();

    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::InvalidData);
    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(string.is_empty());
    assert_eq!(cursor.position(), 0);
}

#[test]
fn cursor_reads_vectored() {
    let mut cursor = Cursor::new([1, 2, 3, 4]);
    let mut first = [0; 2];
    let mut second = [0; 3];
    let mut bufs = [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)];

    assert_eq!(cursor.read_vectored(&mut bufs).unwrap(), 4);
    assert_eq!(first, [1, 2]);
    assert_eq!(second, [3, 4, 0]);
    assert_eq!(cursor.position(), 4);
}

#[test]
fn cursor_seek_conveniences_update_position() {
    let mut cursor = Cursor::new([0; 4]);
    cursor.seek(SeekFrom::Start(2)).unwrap();

    cursor.seek_relative(1).unwrap();
    assert_eq!(cursor.position(), 3);

    cursor.rewind().unwrap();
    assert_eq!(cursor.position(), 0);
}

#[test]
fn borrowed_vec_cursor_writes_and_reads_back() {
    let mut buf = Vec::new();
    let mut cursor = Cursor::new(&mut buf);
    assert_eq!(cursor.write(b"h").unwrap(), 1);
    assert_eq!(
        cursor
            .write_vectored(&[IoSlice::new(b"e"), IoSlice::new(b"l")])
            .unwrap(),
        2
    );
    cursor.write_all(b"lo").unwrap();
    cursor.flush().unwrap();
    cursor.seek(SeekFrom::Start(0)).unwrap();
    let mut out = [0u8; 5];

    cursor.read_exact(&mut out).unwrap();

    assert_eq!(&out, b"hello");
}

#[test]
fn owned_vec_cursor_writes_and_returns_storage() {
    let mut cursor = Cursor::new(Vec::new());

    cursor.write_all(b"owned").unwrap();
    cursor.flush().unwrap();

    assert_eq!(cursor.into_inner(), b"owned");
}

#[test]
fn vec_cursor_grows_buffer() {
    let mut buf = Vec::new();
    {
        let mut cursor = Cursor::new(&mut buf);
        cursor.write_all(&[0u8; 100]).unwrap();
        assert_eq!(cursor.position(), 100);
    }
    assert_eq!(buf.len(), 100);
}

#[test]
fn vec_cursor_read_past_end_returns_eof() {
    let mut buf = vec![1, 2];
    let mut cursor = Cursor::new(&mut buf);
    cursor.seek(SeekFrom::Start(4)).unwrap();

    let mut out = [0u8; 1];
    assert_eq!(cursor.read(&mut out).unwrap(), 0);
    assert_eq!(cursor.position(), 4);
}

#[test]
fn vec_cursor_write_past_end_zero_fills_gap() {
    let mut cursor = Cursor::new(Vec::new());
    cursor.seek(SeekFrom::Start(3)).unwrap();

    cursor.write_all(&[7, 8]).unwrap();

    assert_eq!(cursor.position(), 5);
    assert_eq!(cursor.into_inner(), [0, 0, 0, 7, 8]);
}

#[test]
fn vec_cursor_write_position_overflow_matches_std_panic() {
    let mut cursor = Cursor::new(Vec::new());
    cursor.set_position(u64::MAX);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cursor.write(&[1])));
    assert!(result.is_err());
}

#[test]
fn vec_cursor_overwrites_existing_bytes() {
    let mut cursor = Cursor::new(Vec::new());
    cursor.write_all(b"aaaa").unwrap();
    cursor.seek(SeekFrom::Start(1)).unwrap();

    cursor.write_all(b"BB").unwrap();

    assert_eq!(cursor.into_inner(), b"aBBa");
}

#[test]
fn vec_cursor_writes_vectored() {
    let mut cursor = Cursor::new(Vec::new());
    let bufs = [IoSlice::new(b"ab"), IoSlice::new(b""), IoSlice::new(b"cd")];

    assert_eq!(cursor.write_vectored(&bufs).unwrap(), 4);
    assert_eq!(cursor.position(), 4);
    assert_eq!(cursor.into_inner(), b"abcd");
}

#[test]
fn cursor_stream_position_uses_seek_trait() {
    let mut cursor = Cursor::new(vec![0u8; 10]);
    cursor.seek(SeekFrom::End(-2)).unwrap();

    assert_eq!(cursor.position(), 8);
    assert_eq!(cursor.stream_position().unwrap(), 8);
}

#[test]
fn owned_array_cursor_has_fixed_capacity() {
    let mut cursor = Cursor::new([0u8; 4]);

    assert_eq!(cursor.write(b"hello").unwrap(), 4);
    cursor.flush().unwrap();
    assert_eq!(cursor.position(), 4);
    assert_eq!(cursor.get_ref(), b"hell");
    assert_eq!(cursor.write(b"!").unwrap(), 0);

    let error = cursor.write_all(b"!").unwrap_err();
    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::WriteZero);
    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);

    cursor.set_position(5);
    assert_eq!(cursor.write(b"!").unwrap(), 0);
}

#[test]
fn owned_array_cursor_writes_vectored_until_full() {
    let mut cursor = Cursor::new([0; 4]);
    let bufs = [IoSlice::new(b"ab"), IoSlice::new(b"cde")];

    assert_eq!(cursor.write_vectored(&bufs).unwrap(), 4);
    assert_eq!(cursor.position(), 4);
    assert_eq!(cursor.into_inner(), *b"abcd");
}

#[test]
fn borrowed_slice_cursor_writes_in_place() {
    let mut storage = [0u8; 4];
    {
        let mut cursor = Cursor::new(&mut storage[..]);
        assert_eq!(cursor.write(b"r").unwrap(), 1);
        assert_eq!(
            cursor
                .write_vectored(&[IoSlice::new(b"u"), IoSlice::new(b"s")])
                .unwrap(),
            2
        );
        cursor.write_all(b"t").unwrap();
        cursor.flush().unwrap();
    }

    assert_eq!(&storage, b"rust");
}

#[test]
fn boxed_slice_cursor_writes_in_place() {
    let mut cursor = Cursor::new(Box::<[u8]>::from([0u8; 4]));

    assert_eq!(cursor.write(b"d").unwrap(), 1);
    assert_eq!(
        cursor
            .write_vectored(&[IoSlice::new(b"a"), IoSlice::new(b"t")])
            .unwrap(),
        2
    );
    cursor.write_all(b"a").unwrap();
    cursor.flush().unwrap();

    assert_eq!(cursor.into_inner().as_ref(), b"data");
}
