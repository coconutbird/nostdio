//! Iterator adapter that splits buffered input on a delimiter.

use alloc::vec::Vec;

use crate::io::{BufRead, IoError};

/// An iterator over a buffered reader split on a delimiter byte.
///
/// This adapter is created by [`BufRead::split`].
#[derive(Debug)]
pub struct Split<B> {
    inner: B,
    delimiter: u8,
}

impl<B> Split<B> {
    pub(crate) const fn new(inner: B, delimiter: u8) -> Self {
        Self { inner, delimiter }
    }
}

impl<B: BufRead> Iterator for Split<B> {
    type Item = Result<Vec<u8>, IoError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buf = Vec::new();
        match self.inner.read_until(self.delimiter, &mut buf) {
            Ok(0) => None,
            Ok(_) => {
                if buf.last() == Some(&self.delimiter) {
                    buf.pop();
                }
                Some(Ok(buf))
            }
            Err(error) => Some(Err(error)),
        }
    }
}
