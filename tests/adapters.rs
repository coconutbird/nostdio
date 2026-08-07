//! Integration tests for standard-style reader and writer adapters.

use nostdio::*;
use std::fmt;

#[test]
fn bytes_chain_and_take_match_standard_behavior() {
    let bytes = Read::bytes(&b"abc"[..])
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(bytes, b"abc");

    let mut chain = Read::chain(&b"ab"[..], &b"cd"[..]);
    assert_eq!(chain.get_ref().0, b"ab");
    assert_eq!(chain.get_ref().1, b"cd");
    assert_eq!(chain.read(&mut []).unwrap(), 0);

    let mut chained = [0; 3];
    chain.read_exact(&mut chained).unwrap();
    assert_eq!(&chained, b"abc");
    assert!(chain.get_ref().0.is_empty());
    assert_eq!(chain.get_ref().1, b"d");

    let (first, second) = chain.get_mut();
    assert!(first.is_empty());
    assert_eq!(*second, b"d");
    let (first, second) = chain.into_inner();
    assert!(first.is_empty());
    assert_eq!(second, b"d");

    let mut source = &b"abcdef"[..];
    let mut limited = Read::take(Read::by_ref(&mut source), 3);
    assert_eq!(limited.limit(), 3);
    assert_eq!(limited.get_ref().len(), 6);

    let mut output = Vec::new();
    limited.read_to_end(&mut output).unwrap();
    assert_eq!(output, b"abc");
    assert_eq!(limited.limit(), 0);

    limited.set_limit(2);
    assert_eq!(limited.get_mut().len(), 3);
    let mut next = [0; 2];
    limited.read_exact(&mut next).unwrap();
    assert_eq!(&next, b"de");
    assert_eq!(limited.into_inner(), b"f");
}

#[test]
fn chain_and_take_preserve_buffered_reads() {
    let first = Cursor::new(&b"ab"[..]);
    let second = Cursor::new(&b"cd"[..]);
    let mut chain = Read::chain(first, second);

    assert_eq!(chain.fill_buf().unwrap(), b"ab");
    chain.consume(2);
    assert_eq!(chain.fill_buf().unwrap(), b"cd");

    let mut limited = Read::take(chain, 1);
    assert_eq!(limited.fill_buf().unwrap(), b"c");
    limited.consume(1);
    assert!(limited.fill_buf().unwrap().is_empty());
}

#[test]
fn chain_and_take_support_vectored_reads() {
    let mut chain = Read::chain(&b""[..], &b"abcd"[..]);
    let mut first = [0; 1];
    let mut second = [0; 3];
    let mut bufs = [
        IoSliceMut::new(&mut []),
        IoSliceMut::new(&mut first),
        IoSliceMut::new(&mut second),
    ];
    assert_eq!(chain.read_vectored(&mut bufs).unwrap(), 4);
    assert_eq!(&first, b"a");
    assert_eq!(&second, b"bcd");

    let mut limited = Read::take(&b"abcdef"[..], 4);
    let mut first = [0; 2];
    let mut second = [0; 4];
    let mut bufs = [
        IoSliceMut::new(&mut []),
        IoSliceMut::new(&mut first),
        IoSliceMut::new(&mut second),
    ];
    assert_eq!(limited.read_vectored(&mut bufs).unwrap(), 2);
    assert_eq!(bufs[1].as_ref(), b"ab");
    assert_eq!(bufs[2].as_ref(), b"\0\0\0\0");
    assert_eq!(limited.limit(), 2);
    assert_eq!(limited.read_vectored(&mut bufs).unwrap(), 2);
    assert_eq!(bufs[1].as_ref(), b"cd");
    assert_eq!(limited.limit(), 0);
}

