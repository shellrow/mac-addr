use crate::ParseMacAddrError;
#[cfg(any(feature = "std", feature = "alloc"))]
use alloc::string::{String, ToString};
use core::fmt;
use core::str::FromStr;

/// A 48-bit MAC address (EUI-48).
///
/// The public `repr(C)` fields are 6 consecutive bytes in display order,
/// with alignment one. [`Self::octets`] copies them and [`AsRef`] borrows them.
#[repr(C)]
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Default, Debug)]
pub struct MacAddr(pub u8, pub u8, pub u8, pub u8, pub u8, pub u8);

impl MacAddr {
    /// Constructs a new [`MacAddr`] from six octets.
    #[inline]
    pub const fn new(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8) -> MacAddr {
        MacAddr(a, b, c, d, e, f)
    }

    /// Constructs from a `[u8; 6]` array.
    #[inline]
    pub const fn from_octets(octets: [u8; 6]) -> MacAddr {
        MacAddr(
            octets[0], octets[1], octets[2], octets[3], octets[4], octets[5],
        )
    }

    /// Returns the 6 octets backing this address.
    #[inline]
    pub const fn octets(&self) -> [u8; 6] {
        [self.0, self.1, self.2, self.3, self.4, self.5]
    }

    /// Returns a colon-separated lowercase hex string (`xx:xx:xx:xx:xx:xx`).
    #[cfg(any(feature = "std", feature = "alloc"))]
    #[inline]
    pub fn address(&self) -> String {
        self.to_string()
    }

    /// Returns the all-zeros address.
    #[inline]
    pub const fn zero() -> MacAddr {
        MacAddr(0, 0, 0, 0, 0, 0)
    }

    /// Returns the broadcast address (`ff:ff:ff:ff:ff:ff`).
    #[inline]
    pub const fn broadcast() -> MacAddr {
        MacAddr(0xff, 0xff, 0xff, 0xff, 0xff, 0xff)
    }

    /// Parses exactly 6 colon-separated pairs of ASCII hex digits in either case.
    ///
    /// Unlike [`FromStr`], this rejects signs and variable-width components.
    ///
    /// # Errors
    ///
    /// Returns [`ParseMacAddrError`] for a malformed component or wrong component count.
    pub fn try_from_hex_format(s: &str) -> Result<Self, ParseMacAddrError> {
        crate::parse::fixed(s).map(Self::from_octets)
    }

    /// Parses fixed-width hex, returning [`Self::zero`] on any error.
    ///
    /// Use [`Self::try_from_hex_format`] to distinguish invalid input from a valid
    /// all-zero address.
    #[inline]
    pub fn from_hex_format(s: &str) -> Self {
        Self::try_from_hex_format(s).unwrap_or_else(|_| Self::zero())
    }

    /// Tests whether all six octets are `ff`.
    #[inline]
    pub const fn is_broadcast(&self) -> bool {
        self.0 == 0xff
            && self.1 == 0xff
            && self.2 == 0xff
            && self.3 == 0xff
            && self.4 == 0xff
            && self.5 == 0xff
    }

    /// Tests whether every octet is zero.
    #[inline]
    pub const fn is_zero(&self) -> bool {
        self.0 | self.1 | self.2 | self.3 | self.4 | self.5 == 0
    }

    /// Tests the group bit (bit 0 of the first octet), including all-ones addresses.
    #[inline]
    pub const fn is_multicast(&self) -> bool {
        self.0 & 0x01 == 0x01
    }

    /// Tests whether the group bit is clear, including the all-zero address.
    #[inline]
    pub const fn is_unicast(&self) -> bool {
        !self.is_multicast()
    }

    /// Tests the local bit (bit 1 of the first octet).
    #[inline]
    pub const fn is_locally_administered(&self) -> bool {
        self.0 & 0x02 == 0x02
    }

    /// Tests whether the local bit is clear. This does not verify assignment.
    #[inline]
    pub const fn is_universal(&self) -> bool {
        !self.is_locally_administered()
    }

    /// Returns the first three octets without checking for an assigned OUI.
    #[inline]
    pub const fn oui(&self) -> [u8; 3] {
        [self.0, self.1, self.2]
    }
}

impl fmt::Display for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(self, f)
    }
}

impl fmt::LowerHex for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::format::write_hex(f, &self.octets(), false)
    }
}

impl fmt::UpperHex for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::format::write_hex(f, &self.octets(), true)
    }
}

impl FromStr for MacAddr {
    type Err = ParseMacAddrError;

    /// Parses colon-separated hexadecimal octets, allowing variable widths
    /// and an optional leading `+` per octet.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        crate::parse::numeric(s).map(Self::from_octets)
    }
}

impl From<[u8; 6]> for MacAddr {
    #[inline]
    fn from(v: [u8; 6]) -> Self {
        MacAddr::from_octets(v)
    }
}

impl From<MacAddr> for [u8; 6] {
    #[inline]
    fn from(m: MacAddr) -> Self {
        m.octets()
    }
}

impl TryFrom<&[u8]> for MacAddr {
    type Error = ();

    #[inline]
    fn try_from(s: &[u8]) -> Result<Self, Self::Error> {
        <[u8; 6]>::try_from(s)
            .map(Self::from_octets)
            .map_err(|_| ())
    }
}

impl AsRef<[u8; 6]> for MacAddr {
    #[inline]
    fn as_ref(&self) -> &[u8; 6] {
        // SAFETY: repr(C) places the 6 initialized u8 fields in order without
        // padding. The array has the same size and alignment (one-byte aligned).
        // The shared borrow covers only self and retains its lifetime.
        unsafe { &*core::ptr::from_ref(self).cast::<[u8; 6]>() }
    }
}
