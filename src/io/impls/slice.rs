//! I/O implementations for byte slices.

use alloc::{string::String, vec::Vec};

use crate::io::{BufRead, IoError, IoSlice, IoSliceMut, Read, Write};

impl Read for &[u8] {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        let count = buf.len().min(self.len());
        buf[..count].copy_from_slice(&self[..count]);
        *self = &self[count..];
        Ok(count)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        let mut read = 0;
        for buf in bufs {
            read += self.read(buf)?;
            if self.is_empty() {
                break;
            }
        }
        Ok(read)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IoError> {
        if buf.len() > self.len() {
            *self = &[];
            return Err(IoError::UnexpectedEof);
        }

        let (read, remaining) = self.split_at(buf.len());
        buf.copy_from_slice(read);
        *self = remaining;
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IoError> {
        let count = self.len();
        buf.reserve(count);
        buf.extend_from_slice(self);
        *self = &[];
        Ok(count)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IoError> {
        let string = core::str::from_utf8(self).map_err(|_| IoError::InvalidData)?;
        let count = string.len();
        buf.reserve(count);
        buf.push_str(string);
        *self = &[];
        Ok(count)
    }
}

impl BufRead for &[u8] {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        Ok(self)
    }

    fn consume(&mut self, amount: usize) {
        *self = &self[amount..];
    }
}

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
