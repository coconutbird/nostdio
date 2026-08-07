//! Byte-oriented writing trait.

#[cfg(not(feature = "std"))]
use super::{error::IoError, vectored::IoSlice};

#[cfg(feature = "std")]
pub use std::io::Write;

/// Byte-oriented writer (`no_std` replacement for `std::io::Write`).
#[cfg(not(feature = "std"))]
pub trait Write {
    /// Write bytes from `buf`, returning how many were accepted.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when bytes cannot be written.
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError>;

    /// Write bytes from a sequence of buffers.
    ///
    /// The default implementation writes the first non-empty buffer.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Write::write`].
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        for buf in bufs {
            if !buf.is_empty() {
                return self.write(buf);
            }
        }
        Ok(0)
    }

    /// Flush any buffered data to the underlying sink.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when buffered data cannot be flushed.
    fn flush(&mut self) -> Result<(), IoError>;

    /// Write the entire buffer.
    ///
    /// # Errors
    ///
    /// Returns [`IoError::WriteZero`] if the writer accepts no more bytes, or
    /// propagates an error returned by [`Write::write`].
    fn write_all(&mut self, mut buf: &[u8]) -> Result<(), IoError> {
        while !buf.is_empty() {
            match self.write(buf) {
                Ok(0) => return Err(IoError::WriteZero),
                Ok(count) => buf = &buf[count..],
                Err(IoError::Interrupted) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Write formatted data into this writer.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Write::write_all`].
    ///
    /// # Panics
    ///
    /// Panics if a formatting implementation fails without an underlying I/O
    /// error.
    fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) -> Result<(), IoError> {
        let mut adapter = FmtWriter {
            inner: self,
            error: None,
        };
        match core::fmt::write(&mut adapter, args) {
            Ok(()) => Ok(()),
            Err(_) => match adapter.error {
                Some(error) => Err(error),
                None => {
                    panic!(
                        "a formatting trait implementation returned an error without an I/O error"
                    )
                }
            },
        }
    }

    /// Borrow this writer for use as another writer.
    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }
}

#[cfg(not(feature = "std"))]
struct FmtWriter<'a, W: ?Sized> {
    inner: &'a mut W,
    error: Option<IoError>,
}

#[cfg(not(feature = "std"))]
impl<W: Write + ?Sized> core::fmt::Write for FmtWriter<'_, W> {
    fn write_str(&mut self, string: &str) -> core::fmt::Result {
        self.inner.write_all(string.as_bytes()).map_err(|error| {
            self.error = Some(error);
            core::fmt::Error
        })
    }
}
