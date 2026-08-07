//! A generic cursor over in-memory byte storage.
//!
//! # Examples
//!
//! Reading from borrowed bytes:
//!
//! ```
//! use nostdio::{Cursor, ReadLe, Seek, SeekFrom};
//!
//! let data = [0x0A, 0x00, 0x00, 0x00, 0x14, 0x00, 0x00, 0x00];
//! let mut cursor = Cursor::new(&data);
//!
//! assert_eq!(cursor.read_u32_le().unwrap(), 10);
//! assert_eq!(cursor.position(), 4);
//!
//! cursor.seek(SeekFrom::Start(0)).unwrap();
//! assert_eq!(cursor.read_u32_le().unwrap(), 10);
//! ```
//!
//! Writing to an owned vector:
//!
//! ```
//! use nostdio::{Cursor, WriteLe};
//!
//! let mut cursor = Cursor::new(Vec::new());
//! cursor.write_u32_le(42).unwrap();
//! cursor.write_u16_le(7).unwrap();
//!
//! assert_eq!(cursor.into_inner(), [42, 0, 0, 0, 7, 0]);
//! ```

use alloc::{boxed::Box, string::String, vec::Vec};

use crate::traits::{
    BufRead, IoError, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write, invalid_seek,
    unexpected_eof,
};

/// A cursor over in-memory byte storage.
///
/// Values implementing `AsRef<[u8]>` can be read and sought. `Vec<u8>` and
/// `&mut Vec<u8>` can be written and grow as needed, while mutable slices,
/// arrays, and boxed slices provide fixed-capacity writing.
///
/// The position may be beyond the end of the wrapped value. Reads then return
/// end-of-file, while writes to a vector zero-fill the gap.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Cursor<T> {
    inner: T,
    pos: u64,
}

impl<T> Cursor<T> {
    /// Create a cursor over `inner` at position zero.
    #[must_use]
    pub const fn new(inner: T) -> Self {
        Self { inner, pos: 0 }
    }

    /// Consume the cursor and return the wrapped value.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Borrow the wrapped value.
    #[must_use]
    pub const fn get_ref(&self) -> &T {
        &self.inner
    }

    /// Mutably borrow the wrapped value.
    #[must_use]
    pub const fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    /// Return the current byte position.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.pos
    }

    /// Set the current byte position.
    pub const fn set_position(&mut self, pos: u64) {
        self.pos = pos;
    }
}

impl<T: AsRef<[u8]>> Read for Cursor<T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        let remaining = remaining(self);
        let count = buf.len().min(remaining.len());
        buf[..count].copy_from_slice(&remaining[..count]);
        self.pos = advance_position(self.pos, count)?;
        Ok(count)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        let mut read = 0;
        for buf in bufs {
            let count = self.read(buf)?;
            read += count;
            if count < buf.len() {
                break;
            }
        }
        Ok(read)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        let remaining = remaining(self);
        if remaining.len() < buf.len() {
            self.pos = u64::try_from(self.inner.as_ref().len()).map_err(|_| invalid_seek())?;
            return Err(unexpected_eof());
        }
        buf.copy_from_slice(&remaining[..buf.len()]);
        self.pos = advance_position(self.pos, buf.len())?;
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        let remaining = remaining(self);
        let count = remaining.len();
        #[cfg(feature = "std")]
        buf.try_reserve(count)?;
        buf.extend_from_slice(remaining);
        self.pos = advance_position(self.pos, count)?;
        Ok(count)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IoError> {
        let remaining = remaining(self);
        let string = core::str::from_utf8(remaining).map_err(|_| invalid_data())?;
        let count = string.len();
        #[cfg(feature = "std")]
        buf.try_reserve(count)?;
        buf.push_str(string);
        self.pos = advance_position(self.pos, count)?;
        Ok(count)
    }
}

impl<T: AsRef<[u8]>> BufRead for Cursor<T> {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        Ok(remaining(self))
    }

    fn consume(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("buffer length must fit in u64");
        self.pos = self
            .pos
            .checked_add(amount)
            .expect("cursor position overflow");
    }
}

impl<T: AsRef<[u8]>> Seek for Cursor<T> {
    fn seek(&mut self, position: SeekFrom) -> Result<u64, IoError> {
        self.pos = resolve_seek(self.pos, self.inner.as_ref().len(), position)?;
        Ok(self.pos)
    }

    fn stream_position(&mut self) -> Result<u64, IoError> {
        Ok(self.pos)
    }

    fn seek_relative(&mut self, offset: i64) -> Result<(), IoError> {
        self.pos = apply_offset(self.pos, offset)?;
        Ok(())
    }
}

impl Write for Cursor<Vec<u8>> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        write_vec(&mut self.inner, &mut self.pos, buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        write_vec_vectored(&mut self.inner, &mut self.pos, bufs)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        write_vec(&mut self.inner, &mut self.pos, buf).map(|_| ())
    }
}

