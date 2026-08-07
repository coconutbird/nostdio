//! Core I/O traits, error types, adapters, and implementations.

mod adapters;
mod error;
#[cfg(not(feature = "std"))]
mod impls;
mod read;
mod seek;
mod vectored;
mod write;

pub use adapters::{Bytes, Chain, Lines, Split, Take};
pub use error::{
    IoError, interrupted, invalid_seek, is_interrupted, is_unexpected_eof, unexpected_eof,
};
pub use read::{BufRead, Read};
pub use seek::{Seek, SeekFrom};
pub use vectored::{IoSlice, IoSliceMut};
pub use write::Write;
