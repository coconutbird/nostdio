//! Vectored I/O buffer types.

#[cfg(feature = "std")]
pub use std::io::{IoSlice, IoSliceMut};

/// A borrowed byte buffer for vectored writes.
#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct IoSlice<'a>(&'a [u8]);

#[cfg(not(feature = "std"))]
impl<'a> IoSlice<'a> {
    /// Create a vectored-write buffer over `buf`.
    #[must_use]
    pub const fn new(buf: &'a [u8]) -> Self {
        Self(buf)
    }

    /// Remove the first `n` bytes from this buffer.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the remaining length.
    pub fn advance(&mut self, n: usize) {
        self.0 = &self.0[n..];
    }

    /// Advance across a mutable slice of vectored-write buffers.
    ///
    /// Fully consumed buffers are removed from the front of `bufs`.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the combined remaining length.
    #[expect(
        clippy::mut_mut,
        reason = "the signature matches std::io::IoSlice::advance_slices"
    )]
    pub fn advance_slices(bufs: &mut &mut [Self], mut n: usize) {
        while n > 0 {
            let first = bufs.first_mut().expect("advance exceeds buffer length");
            let count = first.len();
            if n < count {
                first.advance(n);
                return;
            }
            n -= count;
            *bufs = core::mem::take(bufs).split_at_mut(1).1;
        }
    }
}

#[cfg(not(feature = "std"))]
impl AsRef<[u8]> for IoSlice<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::Deref for IoSlice<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

/// A borrowed byte buffer for vectored reads.
#[cfg(not(feature = "std"))]
#[derive(Debug)]
#[repr(transparent)]
pub struct IoSliceMut<'a>(&'a mut [u8]);

#[cfg(not(feature = "std"))]
impl<'a> IoSliceMut<'a> {
    /// Create a vectored-read buffer over `buf`.
    #[must_use]
    pub const fn new(buf: &'a mut [u8]) -> Self {
        Self(buf)
    }

    /// Remove the first `n` bytes from this buffer.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the remaining length.
    pub fn advance(&mut self, n: usize) {
        let buf = core::mem::take(&mut self.0);
        self.0 = &mut buf[n..];
    }

    /// Advance across a mutable slice of vectored-read buffers.
    ///
    /// Fully consumed buffers are removed from the front of `bufs`.
    ///
    /// # Panics
    ///
    /// Panics when `n` exceeds the combined remaining length.
    #[expect(
        clippy::mut_mut,
        reason = "the signature matches std::io::IoSliceMut::advance_slices"
    )]
    pub fn advance_slices(bufs: &mut &mut [Self], mut n: usize) {
        while n > 0 {
            let first = bufs.first_mut().expect("advance exceeds buffer length");
            let count = first.len();
            if n < count {
                first.advance(n);
                return;
            }
            n -= count;
            *bufs = core::mem::take(bufs).split_at_mut(1).1;
        }
    }
}

#[cfg(not(feature = "std"))]
impl AsRef<[u8]> for IoSliceMut<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl AsMut<[u8]> for IoSliceMut<'_> {
    fn as_mut(&mut self) -> &mut [u8] {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::Deref for IoSliceMut<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

#[cfg(not(feature = "std"))]
impl core::ops::DerefMut for IoSliceMut<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
    }
}
