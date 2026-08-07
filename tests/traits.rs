//! Integration tests for the core I/O traits.

use nostdio::*;
use std::collections::VecDeque;

struct ChunkedReader<'a> {
    remaining: &'a [u8],
    max_chunk: usize,
    calls: usize,
}

impl Read for ChunkedReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        self.calls += 1;
        let count = buf.len().min(self.remaining.len()).min(self.max_chunk);
        buf[..count].copy_from_slice(&self.remaining[..count]);
        self.remaining = &self.remaining[count..];
        Ok(count)
    }
}

struct ChunkedWriter {
    bytes: Vec<u8>,
    max_chunk: usize,
    calls: usize,
}

impl Write for ChunkedWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        self.calls += 1;
        let count = buf.len().min(self.max_chunk);
        self.bytes.extend_from_slice(&buf[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

struct ZeroWriter;

impl Write for ZeroWriter {
    fn write(&mut self, _: &[u8]) -> Result<usize, IoError> {
        Ok(0)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

struct FailingIo;

impl Read for FailingIo {
    fn read(&mut self, _: &mut [u8]) -> Result<usize, IoError> {
        Err(invalid_seek())
    }
}

impl Write for FailingIo {
    fn write(&mut self, _: &[u8]) -> Result<usize, IoError> {
        Err(invalid_seek())
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Err(invalid_seek())
    }
}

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
fn interrupted_error_helper() {
    let err = interrupted();
    assert!(is_interrupted(&err));
    assert!(!is_unexpected_eof(&err));
}

#[test]
fn io_slice_groups_can_be_advanced() {
    let mut write_bufs = [IoSlice::new(b"ab"), IoSlice::new(b"cde")];
    let mut remaining = &mut write_bufs[..];

    IoSlice::advance_slices(&mut remaining, 3);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].as_ref(), b"de");

    IoSlice::advance_slices(&mut remaining, 2);
    assert!(remaining.is_empty());

    let mut first = [0, 1];
    let mut second = [2, 3, 4];
    {
        let mut read_bufs = [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)];
        let mut remaining = &mut read_bufs[..];

        IoSliceMut::advance_slices(&mut remaining, 3);
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].as_ref(), &[3, 4]);
        remaining[0].as_mut().copy_from_slice(&[8, 9]);
    }
    assert_eq!(first, [0, 1]);
    assert_eq!(second, [2, 8, 9]);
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
    let mut buf = [0xAA; 5];
    assert!(slice.read_exact(&mut buf).is_err());
    assert!(slice.is_empty());
    assert_eq!(buf, [0xAA; 5]);
}

#[test]
fn read_slice_supports_vectored_and_bulk_reads() {
    let mut slice = &b"abcdef"[..];
    let mut first = [0; 2];
    let mut second = [0; 3];
    let mut bufs = [
        IoSliceMut::new(&mut []),
        IoSliceMut::new(&mut first),
        IoSliceMut::new(&mut second),
    ];

    assert_eq!(slice.read_vectored(&mut bufs).unwrap(), 5);
    assert_eq!(&first, b"ab");
    assert_eq!(&second, b"cde");

    let mut tail = Vec::new();
    assert_eq!(slice.read_to_end(&mut tail).unwrap(), 1);
    assert_eq!(tail, b"f");
    assert!(slice.is_empty());

    let mut text_source = "héllo".as_bytes();
    let mut text = String::from(">");
    assert_eq!(text_source.read_to_string(&mut text).unwrap(), 6);
    assert_eq!(text, ">héllo");
    assert!(text_source.is_empty());

    let mut invalid = &[0xFF][..];
    let error = invalid.read_to_string(&mut text).unwrap_err();
    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::InvalidData);
    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(invalid, &[0xFF]);
}

#[test]
fn read_exact_retries_partial_reads() {
    let mut reader = ChunkedReader {
        remaining: b"hello",
        max_chunk: 2,
        calls: 0,
    };
    let mut buf = [0u8; 5];

    reader.read_exact(&mut buf).unwrap();

    assert_eq!(&buf, b"hello");
    assert_eq!(reader.calls, 3);
    assert!(reader.remaining.is_empty());
}

