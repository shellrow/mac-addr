//! Six- and eight-octet MAC addresses with allocation-free parsing and formatting.
//!
//! ```
//! use mac_addr::{MacAddr, ParseMacAddrError};
//!
//! let mac = MacAddr::try_from_hex_format("02:00:00:00:00:AB")?;
//! assert_eq!(mac.octets(), [2, 0, 0, 0, 0, 0xab]);
//! assert_eq!(mac.to_string(), "02:00:00:00:00:ab");
//! assert_eq!(format!("{mac:X}"), "02:00:00:00:00:AB");
//! assert!(MacAddr::try_from_hex_format("02:00:00:00:00:ZZ").is_err());
//! # Ok::<(), ParseMacAddrError>(())
//! ```
//!
//! # Text formats
//!
//! [`MacAddr::try_from_hex_format`] and [`MacAddr8::try_from_hex_format`] require
//! exactly two ASCII hex digits per octet, separated by colons. Components are
//! checked left to right. An empty component is invalid. A colon after the final
//! valid octet indicates an extra component.
//!
//! [`FromStr`](core::str::FromStr) accepts the same number of colon-separated
//! octets but parses each as a hexadecimal `u8`, allowing a leading `+` and
//! variable widths. Both parsers accept either case.
//!
//! ```
//! use mac_addr::MacAddr;
//! let text = "0:1:02:003:+4:5";
//! assert_eq!(text.parse(), Ok(MacAddr(0, 1, 2, 3, 4, 5)));
//! assert!(MacAddr::try_from_hex_format(text).is_err());
//! ```
//!
//! [`Display`](core::fmt::Display) and [`LowerHex`](core::fmt::LowerHex) emit
//! lowercase pairs separated by colons. [`UpperHex`](core::fmt::UpperHex) uses uppercase.
//!
//! # Features
//!
//! Disable the default `std` feature for `no_std`. Either `std` or `alloc` enables
//! the owned string method `address()` on both types.
//!
//! The independent `serde` feature uses `Display` and `FromStr` for human-readable
//! formats. Binary serializers receive `serialize_bytes` with exactly six or eight
//! octets. Any length prefix depends on the format.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(any(feature = "std", feature = "alloc"))]
extern crate alloc;

mod addr;
mod addr8;
mod error;
mod format;
mod parse;
#[cfg(feature = "serde")]
mod serde_impl;

pub use addr::MacAddr;
pub use addr8::MacAddr8;
pub use error::ParseMacAddrError;