#[test]
fn buffered_convenience_methods_and_iterators_work() {
    let mut cursor = Cursor::new(&b"one,two\nthree\r\nfour"[..]);
    let mut first = Vec::new();

    assert_eq!(cursor.read_until(b',', &mut first).unwrap(), 4);
    assert_eq!(first, b"one,");
    assert_eq!(cursor.skip_until(b'\n').unwrap(), 4);

    let mut line = String::from(">");
    assert_eq!(cursor.read_line(&mut line).unwrap(), 7);
    assert_eq!(line, ">three\r\n");
    assert_eq!(cursor.read_line(&mut line).unwrap(), 4);
    assert_eq!(line, ">three\r\nfour");
    assert_eq!(cursor.read_line(&mut line).unwrap(), 0);

    let split = BufRead::split(Cursor::new(&b"a,b,,c,"[..]), b',')
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        split,
        [b"a".to_vec(), b"b".to_vec(), Vec::new(), b"c".to_vec()]
    );

    let lines = BufRead::lines(Cursor::new(&b"a\nb\r\n\nc"[..]))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(lines, ["a", "b", "", "c"]);
}

#[test]
fn read_line_rejects_invalid_utf8_without_changing_the_string() {
    let mut cursor = Cursor::new(&[0xFF, b'\n']);
    let mut line = String::from("existing");

    let error = cursor.read_line(&mut line).unwrap_err();

    #[cfg(not(feature = "std"))]
    assert_eq!(error, IoError::InvalidData);
    #[cfg(feature = "std")]
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(line, "existing");
}

#[test]
fn writer_formatting_and_borrowing_work() {
    let mut output = Vec::new();
    let writer = Write::by_ref(&mut output);
    write!(writer, "{} {:#04x}", 7, 10).unwrap();
    assert_eq!(output, b"7 0x0a");
}

struct BadDisplay;

impl fmt::Display for BadDisplay {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
#[should_panic(expected = "a formatting trait implementation returned an error")]
fn writer_formatting_reports_formatter_errors() {
    let mut output = Vec::new();
    Write::write_fmt(&mut output, format_args!("{BadDisplay}")).unwrap();
}

#[cfg(not(feature = "std"))]
mod no_std_tests {
    use super::*;

    struct InterruptingReader {
        remaining: &'static [u8],
        interrupted: bool,
    }

    impl Read for InterruptingReader {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(IoError::Interrupted);
            }
            self.remaining.read(buf)
        }
    }

    struct InterruptingWriter {
        output: Vec<u8>,
        interrupted: bool,
    }

    impl Write for InterruptingWriter {
        fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(IoError::Interrupted);
            }
            self.output.write(buf)
        }

        fn flush(&mut self) -> Result<(), IoError> {
            Ok(())
        }
    }

    struct InterruptingBuffer {
        remaining: &'static [u8],
        interrupted: bool,
    }

    impl Read for InterruptingBuffer {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
            self.remaining.read(buf)
        }
    }

    impl BufRead for InterruptingBuffer {
        fn fill_buf(&mut self) -> Result<&[u8], IoError> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(IoError::Interrupted);
            }
            Ok(self.remaining)
        }

        fn consume(&mut self, amount: usize) {
            self.remaining = &self.remaining[amount..];
        }
    }

    #[test]
    fn default_helpers_retry_interrupted_operations() {
        let mut reader = InterruptingReader {
            remaining: b"read",
            interrupted: false,
        };
        let mut read = [0; 4];
        reader.read_exact(&mut read).unwrap();
        assert_eq!(&read, b"read");

        let mut reader = InterruptingReader {
            remaining: b"all",
            interrupted: false,
        };
        let mut all = Vec::new();
        reader.read_to_end(&mut all).unwrap();
        assert_eq!(all, b"all");

        let bytes = Read::bytes(InterruptingReader {
            remaining: b"bytes",
            interrupted: false,
        })
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
        assert_eq!(bytes, b"bytes");

        let mut writer = InterruptingWriter {
            output: Vec::new(),
            interrupted: false,
        };
        writer.write_all(b"write").unwrap();
        assert_eq!(writer.output, b"write");

        let mut writer = InterruptingWriter {
            output: Vec::new(),
            interrupted: false,
        };
        write!(writer, "formatted").unwrap();
        assert_eq!(writer.output, b"formatted");

        let mut buffered = InterruptingBuffer {
            remaining: b"line\n",
            interrupted: false,
        };
        let mut line = String::new();
        buffered.read_line(&mut line).unwrap();
        assert_eq!(line, "line\n");
    }
}
