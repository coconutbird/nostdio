//! Core I/O traits, error types, and helper functions.

#[cfg(not(feature = "std"))]
use alloc::{boxed::Box, collections::VecDeque, string::String, vec::Vec};

#[cfg(feature = "std")]
pub use std::io::{BufRead, Error as IoError, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write};

/// A borrowed byte buffer for vectored writes.
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct IoSlice<'a>(&'a [u8]);

#[cfg(not(feature = "std"))]
impl<'a> IoSlice<'a> {
    /// Create a vectored-write buffer over `buf`.
    #[must_use]
    pub const fn new(buf: &'a [u8]) -> Self {
        Self(buf)
    }

    /// Remove the first `n` bytes from this buffer.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the remaining length.
    pub fn advance(&mut self, n: usize) {
        self.0 = &self.0[n..];
    }
}

#[cfg(not(feature = "std"))]
impl AsRef<[u8]> for IoSlice<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::Deref for IoSlice<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

/// A borrowed byte buffer for vectored reads.
#[cfg(not(feature = "std"))]
#[derive(Debug)]
#[repr(transparent)]
pub struct IoSliceMut<'a>(&'a mut [u8]);

#[cfg(not(feature = "std"))]
impl<'a> IoSliceMut<'a> {
    /// Create a vectored-read buffer over `buf`.
    #[must_use]
    pub const fn new(buf: &'a mut [u8]) -> Self {
        Self(buf)
    }

    /// Remove the first `n` bytes from this buffer.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the remaining length.
    pub fn advance(&mut self, n: usize) {
        let buf = core::mem::take(&mut self.0);
        self.0 = &mut buf[n..];
    }
}

#[cfg(not(feature = "std"))]
impl AsRef<[u8]> for IoSliceMut<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl AsMut<[u8]> for IoSliceMut<'_> {
    fn as_mut(&mut self) -> &mut [u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::Deref for IoSliceMut<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::DerefMut for IoSliceMut<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
    }
}

/// Seek origin (`no_std` replacement for `std::io::SeekFrom`).
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekFrom {
    /// Absolute byte offset from the start.
    Start(u64),
    /// Signed offset relative to the current position.
    Current(i64),
    /// Signed offset relative to the end.
    End(i64),
}

/// I/O error (`no_std` replacement for `std::io::Error`).
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoError {
    /// The stream ended before enough bytes could be read.
    UnexpectedEof,
    /// A writer made no progress before accepting the full buffer.
    WriteZero,
    /// A seek landed at an invalid negative or overflowing position.
    InvalidSeek,
    /// Input data was not valid for the requested operation.
    InvalidData,
}

#[cfg(not(feature = "std"))]
impl core::fmt::Display for IoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of data"),
            Self::WriteZero => f.write_str("failed to write whole buffer"),
            Self::InvalidSeek => f.write_str("invalid seek position"),
            Self::InvalidData => f.write_str("invalid data"),
        }
    }
}

#[cfg(not(feature = "std"))]
impl core::error::Error for IoError {}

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
            match self.read(&mut buf[filled..])? {
                0 => return Err(IoError::UnexpectedEof),
                n => filled += n,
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
            match self.read(&mut chunk)? {
                0 => return Ok(buf.len() - initial_len),
                n => buf.extend_from_slice(&chunk[..n]),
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
}

/// Positional seeking (`no_std` replacement for `std::io::Seek`).
#[cfg(not(feature = "std"))]
pub trait Seek {
    /// Move the cursor to `pos`, returning the new absolute offset.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when the requested position is invalid or cannot be
    /// reached.
    fn seek(&mut self, pos: SeekFrom) -> Result<u64, IoError>;

    /// Rewind to the start of the stream.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn rewind(&mut self) -> Result<(), IoError> {
        self.seek(SeekFrom::Start(0)).map(|_| ())
    }

    /// Return the current stream position.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn stream_position(&mut self) -> Result<u64, IoError> {
        self.seek(SeekFrom::Current(0))
    }

    /// Seek relative to the current position.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn seek_relative(&mut self, offset: i64) -> Result<(), IoError> {
        self.seek(SeekFrom::Current(offset)).map(|_| ())
    }
}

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
            match self.write(buf)? {
                0 => return Err(IoError::WriteZero),
                n => buf = &buf[n..],
            }
        }
        Ok(())
    }
}

// `std::io` provides blanket impls for `&mut T`; replicate them here.

#[cfg(not(feature = "std"))]
impl<T: Read + ?Sized> Read for &mut T {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        (**self).read(buf)
    }

    #[inline]
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        (**self).read_vectored(bufs)
    }

    #[inline]
    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        (**self).read_exact(buf)
    }

    #[inline]
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        (**self).read_to_end(buf)
    }

    #[inline]
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IoError> {
        (**self).read_to_string(buf)
    }
}

#[cfg(not(feature = "std"))]
impl<T: BufRead + ?Sized> BufRead for &mut T {
    #[inline]
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        (**self).fill_buf()
    }

    #[inline]
    fn consume(&mut self, amount: usize) {
        (**self).consume(amount);
    }
}

#[cfg(not(feature = "std"))]
impl<T: Seek + ?Sized> Seek for &mut T {
    #[inline]
    fn seek(&mut self, pos: SeekFrom) -> Result<u64, IoError> {
        (**self).seek(pos)
    }

    #[inline]
    fn rewind(&mut self) -> Result<(), IoError> {
        (**self).rewind()
    }

    #[inline]
    fn stream_position(&mut self) -> Result<u64, IoError> {
        (**self).stream_position()
    }

