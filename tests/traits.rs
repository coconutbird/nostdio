//! Integration tests for the core I/O traits.

use nostdio::*;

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
    v.write_all(b" world").unwrap();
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
    assert!(is_unexpected_eof(&error));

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
    let mut cur = SliceCursor::new(&data);
    let r: &mut dyn Read = &mut cur;
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).unwrap();
    assert_eq!(buf, [10, 20]);
}

#[test]
fn seek_via_mut_ref() {
    let data = [10, 20, 30];
    let mut cur = SliceCursor::new(&data);
    let seeker: &mut dyn Seek = &mut cur;

    assert_eq!(seeker.seek(SeekFrom::Start(2)).unwrap(), 2);
    assert_eq!(cur.position(), 2);
}
