//! `no_std`-compatible I/O traits and helpers.
//!
//! This crate provides [`Read`], [`BufRead`], [`Write`], and [`Seek`] traits
//! that work consistently in `no_std` and `std` environments, along with a
//! cursor, endian-aware reading/writing extension traits, and a
//! progress-reporting interface.
//!
//! # Quick start
//!
//! ```
//! use nostdio::{Cursor, ReadLe};
//!
//! let data = [0x01, 0x00, 0x02, 0x00];
//! let mut cur = Cursor::new(&data);
//!
//! assert_eq!(cur.read_u16_le().unwrap(), 1);
//! assert_eq!(cur.read_u16_le().unwrap(), 2);
//! ```
//!
//! # Feature flags
//!
//! | Feature | Effect |
//! |---------|--------|
//! | `std`   | Re-exports the core I/O traits, vectored-buffer types, seek types, and error type from `std::io`. |
//!
//! Without `std`, compatible replacements are provided so that crates can be
//! compiled for bare-metal targets. Standard-style implementations cover byte
//! slices, vectors, `VecDeque<u8>`, and boxed or mutable references.
//! Stable reader adapters and buffered helpers such as [`Read::chain`],
//! [`Read::take`], [`BufRead::read_line`], and [`BufRead::lines`] are available
//! in both configurations.
//!
//! # Cursors
//!
//! [`Cursor`] mirrors the stable behavior of `std::io::Cursor` while remaining
//! available without `std`. It can own or borrow storage, read any
//! `AsRef<[u8]>`, grow vectors, and write fixed-size mutable buffers.
//!
//! # Endian-aware reading and writing
//!
//! The [`ReadLe`] / [`ReadBe`] and [`WriteLe`] / [`WriteBe`] extension
//! traits add typed little-endian and big-endian helpers for fixed-width
//! integers through `u128` and `i128`, plus `f32` and `f64`, to any [`Read`] or
//! [`Write`] implementation. They are blanket-implemented, so importing the
//! trait is all you need.
//!
//! When the byte order is only known at runtime, [`ReadEndian`] /
//! [`WriteEndian`] accept an [`Endian`] parameter and dispatch
//! accordingly (e.g. `cur.read_u32(Endian::Big)`).
//!
//! # Progress reporting
//!
//! The [`Progress`] trait provides a standard way for long-running
//! operations to report progress and support cancellation.  A blanket
//! impl lets closures `FnMut(u64, u64) -> bool` be used directly, and
//! [`NoProgress`] is a zero-cost no-op implementation.

#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

mod cursor;
mod endian;
mod io;
mod progress;

// Re-export everything at the crate root for a flat public API.
pub use cursor::*;
pub use endian::*;
pub use io::*;
pub use progress::*;
