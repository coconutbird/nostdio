//! Adapter that reads two readers in sequence.

use crate::io::{BufRead, IoError, IoSliceMut, Read};

/// An adapter that reads from one reader and then another.
///
/// This adapter is created by [`Read::chain`].
#[derive(Debug)]
pub struct Chain<T, U> {
    first: T,
    second: U,
    done_first: bool,
}

impl<T, U> Chain<T, U> {
    pub(crate) const fn new(first: T, second: U) -> Self {
        Self {
            first,
            second,
            done_first: false,
        }
    }

    /// Consume the adapter and return both wrapped readers.
    #[must_use]
    pub fn into_inner(self) -> (T, U) {
        (self.first, self.second)
    }

    /// Borrow both wrapped readers.
    #[must_use]
    pub const fn get_ref(&self) -> (&T, &U) {
        (&self.first, &self.second)
    }

    /// Mutably borrow both wrapped readers.
    #[must_use]
    pub const fn get_mut(&mut self) -> (&mut T, &mut U) {
        (&mut self.first, &mut self.second)
    }
}

impl<T: Read, U: Read> Read for Chain<T, U> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        if !self.done_first {
            let count = self.first.read(buf)?;
            if count != 0 || buf.is_empty() {
                return Ok(count);
            }
            self.done_first = true;
        }
        self.second.read(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize, IoError> {
        if !self.done_first {
            let count = self.first.read_vectored(bufs)?;
            if count != 0 || bufs.iter().all(|buf| buf.is_empty()) {
                return Ok(count);
            }
            self.done_first = true;
        }
        self.second.read_vectored(bufs)
    }
}

impl<T: BufRead, U: BufRead> BufRead for Chain<T, U> {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        if !self.done_first {
            let buf = self.first.fill_buf()?;
            if !buf.is_empty() {
                return Ok(buf);
            }
            self.done_first = true;
        }
        self.second.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        if self.done_first {
            self.second.consume(amount);
        } else {
            self.first.consume(amount);
        }
    }
}
