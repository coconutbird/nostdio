//! Forwarding implementations for mutable references.

use alloc::{string::String, vec::Vec};

use crate::io::{BufRead, IoError, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write};

// `std::io` provides blanket implementations for mutable references and boxes.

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