#[test]
fn read_exact_propagates_reader_errors() {
    let error = FailingIo.read_exact(&mut [0u8; 1]).unwrap_err();
    assert!(!is_unexpected_eof(&error));
}

#[test]
fn write_vec_impl() {
    let mut v = Vec::new();
    v.write_all(b"hello").unwrap();
    assert_eq!(
        v.write_vectored(&[IoSlice::new(b" "), IoSlice::new(b"world")])
            .unwrap(),
        6
    );
    assert_eq!(v, b"hello world");
}

#[test]
fn write_all_retries_partial_writes() {
    let mut writer = ChunkedWriter {
        bytes: Vec::new(),
        max_chunk: 2,
        calls: 0,
    };

    writer.write_all(b"hello").unwrap();

    assert_eq!(writer.bytes, b"hello");
    assert_eq!(writer.calls, 3);
}

#[test]
fn write_all_rejects_zero_progress() {
    let error = ZeroWriter.write_all(b"x").unwrap_err();

    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::WriteZero);

    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
}

#[test]
fn write_all_propagates_writer_errors() {
    let error = FailingIo.write_all(b"x").unwrap_err();
    assert!(!is_unexpected_eof(&error));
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
    let mut cur = Cursor::new(&data);
    let r: &mut dyn Read = &mut cur;
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [10, 20]);
}

#[test]
fn seek_via_mut_ref() {
    let data = [10, 20, 30];
    let mut cur = Cursor::new(&data);
    let seeker: &mut dyn Seek = &mut cur;

    assert_eq!(seeker.seek(SeekFrom::Start(2)).unwrap(), 2);
    assert_eq!(cur.position(), 2);
}

#[test]
fn write_mut_slice_impl_advances_the_slice() {
    let mut storage = [0u8; 5];
    {
        let mut remaining = &mut storage[..];
        assert_eq!(remaining.write(b"ab").unwrap(), 2);
        remaining.write_all(b"c").unwrap();
        assert_eq!(
            remaining
                .write_vectored(&[IoSlice::new(b"d"), IoSlice::new(b"e")])
                .unwrap(),
            2
        );
        remaining.flush().unwrap();
        assert!(remaining.is_empty());
    }
    assert_eq!(&storage, b"abcde");

    let mut short_storage = [0u8; 2];
    let error = (&mut short_storage[..]).write_all(b"abc").unwrap_err();
    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::WriteZero);
    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
    assert_eq!(&short_storage, b"ab");
}

#[test]
fn boxed_io_impls_delegate_operations() {
    fn require_read<T: Read>() {}
    fn require_buf_read<T: BufRead>() {}
    fn require_seek<T: Seek>() {}
    fn require_write<T: Write>() {}

    require_read::<Box<dyn Read>>();
    require_buf_read::<Box<dyn BufRead>>();
    require_seek::<Box<dyn Seek>>();
    require_write::<Box<dyn Write>>();

    let mut reader: Box<dyn Read> = Box::new(Cursor::new(*b"abcdef"));
    let mut first = [0; 1];
    assert_eq!(reader.read(&mut first).unwrap(), 1);
    assert_eq!(first, *b"a");

    let mut second = [0; 1];
    let mut third = [0; 1];
    assert_eq!(
        reader
            .read_vectored(&mut [IoSliceMut::new(&mut second), IoSliceMut::new(&mut third),])
            .unwrap(),
        2
    );
    assert_eq!(second, *b"b");
    assert_eq!(third, *b"c");

    let mut fourth = [0; 1];
    reader.read_exact(&mut fourth).unwrap();
    assert_eq!(fourth, *b"d");

    let mut tail = Vec::new();
    assert_eq!(reader.read_to_end(&mut tail).unwrap(), 2);
    assert_eq!(&tail, b"ef");

    let mut text_reader: Box<dyn Read> = Box::new(Cursor::new(*b"text"));
    let mut text = String::new();
    assert_eq!(text_reader.read_to_string(&mut text).unwrap(), 4);
    assert_eq!(text, "text");

    let mut buffered: Box<dyn BufRead> = Box::new(Cursor::new(*b"buffer"));
    assert_eq!(buffered.fill_buf().unwrap(), b"buffer");
    buffered.consume(3);
    assert_eq!(buffered.fill_buf().unwrap(), b"fer");

    let mut seeker: Box<dyn Seek> = Box::new(Cursor::new([0; 4]));
    assert_eq!(seeker.seek(SeekFrom::End(-1)).unwrap(), 3);
    seeker.seek_relative(-1).unwrap();
    assert_eq!(seeker.stream_position().unwrap(), 2);
    seeker.rewind().unwrap();
    assert_eq!(seeker.stream_position().unwrap(), 0);

    let mut writer = Box::new(ChunkedWriter {
        bytes: Vec::new(),
        max_chunk: 8,
        calls: 0,
    });
    assert_eq!(writer.write(b"b").unwrap(), 1);
    assert_eq!(
        writer
            .write_vectored(&[IoSlice::new(b"ox"), IoSlice::new(b"unused")])
            .unwrap(),
        2
    );
    writer.write_all(b"ed").unwrap();
    writer.flush().unwrap();
    assert_eq!(writer.bytes, b"boxed");
}

