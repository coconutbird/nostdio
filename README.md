# nostdio

[![crates.io](https://img.shields.io/crates/v/nostdio.svg)](https://crates.io/crates/nostdio)

`nostdio` provides `no_std`-compatible I/O traits and helpers for working with
byte streams in embedded, bare-metal, and standard-library applications.

The crate includes:

- `Read`, `BufRead`, `Write`, and `Seek` traits
- a generic in-memory `Cursor<T>`
- little-endian and big-endian typed I/O
- progress reporting with cancellation support

## Quick start

Read typed values from borrowed bytes:

```rust
use nostdio::{Cursor, ReadLe};

let data = [0x01, 0x00, 0x02, 0x00];
let mut cursor = Cursor::new(&data);

assert_eq!(cursor.read_u16_le().unwrap(), 1);
assert_eq!(cursor.read_u16_le().unwrap(), 2);
```

Write typed values to an owned vector:

```rust
use nostdio::{Cursor, WriteBe};

let mut cursor = Cursor::new(Vec::new());
cursor.write_u16_be(0x1234).unwrap();
cursor.write_u32_be(5).unwrap();

assert_eq!(
    cursor.into_inner(),
    [0x12, 0x34, 0x00, 0x00, 0x00, 0x05],
);
```

## Cursor

`Cursor<T>` follows the stable, downstream-usable API and I/O behavior of
`std::io::Cursor`.

- Any `T: AsRef<[u8]>` can be read, buffered, and sought.
- `Vec<u8>` and `&mut Vec<u8>` support growable writes and zero-filled gaps.
- `&mut [u8]`, `[u8; N]`, and `Box<[u8]>` support fixed-capacity writes.
- Scalar and vectored reads and writes update the cursor position consistently
  with `std::io::Cursor`.

Nightly-only standard-library APIs, such as `Cursor::split` and
`Cursor::split_mut`, are not included.

## `std` and `no_std`

| Feature | Effect                                                                                                    |
| ------- | --------------------------------------------------------------------------------------------------------- |
| `std`   | Re-exports the core I/O traits, vectored-buffer types, seek types, and error type directly from `std::io`. |

The `std` feature is disabled by default:

```toml
[dependencies]
nostdio = "0.2"
```

Enable it when interoperability with the standard I/O traits is required:

```toml
[dependencies]
nostdio = { version = "0.2", features = ["std"] }
```

Without `std`, the crate provides compact replacements for the core operations
it uses. The crate requires `alloc`, but not the standard library, and is
checked against the `thumbv7em-none-eabihf` bare-metal target.

The no-std traits include standard-style implementations for byte slices,
vectors, and `VecDeque<u8>`, plus forwarding implementations for `&mut T` and
`Box<T>`. Stable reader adapters and buffered helpers are also available,
including `bytes`, `chain`, `take`, `read_until`, `read_line`, `split`, and
`lines`; writers support `write_fmt` and the `write!` macro.

## Endian-aware I/O

`ReadLe`, `ReadBe`, `WriteLe`, and `WriteBe` add typed methods to every
compatible reader or writer. They support every fixed-width integer type
through `u128` and `i128`, along with `f32` and `f64`. `ReadEndian` and
`WriteEndian` accept an `Endian` value when byte order is selected at runtime.

## Migrating from 0.1

Version 0.2 replaces `SliceCursor` and `MutCursor` with the generic
`Cursor<T>`. Use `Cursor::new(data)` for borrowed or owned readable storage and
`Cursor::new(&mut buffer)` for a borrowed `Vec<u8>`. Cursor positions are now
`u64`, and seeking follows `std::io::Cursor`, including positions beyond the
end of the wrapped storage.

## Progress reporting

`Progress` provides a common interface for reporting completion and requesting
cancellation. Closures implementing `FnMut(u64, u64) -> bool` can be used
directly, while `NoProgress` is a no-op implementation.

## Minimum supported Rust version

The minimum supported Rust version is 1.85. The `rust-version` field is a lower
bound; this repository does not pin the active Rust toolchain.

CI checks the default and `std` configurations on stable and Rust 1.85, denies
Clippy's `pedantic` lint group and missing documentation, builds API
documentation with warnings denied, checks a bare-metal target, and enforces at
least 90% line coverage. CI also verifies the publishable crate package.

## License

MIT
