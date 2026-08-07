//! Iterator adapter for reading individual bytes.

use crate::io::{IoError, Read};

/// An iterator over the bytes of a reader.
///
/// This adapter is created by [`Read::bytes`].
#[derive(Debug)]
pub struct Bytes<R> {
    inner: R,
}

impl<R> Bytes<R> {
    pub(crate) const fn new(inner: R) -> Self {
        Self { inner }
    }
}

impl<R: Read> Iterator for Bytes<R> {
    type Item = Result<u8, IoError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut byte = 0;
        loop {
            match self.inner.read(core::slice::from_mut(&mut byte)) {
                Ok(0) => return None,
                Ok(_) => return Some(Ok(byte)),
                Err(IoError::Interrupted) => {}
                Err(error) => return Some(Err(error)),
            }
        }
    }
}
