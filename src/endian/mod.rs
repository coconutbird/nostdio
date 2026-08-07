//! Endian-aware reading and writing extensions.

mod read;
mod runtime;
mod write;

pub use read::{ReadBe, ReadLe, read_null_terminated_string};
pub use runtime::{Endian, ReadEndian, WriteEndian};
pub use write::{WriteBe, WriteLe};