#[test]
fn vec_deque_supports_reading_buffering_and_writing() {
    let mut deque = VecDeque::from([1, 2, 3, 4]);
    let mut first = [0; 2];
    assert_eq!(deque.read(&mut first).unwrap(), 2);
    assert_eq!(first, [1, 2]);
    assert_eq!(deque.fill_buf().unwrap(), &[3, 4]);
    deque.consume(1);

    let mut tail = Vec::new();
    assert_eq!(deque.read_to_end(&mut tail).unwrap(), 1);
    assert_eq!(tail, [4]);
    assert!(deque.is_empty());

    assert_eq!(deque.write(b"a").unwrap(), 1);
    deque.write_all(b"b").unwrap();
    assert_eq!(
        deque
            .write_vectored(&[IoSlice::new(b"cd"), IoSlice::new(b"ef")])
            .unwrap(),
        4
    );
    deque.flush().unwrap();

    let mut bytes = [0; 6];
    deque.read_exact(&mut bytes).unwrap();
    assert_eq!(&bytes, b"abcdef");

    let mut wrapped = VecDeque::with_capacity(4);
    wrapped.extend([1, 2, 3, 4]);
    assert_eq!(wrapped.pop_front(), Some(1));
    assert_eq!(wrapped.pop_front(), Some(2));
    wrapped.extend([5, 6]);
    assert!(!wrapped.as_slices().1.is_empty());

    let mut wrapped_bytes = [0; 4];
    wrapped.read_exact(&mut wrapped_bytes).unwrap();
    assert_eq!(wrapped_bytes, [3, 4, 5, 6]);
}

#[test]
fn vec_deque_exact_read_failure_consumes_available_bytes() {
    let mut deque = VecDeque::from([1, 2]);
    let mut output = [0xAA; 3];

    let error = deque.read_exact(&mut output).unwrap_err();
    assert!(is_unexpected_eof(&error));
    assert!(deque.is_empty());
    assert_eq!(output, [0xAA; 3]);
}

#[cfg(not(feature = "std"))]
mod no_std_tests {
    use super::*;

    #[test]
    fn error_display_messages_are_distinct() {
        assert_eq!(IoError::UnexpectedEof.to_string(), "unexpected end of data");
        assert_eq!(
            IoError::WriteZero.to_string(),
            "failed to write whole buffer"
        );
        assert_eq!(IoError::Interrupted.to_string(), "operation interrupted");
        assert_eq!(IoError::InvalidSeek.to_string(), "invalid seek position");
        assert_eq!(IoError::InvalidData.to_string(), "invalid data");
    }

