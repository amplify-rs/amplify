<!-- markdownlint-disable MD033 -->
<div align="center">

# `amplify`

**One dependency for the Rust Amplify family.**

[![Build](https://github.com/rust-amplify/rust-amplify/workflows/Build/badge.svg)](https://github.com/rust-amplify/rust-amplify/actions)
[![Tests](https://github.com/rust-amplify/rust-amplify/workflows/Tests/badge.svg)](https://github.com/rust-amplify/rust-amplify/actions)
[![crates.io](https://img.shields.io/crates/v/amplify)](https://crates.io/crates/amplify)
[![Docs](https://docs.rs/amplify/badge.svg)](https://docs.rs/amplify)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](./LICENSE)

</div>

`amplify` is the facade and shared utility crate for the Rust Amplify family. It
re-exports the family crates and keeps a small set of wrappers, derive targets,
macros, and utilities used across them. It is not a zero-dependency crate: the
facade depends on `collections-traits`, `amplify_num`, `amplify_str`,
`amplify_io`, `confined`, and `confined_io`.

- Rust edition: 2021
- Minimum supported Rust version: 1.100
- `no_std` is supported with `--no-default-features`; `alloc` and `std` are
  independently selectable features.

## The Amplify family

| Crate | Purpose |
| --- | --- |
| [`collections-traits`](https://crates.io/crates/collections-traits) | Generic collection traits and `ByteArray` / `FromSliceError` |
| [`amplify_num`](https://crates.io/crates/amplify_num) | Bit-sized integers, big integers, and optional hexadecimal conversions |
| [`amplify_str`](https://crates.io/crates/amplify_str) | Safe `#![no_std]` ASCII character sets, `AsciiStr` / `AsciiString`, `astr!` / `ascii!`, stringly conversions, and Serde helpers |
| [`amplify_io`](https://crates.io/crates/amplify_io) | Byte counters, stream splitting (`SplitIo`), `IoError`, `CursorDeque`, and deque traits |
| [`confined`](https://crates.io/crates/confined) | Bounded collections and fixed-length `Array` / `Bytes*` wrappers |
| [`confined_io`](https://crates.io/crates/confined_io) | Byte-confined streaming readers, writers, and bidirectional streams |
| [`amplify_derive`](https://crates.io/crates/amplify_derive) | Derives for wrappers, formatting, errors, and conversions |
| [`amplify_syn`](https://crates.io/crates/amplify_syn) | Helpers for procedural-macro authors |
| `amplify` | Family facade and shared utilities |

The facade re-exports `collections-traits` as `amplify::collections`,
`amplify_num` as `amplify::num`, its hexadecimal module as `amplify::hex`,
`amplify_str` as `amplify::str` (with `amplify::ascii`, `amplify::stringly`, and
optional `amplify::serde` at the crate root), `confined` as `amplify::confined`,
`confined_io` as `amplify::confined_io`, and combines `amplify_io` with
`confined_io` under `amplify::io`. Family types therefore use the same
underlying crate versions as the standalone dependencies.

```rust
use amplify::{confined, num};
use amplify::hex::FromHex;

let values = amplify::tiny_vec![1u8, 2, 3];
let length: num::u24 = values.len_u24();
assert_eq!(length, 3u16.into());

let bytes: confined::TinyBlob = confined::TinyBlob::from_hex("0102").unwrap();
assert_eq!(bytes.as_slice(), &[1, 2]);
```

## Modules and compatibility paths

| Path | Contents |
| --- | --- |
| `amplify::array` | Re-export of `confined::array` (`Array`, `FromSliceError`, and `Bytes*`), also re-exported at the crate root |
| `amplify::ascii` | Re-export of `amplify_ascii` (`AsciiCharset`, 25 charsets, `AsciiStr`, `astr!`, and `alloc`-gated `AsciiString` / `ascii!`) |
| `amplify::collections` | Re-export of `collections-traits` (`Collection*`, `ByteArray`, `FromSliceError`) |
| `amplify::confined` | Re-export of `confined` bounded collections and `Array` |
| `amplify::confined_io` | Re-export of `confined_io` byte-confined streaming I/O |
| `amplify::error` | `MultiError` error type |
| `amplify::io` | Combined re-export of `amplify_io` (`ReadCounter`, `WriteCounter`, `IoCounter`, `SplitIo`, `CursorDeque`, `IoError`, deque traits) and `confined_io` (`ConfinedReader`, `ConfinedWriter`, `ConfinedIo`, `amplify::io::confined`); standard I/O adapters require `std` |
| `amplify::serde` | Re-export of `amplify_serde` (`DeserBorrowStr`, `serialize`, and `deserialize`; requires `serde`) |
| `amplify::str` | Re-export of `amplify_str` (`ascii`, `stringly`, optional `serde`, and `alloc`-gated `s!`) |
| `amplify::strategy` | Generic implementation strategy helper `Holder` |
| `amplify::stringly` | Re-export of `amplify_stringly` declarative `TryFrom` / `From` string conversion macros |
| `amplify::traits` | `Wrapper`, `WrapperMut`, `ByteArray`, and `IntoMultiError` |
| `amplify::wrapper` | `Wrapper` and `WrapperMut` traits, also re-exported at the root |

Derive output relies on the stable paths `amplify::Wrapper`,
`amplify::WrapperMut`, and (when enabled) `amplify::hex`.

## Features

Default features are `std`, `derive`, and `hex`.

| Feature | Enables |
| --- | --- |
| `alloc` | Allocation-backed family collections, deque traits, and constructor macros |
| `std` | `alloc`, standard-library integrations, `amplify_io/std`, and `confined_io` |
| `derive` | Re-export of `amplify_derive` macros |
| `proc_attr` | Re-export of `amplify_syn` helpers |
| `hex` | Hexadecimal support in `amplify_num` and `confined` |
| `serde` | Serde support forwarded to family crates |
| `ascii` / `ascii-serde` | Backwards-compatible aliases enabling `alloc` (+ `serde`) for `AsciiString` and confined ASCII types |
| `indexmap`, `hashbrown`, `heapless` | Optional confined collection backends |
| `rand` | Random byte-array generation forwarded to `confined/rand` |
| `stringly_conversions` | Backwards-compatible alias enabling `alloc`-backed `amplify::stringly` macros (`amplify::stringly` is always re-exported) |

`serde` does not implicitly enable `std`; enable `alloc` when using Serde with
allocation-backed values. `rand` users targeting WebAssembly must select the
appropriate `getrandom` backend in their application.

## 4.x to 5.0 migration

5.0 intentionally changes APIs while adopting the new `collections-traits`,
`amplify_num`, `amplify_str`, `amplify_io`, `confined`, `confined_io`,
`amplify_derive`, and `amplify_syn` releases:

| 4.x | 5.0 |
| --- | --- |
| `amplify::IoError`, `WriteCounter`, `ConfinedIo`, `CursorDeque` | `amplify::io::{IoError, WriteCounter, ConfinedIo, CursorDeque}` |
| `amplify::JoinSplit` | `amplify::io::SplitIo` with `std` enabled |
| `amplify::MultiError`, `IntoMultiError` | `amplify::error::MultiError`, `amplify::traits::IntoMultiError` |
| `amplify::stringly_conversions` | `amplify::stringly` (and `amplify::serde` for `DeserBorrowStr` / `#[serde(with = "...")]` helpers) |
| External `ascii` re-export | `amplify::ascii` (`amplify_ascii` charsets, `AsciiStr`, `AsciiString`, `astr!`, `ascii!`) |
| `amplify::FlagVec`, `Dumb` / `dumb!`, `AsAny`, `ident!`, `ffi` / `c_raw` | Removed |
| `RawArray` and `from_slice_unsafe` | Removed; use `ByteArray` or checked slice constructors |
| Generic `Array::from_slice` returning `Option` | Use `Array::copy_from_slice`; byte arrays now have `Array::from_slice` returning `Result` |
| `amplify::confinement` | Use `amplify::confined` |

The `smallvec` feature has been removed. Use the collection backends provided
by `confined` (`indexmap`, `hashbrown`, or `heapless`) where appropriate.

## Build and test

```sh
cargo test --all-features
cargo check --all-targets --no-default-features
```
