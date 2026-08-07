//! I/O error type and cross-feature error helpers.

#[cfg(feature = "std")]
pub use std::io::Error as IoError;

/// I/O error (`no_std` replacement for `std::io::Error`).
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoError {
    /// The stream ended before enough bytes could be read.
    UnexpectedEof,
    /// A writer made no progress before accepting the full buffer.
    WriteZero,
    /// The operation was interrupted and may succeed when retried.
    Interrupted,
    /// A seek landed at an invalid negative or overflowing position.
    InvalidSeek,
    /// Input data was not valid for the requested operation.
    InvalidData,
}

#[cfg(not(feature = "std"))]
impl core::fmt::Display for IoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of data"),
            Self::WriteZero => f.write_str("failed to write whole buffer"),
            Self::Interrupted => f.write_str("operation interrupted"),
            Self::InvalidSeek => f.write_str("invalid seek position"),
            Self::InvalidData => f.write_str("invalid data"),
        }
    }
}

#[cfg(not(feature = "std"))]
impl core::error::Error for IoError {}

/// Construct an "unexpected EOF" [`IoError`].
#[inline]
#[must_use]
pub fn unexpected_eof() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "unexpected eof")
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::UnexpectedEof
    }
}

/// Construct an "interrupted operation" [`IoError`].
#[inline]
#[must_use]
pub fn interrupted() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::from(std::io::ErrorKind::Interrupted)
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::Interrupted
    }
}

/// Construct an "invalid seek" [`IoError`].
#[inline]
#[must_use]
pub fn invalid_seek() -> IoError {
    #[cfg(feature = "std")]
    {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid seek")
    }
    #[cfg(not(feature = "std"))]
    {
        IoError::InvalidSeek
    }
}

/// Returns `true` when `err` represents an unexpected-EOF condition.
#[inline]
#[must_use]
pub fn is_unexpected_eof(err: &IoError) -> bool {
    #[cfg(feature = "std")]
    {
        err.kind() == std::io::ErrorKind::UnexpectedEof
    }
    #[cfg(not(feature = "std"))]
    {
        matches!(err, IoError::UnexpectedEof)
    }
}

/// Returns `true` when `err` represents an interrupted operation.
#[inline]
#[must_use]
pub fn is_interrupted(err: &IoError) -> bool {
    #[cfg(feature = "std")]
    {
        err.kind() == std::io::ErrorKind::Interrupted
    }
    #[cfg(not(feature = "std"))]
    {
        matches!(err, IoError::Interrupted)
    }
}