    #[test]
    fn mut_ref_blanket_impls_delegate_every_operation() {
        let mut source: &[u8] = b"read";
        let mut read_buf = [0u8; 4];
        {
            let mut reader = &mut source;
            assert_eq!(Read::read(&mut reader, &mut read_buf).unwrap(), 4);
        }
        assert_eq!(&read_buf, b"read");

        let mut written = Vec::new();
        {
            let mut writer = &mut written;
            assert_eq!(Write::write(&mut writer, b"write").unwrap(), 5);
            Write::flush(&mut writer).unwrap();
        }
        assert_eq!(written, b"write");

        let mut cursor = Cursor::new([0u8; 4]);
        {
            let mut seeker = &mut cursor;
            assert_eq!(Seek::seek(&mut seeker, SeekFrom::Start(3)).unwrap(), 3);
            Seek::seek_relative(&mut seeker, -1).unwrap();
            assert_eq!(Seek::stream_position(&mut seeker).unwrap(), 2);
            Seek::rewind(&mut seeker).unwrap();
        }
        assert_eq!(cursor.position(), 0);
    }

    #[test]
    fn io_slices_can_be_advanced() {
        let mut write = IoSlice::new(b"abcd");
        assert_eq!(write.as_ref(), b"abcd");
        write.advance(2);
        assert_eq!(&*write, b"cd");

        let mut bytes = [0, 1, 2, 3];
        {
            let mut read = IoSliceMut::new(&mut bytes);
            assert_eq!(read.as_ref(), &[0, 1, 2, 3]);
            read.as_mut()[0] = 7;
            read.advance(2);
            read.copy_from_slice(&[8, 9]);
        }
        assert_eq!(bytes, [7, 1, 8, 9]);
    }

    #[test]
    fn default_vectored_operations_use_the_first_nonempty_buffer() {
        let mut reader = ChunkedReader {
            remaining: b"read",
            max_chunk: 4,
            calls: 0,
        };
        let mut empty = [];
        let mut output = [0; 4];
        let mut read_bufs = [IoSliceMut::new(&mut empty), IoSliceMut::new(&mut output)];
        assert_eq!(reader.read_vectored(&mut read_bufs).unwrap(), 4);
        assert_eq!(reader.read_vectored(&mut []).unwrap(), 0);
        assert_eq!(&output, b"read");
        assert_eq!(reader.calls, 1);

        let mut writer = ChunkedWriter {
            bytes: Vec::new(),
            max_chunk: 4,
            calls: 0,
        };
        let write_bufs = [
            IoSlice::new(b""),
            IoSlice::new(b"first"),
            IoSlice::new(b"second"),
        ];
        assert_eq!(writer.write_vectored(&write_bufs).unwrap(), 4);
        assert_eq!(writer.write_vectored(&[]).unwrap(), 0);
        assert_eq!(writer.bytes, b"firs");
        assert_eq!(writer.calls, 1);
    }

    #[test]
    fn default_bulk_reads_collect_bytes_and_validate_utf8() {
        let mut reader = ChunkedReader {
            remaining: b"hello",
            max_chunk: 2,
            calls: 0,
        };
        let mut bytes = vec![b'>'];
        assert_eq!(reader.read_to_end(&mut bytes).unwrap(), 5);
        assert_eq!(bytes, b">hello");

        let mut reader = ChunkedReader {
            remaining: "hé".as_bytes(),
            max_chunk: 1,
            calls: 0,
        };
        let mut string = String::from(">");
        assert_eq!(reader.read_to_string(&mut string).unwrap(), 3);
        assert_eq!(string, ">hé");

        let mut reader = ChunkedReader {
            remaining: &[0xFF],
            max_chunk: 1,
            calls: 0,
        };
        assert_eq!(
            reader.read_to_string(&mut String::new()),
            Err(IoError::InvalidData)
        );
    }

    #[test]
    fn slice_buffering_consumes_bytes() {
        let mut source: &[u8] = b"abc";
        assert_eq!(source.fill_buf().unwrap(), b"abc");
        source.consume(2);
        assert_eq!(source.fill_buf().unwrap(), b"c");
        source.consume(1);
        assert!(source.fill_buf().unwrap().is_empty());
    }
}
