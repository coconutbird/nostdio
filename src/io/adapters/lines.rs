//! Iterator adapter over UTF-8 lines.

use alloc::string::String;

use crate::io::{BufRead, IoError};

/// An iterator over the lines of a buffered reader.
///
/// This adapter is created by [`BufRead::lines`].
#[derive(Debug)]
pub struct Lines<B> {
    inner: B,
}

impl<B> Lines<B> {
    pub(crate) const fn new(inner: B) -> Self {
        Self { inner }
    }
}

impl<B: BufRead> Iterator for Lines<B> {
    type Item = Result<String, IoError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut line = String::new();
        match self.inner.read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => {
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                Some(Ok(line))
            }
            Err(error) => Some(Err(error)),
        }
    }
}