    #[inline]
    fn seek_relative(&mut self, offset: i64) -> Result<(), IoError> {
        (**self).seek_relative(offset)
    }
}

#[cfg(not(feature = "std"))]
impl<T: Write + ?Sized> Write for &mut T {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        (**self).write(buf)
    }

    #[inline]
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        (**self).write_vectored(bufs)
    }

    #[inline]
    fn flush(&mut self) -> Result<(), IoError> {
        (**self).flush()
    }

    #[inline]
    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        (**self).write_all(buf)
    }
}

#[cfg(not(feature = "std"))]
impl<T: Read + ?Sized> Read for Box<T> {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        (**self).read(buf)
    }

    #[inline]
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        (**self).read_vectored(bufs)
    }

    #[inline]
    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        (**self).read_exact(buf)
    }

    #[inline]
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        (**self).read_to_end(buf)
    }

    #[inline]
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IoError> {
        (**self).read_to_string(buf)
    }
}

#[cfg(not(feature = "std"))]
impl<T: BufRead + ?Sized> BufRead for Box<T> {
    #[inline]
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        (**self).fill_buf()
    }

    #[inline]
    fn consume(&mut self, amount: usize) {
        (**self).consume(amount);
    }
}

#[cfg(not(feature = "std"))]
impl<T: Seek + ?Sized> Seek for Box<T> {
    #[inline]
    fn seek(&mut self, pos: SeekFrom) -> Result<u64, IoError> {
        (**self).seek(pos)
    }

    #[inline]
    fn rewind(&mut self) -> Result<(), IoError> {
        (**self).rewind()
    }

    #[inline]
    fn stream_position(&mut self) -> Result<u64, IoError> {
        (**self).stream_position()
    }

    #[inline]
    fn seek_relative(&mut self, offset: i64) -> Result<(), IoError> {
        (**self).seek_relative(offset)
    }
}

#[cfg(not(feature = "std"))]
impl<T: Write + ?Sized> Write for Box<T> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        (**self).write(buf)
    }

    #[inline]
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        (**self).write_vectored(bufs)
    }

    #[inline]
    fn flush(&mut self) -> Result<(), IoError> {
        (**self).flush()
    }

    #[inline]
    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        (**self).write_all(buf)
    }
}

#[cfg(not(feature = "std"))]
impl Read for &[u8] {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        let n = buf.len().min(self.len());
        buf[..n].copy_from_slice(&self[..n]);
        *self = &self[n..];
        Ok(n)
    }
}

#[cfg(not(feature = "std"))]
impl BufRead for &[u8] {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        Ok(self)
    }

    fn consume(&mut self, amount: usize) {
        *self = &self[amount..];
    }
}

#[cfg(not(feature = "std"))]
impl Write for &mut [u8] {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        let count = buf.len().min(self.len());
        let (written, remaining) = core::mem::take(self).split_at_mut(count);
        written.copy_from_slice(&buf[..count]);
        *self = remaining;
        Ok(count)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        let mut written = 0;
        for buf in bufs {
            written += self.write(buf)?;
            if self.is_empty() {
                break;
            }
        }
        Ok(written)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        if self.write(buf)? == buf.len() {
            Ok(())
        } else {
            Err(IoError::WriteZero)
        }
    }
}

#[cfg(not(feature = "std"))]
impl Write for Vec<u8> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        self.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        let mut written = 0;
        for buf in bufs {
            self.extend_from_slice(buf);
            written += buf.len();
        }
        Ok(written)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

#[cfg(not(feature = "std"))]
impl Read for VecDeque<u8> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        let (front, _) = self.as_slices();
        let count = buf.len().min(front.len());
        buf[..count].copy_from_slice(&front[..count]);
        self.drain(..count);
        Ok(count)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        if buf.len() > self.len() {
            self.clear();
            return Err(IoError::UnexpectedEof);
        }

        let (front, back) = self.as_slices();
        let front_count = buf.len().min(front.len());
        let back_count = buf.len() - front_count;
        buf[..front_count].copy_from_slice(&front[..front_count]);
        buf[front_count..].copy_from_slice(&back[..back_count]);
        self.drain(..buf.len());
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        let count = self.len();
        buf.reserve(count);
        let (front, back) = self.as_slices();
        buf.extend_from_slice(front);
        buf.extend_from_slice(back);
        self.clear();
        Ok(count)
    }
}

#[cfg(not(feature = "std"))]
impl BufRead for VecDeque<u8> {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        let (front, _) = self.as_slices();
        Ok(front)
    }

    fn consume(&mut self, amount: usize) {
        self.drain(..amount);
    }
}

#[cfg(not(feature = "std"))]
impl Write for VecDeque<u8> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        self.extend(buf);
        Ok(buf.len())
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        let count = bufs.iter().map(|buf| buf.len()).sum();
        self.reserve(count);
        for buf in bufs {
            self.extend(&**buf);
        }
        Ok(count)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        self.extend(buf);
        Ok(())
    }
}

/// Construct an "unexpected EOF" [`IoError`].
#[inline]
#[must_use]
pub fn unexpected_eof() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "unexpected eof")
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::UnexpectedEof
    }
}

/// Construct an "invalid seek" [`IoError`].
#[inline]
#[must_use]
pub fn invalid_seek() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid seek")
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::InvalidSeek
    }
}

/// Returns `true` when `err` represents an unexpected-EOF condition.
#[inline]
#[must_use]
pub fn is_unexpected_eof(err: &IoError) -> bool {
    #[cfg(feature = "std")]
    {
        err.kind() == std::io::ErrorKind::UnexpectedEof
    }
    #[cfg(not(feature = "std"))]
    {
        matches!(err, IoError::UnexpectedEof)
    }
}
