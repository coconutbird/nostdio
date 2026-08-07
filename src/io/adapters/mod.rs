//! Reader adapter types.

#[cfg(not(feature = "std"))]
mod bytes;
#[cfg(not(feature = "std"))]
mod chain;
#[cfg(not(feature = "std"))]
mod lines;
#[cfg(not(feature = "std"))]
mod split;
#[cfg(not(feature = "std"))]
mod take;

#[cfg(feature = "std")]
pub use std::io::{Bytes, Chain, Lines, Split, Take};

#[cfg(not(feature = "std"))]
pub use self::{bytes::Bytes, chain::Chain, lines::Lines, split::Split, take::Take};
