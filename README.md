# nostdio

`no_std`-compatible I/O traits (`Read`, `Write`, `Seek`) with optional `std` re-exports, cursors, and progress reporting.

## Quick start

```rust
use nostdio::{SliceCursor, ReadLe};

let data = [0x01, 0x00, 0x02, 0x00];
let mut cur = SliceCursor::new(&data);

assert_eq!(cur.read_u16_le().unwrap(), 1);
assert_eq!(cur.read_u16_le().unwrap(), 2);
```

## Features

| Feature | Effect                                                                        |
| ------- | ----------------------------------------------------------------------------- |
| `std`   | Re-exports `Read`, `Write`, `Seek`, `SeekFrom`, and `IoError` from `std::io`. |

Without `std`, minimal replacement traits are provided so that crates can be compiled for bare-metal targets.

## Overview

- **Cursors** — `SliceCursor` (read-only over `&[u8]`) and `MutCursor` (read/write over `&mut Vec<u8>`).
- **Endian-aware I/O** — `ReadLe` / `ReadBe` and `WriteLe` / `WriteBe` extension traits for typed little-endian and big-endian helpers. `ReadEndian` / `WriteEndian` accept a runtime `Endian` parameter.
- **Progress reporting** — The `Progress` trait provides a standard interface for long-running operations to report progress and support cancellation.

## License

MIT
