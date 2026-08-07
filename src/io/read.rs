//! Byte-oriented reading traits.

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};

#[cfg(not(feature = "std"))]
use super::{
    adapters::{Bytes, Chain, Lines, Split, Take},
    error::IoError,
    vectored::IoSliceMut,
};

#[cfg(feature = "std")]
pub use std::io::{BufRead, Read};

/// Byte-oriented reader (`no_std` replacement for `std::io::Read`).
#[cfg(not(feature = "std"))]
pub trait Read {
    /// Pull bytes from this source into `buf`, returning how many were read.
    ///
    /// A return value of `0` signals end-of-stream.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when bytes cannot be read.
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError>;

    /// Pull bytes into a sequence of buffers.
    ///
    /// The default implementation reads into the first non-empty buffer.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Read::read`].
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        for buf in bufs {
            if !buf.is_empty() {
                return self.read(buf);
            }
        }
        Ok(0)
    }

    /// Read exactly `buf.len()` bytes or fail with [`IoError::UnexpectedEof`].
    ///
    /// # Errors
    ///
    /// Returns [`IoError::UnexpectedEof`] if the stream ends before filling `buf`,
    /// or propagates an error returned by [`Read::read`].
    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        let mut filled = 0;
        while filled < buf.len() {
            match self.read(&mut buf[filled..]) {
                Ok(0) => return Err(IoError::UnexpectedEof),
                Ok(count) => filled += count,
                Err(IoError::Interrupted) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Read all remaining bytes and append them to `buf`.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Read::read`].
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        let initial_len = buf.len();
        let mut chunk = [0u8; 1024];
        loop {
            match self.read(&mut chunk) {
                Ok(0) => return Ok(buf.len() - initial_len),
                Ok(count) => buf.extend_from_slice(&chunk[..count]),
                Err(IoError::Interrupted) => {}
                Err(error) => return Err(error),
            }
        }
    }

    /// Read all remaining UTF-8 bytes and append them to `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`IoError::InvalidData`] if the remaining bytes are not UTF-8,
    /// or propagates an error returned by [`Read::read`].
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IoError> {
        let mut bytes = Vec::new();
        self.read_to_end(&mut bytes)?;
        let string = core::str::from_utf8(&bytes).map_err(|_| IoError::InvalidData)?;
        buf.push_str(string);
        Ok(bytes.len())
    }

    /// Borrow this reader for use as another reader.
    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }

    /// Transform this reader into an iterator over its bytes.
    fn bytes(self) -> Bytes<Self>
    where
        Self: Sized,
    {
        Bytes::new(self)
    }

    /// Read from this reader until EOF, then continue with `next`.
    fn chain<R: Read>(self, next: R) -> Chain<Self, R>
    where
        Self: Sized,
    {
        Chain::new(self, next)
    }

    /// Limit this reader to at most `limit` bytes.
    fn take(self, limit: u64) -> Take<Self>
    where
        Self: Sized,
    {
        Take::new(self, limit)
    }
}

/// Buffered byte-oriented reader (`no_std` replacement for `std::io::BufRead`).
#[cfg(not(feature = "std"))]
pub trait BufRead: Read {
    /// Return buffered bytes without advancing the reader.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when the buffer cannot be made available.
    fn fill_buf(&mut self) -> Result<&[u8], IoError>;

    /// Mark `amount` buffered bytes as consumed.
    fn consume(&mut self, amount: usize);

    /// Read through `byte`, appending the consumed bytes to `buf`.
    ///
    /// The delimiter is included when it is found.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`BufRead::fill_buf`].
    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        let mut read = 0;
        loop {
            let available = loop {
                match self.fill_buf() {
                    Ok(available) => break available,
                    Err(IoError::Interrupted) => {}
                    Err(error) => return Err(error),
                }
            };
            let (used, found) = available
                .iter()
                .position(|candidate| *candidate == byte)
                .map_or((available.len(), false), |index| (index + 1, true));
            buf.extend_from_slice(&available[..used]);
            self.consume(used);
            read += used;
            if found || used == 0 {
                return Ok(read);
            }
        }
    }

    /// Read through `byte`, discarding the consumed bytes.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`BufRead::fill_buf`].
    fn skip_until(&mut self, byte: u8) -> Result<usize, IoError> {
        let mut read = 0;
        loop {
            let available = loop {
                match self.fill_buf() {
                    Ok(available) => break available,
                    Err(IoError::Interrupted) => {}
                    Err(error) => return Err(error),
                }
            };
            let (used, found) = available
                .iter()
                .position(|candidate| *candidate == byte)
                .map_or((available.len(), false), |index| (index + 1, true));
            self.consume(used);
            read += used;
            if found || used == 0 {
                return Ok(read);
            }
        }
    }

    /// Read one newline-terminated UTF-8 line and append it to `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`IoError::InvalidData`] if the line is not UTF-8, or
    /// propagates an error returned by [`BufRead::fill_buf`].
    fn read_line(&mut self, buf: &mut String) -> Result<usize, IoError> {
        let mut bytes = Vec::new();
        let count = self.read_until(b'\n', &mut bytes)?;
        let line = core::str::from_utf8(&bytes).map_err(|_| IoError::InvalidData)?;
        buf.push_str(line);
        Ok(count)
    }

    /// Transform this reader into an iterator split on `byte`.
    fn split(self, byte: u8) -> Split<Self>
    where
        Self: Sized,
    {
        Split::new(self, byte)
    }

    /// Transform this reader into an iterator over UTF-8 lines.
    fn lines(self) -> Lines<Self>
    where
        Self: Sized,
    {
        Lines::new(self)
    }
}
