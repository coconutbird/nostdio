//! Positional seeking traits and origin type.

#[cfg(not(feature = "std"))]
use super::error::IoError;

#[cfg(feature = "std")]
pub use std::io::{Seek, SeekFrom};

/// Seek origin (`no_std` replacement for `std::io::SeekFrom`).
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekFrom {
    /// Absolute byte offset from the start.
    Start(u64),
    /// Signed offset relative to the current position.
    Current(i64),
    /// Signed offset relative to the end.
    End(i64),
}

/// Positional seeking (`no_std` replacement for `std::io::Seek`).
#[cfg(not(feature = "std"))]
pub trait Seek {
    /// Move the cursor to `pos`, returning the new absolute offset.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when the requested position is invalid or cannot be
    /// reached.
    fn seek(&mut self, pos: SeekFrom) -> Result<u64, IoError>;

    /// Rewind to the start of the stream.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn rewind(&mut self) -> Result<(), IoError> {
        self.seek(SeekFrom::Start(0)).map(|_| ())
    }

    /// Return the current stream position.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn stream_position(&mut self) -> Result<u64, IoError> {
        self.seek(SeekFrom::Current(0))
    }

    /// Seek relative to the current position.
    ///
    /// # Errors
    ///
    /// Propagates an error returned by [`Seek::seek`].
    fn seek_relative(&mut self, offset: i64) -> Result<(), IoError> {
        self.seek(SeekFrom::Current(offset)).map(|_| ())
    }
}