impl Write for Cursor<&mut Vec<u8>> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        write_vec(self.inner, &mut self.pos, buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        write_vec_vectored(self.inner, &mut self.pos, bufs)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        write_vec(self.inner, &mut self.pos, buf).map(|_| ())
    }
}

impl Write for Cursor<&mut [u8]> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        write_fixed(self.inner, &mut self.pos, buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        write_fixed_vectored(self.inner, &mut self.pos, bufs)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        write_fixed_all(self.inner, &mut self.pos, buf)
    }
}

impl<const N: usize> Write for Cursor<[u8; N]> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        write_fixed(&mut self.inner, &mut self.pos, buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        write_fixed_vectored(&mut self.inner, &mut self.pos, bufs)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        write_fixed_all(&mut self.inner, &mut self.pos, buf)
    }
}

impl Write for Cursor<Box<[u8]>> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        write_fixed(&mut self.inner, &mut self.pos, buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize, IoError> {
        write_fixed_vectored(&mut self.inner, &mut self.pos, bufs)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<(), IoError> {
        write_fixed_all(&mut self.inner, &mut self.pos, buf)
    }
}

fn remaining<T: AsRef<[u8]>>(cursor: &Cursor<T>) -> &[u8] {
    let data = cursor.inner.as_ref();
    let position = usize::try_from(cursor.pos)
        .unwrap_or(data.len())
        .min(data.len());
    &data[position..]
}

fn write_fixed(inner: &mut [u8], pos: &mut u64, buf: &[u8]) -> Result<usize, IoError> {
    let start = usize::try_from(*pos)
        .unwrap_or(inner.len())
        .min(inner.len());
    let count = buf.len().min(inner.len() - start);
    inner[start..start + count].copy_from_slice(&buf[..count]);
    *pos = advance_position(*pos, count)?;
    Ok(count)
}

fn write_fixed_vectored(
    inner: &mut [u8],
    pos: &mut u64,
    bufs: &[IoSlice<'_>],
) -> Result<usize, IoError> {
    let mut written = 0;
    for buf in bufs {
        let count = write_fixed(inner, pos, buf)?;
        written += count;
        if count < buf.len() {
            break;
        }
    }
    Ok(written)
}

fn write_fixed_all(inner: &mut [u8], pos: &mut u64, buf: &[u8]) -> Result<(), IoError> {
    if write_fixed(inner, pos, buf)? == buf.len() {
        Ok(())
    } else {
        Err(write_zero())
    }
}

fn write_vec(inner: &mut Vec<u8>, pos: &mut u64, buf: &[u8]) -> Result<usize, IoError> {
    let start = reserve_and_pad(inner, *pos, buf.len())?;
    let end = start.saturating_add(buf.len());
    if end > inner.len() {
        inner.resize(end, 0);
    }
    inner[start..end].copy_from_slice(buf);
    *pos = advance_position(*pos, buf.len())?;
    Ok(buf.len())
}

fn write_vec_vectored(
    inner: &mut Vec<u8>,
    pos: &mut u64,
    bufs: &[IoSlice<'_>],
) -> Result<usize, IoError> {
    let total = bufs
        .iter()
        .fold(0usize, |sum, buf| sum.saturating_add(buf.len()));
    let start = reserve_and_pad(inner, *pos, total)?;
    let end = start.saturating_add(total);
    if end > inner.len() {
        inner.resize(end, 0);
    }

    let mut offset = start;
    for buf in bufs {
        let next = offset + buf.len();
        inner[offset..next].copy_from_slice(buf);
        offset = next;
    }

    *pos = advance_position(*pos, total)?;
    Ok(total)
}

fn reserve_and_pad(inner: &mut Vec<u8>, pos: u64, additional: usize) -> Result<usize, IoError> {
    let start = usize::try_from(pos).map_err(|_| invalid_seek())?;
    let desired_capacity = start.saturating_add(additional);
    if desired_capacity > inner.capacity() {
        inner.reserve(desired_capacity - inner.len());
    }
    if start > inner.len() {
        inner.resize(start, 0);
    }
    Ok(start)
}

fn advance_position(pos: u64, count: usize) -> Result<u64, IoError> {
    let count = u64::try_from(count).map_err(|_| invalid_seek())?;
    pos.checked_add(count).ok_or(invalid_seek())
}

fn resolve_seek(current: u64, len: usize, position: SeekFrom) -> Result<u64, IoError> {
    match position {
        SeekFrom::Start(position) => Ok(position),
        SeekFrom::Current(offset) => apply_offset(current, offset),
        SeekFrom::End(offset) => apply_offset(len as u64, offset),
    }
}

fn apply_offset(base: u64, offset: i64) -> Result<u64, IoError> {
    if offset.is_negative() {
        base.checked_sub(offset.unsigned_abs())
    } else {
        base.checked_add(offset.unsigned_abs())
    }
    .ok_or(invalid_seek())
}

fn write_zero() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(
            std::io::ErrorKind::WriteZero,
            "failed to write whole buffer",
        )
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::WriteZero
    }
}

fn invalid_data() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid data")
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::InvalidData
    }
}
