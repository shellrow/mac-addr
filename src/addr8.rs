use crate::{MacAddr, ParseMacAddrError};
#[cfg(any(feature = "std", feature = "alloc"))]
use alloc::string::{String, ToString};
use core::fmt;
use core::str::FromStr;

/// A 64-bit address (EUI-64).
///
/// The public `repr(C)` fields are 8 consecutive bytes in display order,
/// with alignment one. [`Self::octets`] copies them and [`AsRef`] borrows them.
#[repr(C)]
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Default, Debug)]
pub struct MacAddr8(
    pub u8,
    pub u8,
    pub u8,
    pub u8,
    pub u8,
    pub u8,
    pub u8,
    pub u8,
);

impl MacAddr8 {
    /// Constructs a new [`MacAddr8`] from eight octets.
    #[inline]
    #[allow(
        clippy::too_many_arguments,
        reason = "Keep the eight-octet constructor compatible with 0.3"
    )]
    pub const fn new(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> MacAddr8 {
        MacAddr8(a, b, c, d, e, f, g, h)
    }

    /// Constructs from a `[u8; 8]` array.
    #[inline]
    pub const fn from_octets(octets: [u8; 8]) -> MacAddr8 {
        MacAddr8(
            octets[0], octets[1], octets[2], octets[3], octets[4], octets[5], octets[6], octets[7],
        )
    }

    /// Returns the 8 octets backing this address.
    #[inline]
    pub const fn octets(&self) -> [u8; 8] {
        [
            self.0, self.1, self.2, self.3, self.4, self.5, self.6, self.7,
        ]
    }

    /// Returns a colon-separated lowercase hex string (`xx:xx:xx:xx:xx:xx:xx:xx`).
    #[cfg(any(feature = "std", feature = "alloc"))]
    #[inline]
    pub fn address(&self) -> String {
        self.to_string()
    }

    /// Returns the all-zero address.
    #[inline]
    pub const fn zero() -> Self {
        Self::from_octets([0; 8])
    }

    /// Parses exactly 8 colon-separated pairs of ASCII hex digits in either case.
    ///
    /// Unlike [`FromStr`], this rejects signs and variable-width components.
    ///
    /// # Errors
    ///
    /// Returns [`ParseMacAddrError`] for a malformed component or wrong component count.
    pub fn try_from_hex_format(s: &str) -> Result<Self, ParseMacAddrError> {
        crate::parse::fixed(s).map(Self::from_octets)
    }

    /// Tests whether every octet is zero.
    #[inline]
    pub const fn is_zero(&self) -> bool {
        self.0 | self.1 | self.2 | self.3 | self.4 | self.5 | self.6 | self.7 == 0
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

    /// Converts from EUI-48 (`MacAddr`) to EUI-64 by inserting `ff:fe`.
    ///
    /// The U/L bit is unchanged. IPv6 Modified EUI-64 also inverts that bit
    /// ([RFC 4291, Appendix A](https://www.rfc-editor.org/rfc/rfc4291#appendix-A)).
    ///
    /// ```
    /// use mac_addr::{MacAddr, MacAddr8};
    /// let mac = MacAddr::new(0, 0x25, 0x96, 0x12, 0x34, 0x56);
    /// let wide = MacAddr8::from_eui48(mac);
    /// assert_eq!(wide.to_string(), "00:25:96:ff:fe:12:34:56");
    /// assert_eq!(wide.to_eui48(), Some(mac));
    /// ```
    #[inline]
    pub const fn from_eui48(mac: MacAddr) -> MacAddr8 {
        let [a, b, c, d, e, f] = mac.octets();
        MacAddr8(a, b, c, 0xff, 0xfe, d, e, f)
    }

    /// Converts to EUI-48 if the EUI-64 matches the `ff:fe` embedding pattern.
    ///
    /// A match alone cannot establish how the address was generated.
    #[inline]
    pub const fn to_eui48(&self) -> Option<MacAddr> {
        if self.3 == 0xff && self.4 == 0xfe {
            Some(MacAddr::new(self.0, self.1, self.2, self.5, self.6, self.7))
        } else {
            None
        }
    }
}

impl fmt::Display for MacAddr8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(self, f)
    }
}

impl fmt::LowerHex for MacAddr8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::format::write_hex(f, &self.octets(), false)
    }
}

impl fmt::UpperHex for MacAddr8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::format::write_hex(f, &self.octets(), true)
    }
}

impl FromStr for MacAddr8 {
    type Err = ParseMacAddrError;

    /// Parses colon-separated hexadecimal octets, allowing variable widths
    /// and an optional leading `+` per octet.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        crate::parse::numeric(s).map(Self::from_octets)
    }
}

impl From<[u8; 8]> for MacAddr8 {
    #[inline]
    fn from(v: [u8; 8]) -> Self {
        MacAddr8::from_octets(v)
    }
}

impl From<MacAddr8> for [u8; 8] {
    #[inline]
    fn from(m: MacAddr8) -> Self {
        m.octets()
    }
}

impl TryFrom<&[u8]> for MacAddr8 {
    type Error = ();

    #[inline]
    fn try_from(s: &[u8]) -> Result<Self, Self::Error> {
        <[u8; 8]>::try_from(s)
            .map(Self::from_octets)
            .map_err(|_| ())
    }
}

impl AsRef<[u8; 8]> for MacAddr8 {
    #[inline]
    fn as_ref(&self) -> &[u8; 8] {
        // SAFETY: repr(C) places the 8 initialized u8 fields in order without
        // padding. The array has the same size and alignment (one-byte aligned).
        // The shared borrow covers only self and retains its lifetime.
        unsafe { &*core::ptr::from_ref(self).cast::<[u8; 8]>() }
    }
}
