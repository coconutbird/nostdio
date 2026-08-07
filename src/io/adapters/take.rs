//! Reader adapter that enforces a byte limit.

use crate::io::{BufRead, IoError, Read};

/// A reader adapter that limits the number of bytes read.
///
/// This adapter is created by [`Read::take`].
#[derive(Debug)]
pub struct Take<T> {
    inner: T,
    limit: u64,
}

impl<T> Take<T> {
    pub(crate) const fn new(inner: T, limit: u64) -> Self {
        Self { inner, limit }
    }

    /// Return the number of bytes that may still be read.
    #[must_use]
    pub const fn limit(&self) -> u64 {
        self.limit
    }

    /// Set the number of bytes that may still be read.
    pub const fn set_limit(&mut self, limit: u64) {
        self.limit = limit;
    }

    /// Consume the adapter and return the wrapped reader.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Borrow the wrapped reader.
    #[must_use]
    pub const fn get_ref(&self) -> &T {
        &self.inner
    }

    /// Mutably borrow the wrapped reader.
    #[must_use]
    pub const fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T: Read> Read for Take<T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoError> {
        if self.limit == 0 {
            return Ok(0);
        }

        let limit = usize::try_from(self.limit).unwrap_or(usize::MAX);
        let capacity = buf.len().min(limit);
        let count = self.inner.read(&mut buf[..capacity])?;
        self.limit -= u64::try_from(count).expect("read length must fit in u64");
        Ok(count)
    }
}

impl<T: BufRead> BufRead for Take<T> {
    fn fill_buf(&mut self) -> Result<&[u8], IoError> {
        let buf = self.inner.fill_buf()?;
        let limit = usize::try_from(self.limit).unwrap_or(usize::MAX);
        Ok(&buf[..buf.len().min(limit)])
    }

    fn consume(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("buffer length must fit in u64");
        assert!(amount <= self.limit, "cannot consume beyond the take limit");
        self.limit -= amount;
        self.inner
            .consume(usize::try_from(amount).expect("amount originated as usize"));
    }
}
