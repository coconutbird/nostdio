//! Writing implementation for byte vectors.

use alloc::vec::Vec;

use crate::io::{IoError, IoSlice, Write};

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
