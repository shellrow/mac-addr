# mac-addr [![Crates.io](https://img.shields.io/crates/v/mac-addr.svg)](https://crates.io/crates/mac-addr) [![License](https://img.shields.io/crates/l/mac-addr.svg)](LICENSE)

Lightweight EUI-48 (`MacAddr`) and EUI-64 (`MacAddr8`) types for Rust 1.85+.
Both work in `no_std` and have no dependencies by default.

[API documentation](https://docs.rs/mac-addr/latest/mac_addr/)

```toml
[dependencies]
mac-addr = "0.4"
```

```rust
use mac_addr::{MacAddr, MacAddr8};

let mac = MacAddr::try_from_hex_format("02:00:00:00:00:AB").unwrap();
assert_eq!(mac.to_string(), "02:00:00:00:00:ab");
assert_eq!(mac.octets(), [2, 0, 0, 0, 0, 0xab]);

let wide = MacAddr8::from_eui48(mac);
assert_eq!(wide.to_eui48(), Some(mac));
```

Use `try_from_hex_format` for exactly two hex digits per octet.
`str::parse` also accepts variable widths and a leading `+` per octet.

## Features

For `no_std`, set `default-features = false`. Parsing and formatting with
`Display`, `LowerHex` and `UpperHex` require no allocation.

| Feature | Effect |
| --- | --- |
| `std` (default) | Enables the standard library and `address()` on both types. |
| `alloc` | Enables `address()` without `std`. |
| `serde` | Uses lowercase colon-separated text for human-readable formats and bytes for binary formats. |

## Upgrading from 0.3

- `MacAddr::from_hex_format` now returns the all-zero address for **any** malformed input. Use `try_from_hex_format` to distinguish errors from a valid zero address.
- `Display` now propagates writer errors. The text, byte layout, `FromStr` grammar and Serde formats are unchanged.
- Enable Serde's `derive` feature directly if you use its derive macros.
- Align dependencies that exchange these types on 0.4. To cross versions explicitly, use `MacAddr::from_octets(old.octets())`.
