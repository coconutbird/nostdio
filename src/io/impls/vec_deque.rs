//! I/O implementations for byte deques.

use alloc::{collections::VecDeque, vec::Vec};

use crate::io::{BufRead, IoError, IoSlice, Read, Write};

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

impl BufRead for VecDeque<u8> {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        let (front, _) = self.as_slices();
        Ok(front)
    }

    fn consume(&mut self, amount: usize) {
        self.drain(..amount);
    }
}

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
