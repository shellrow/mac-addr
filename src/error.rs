use core::fmt;

/// Error returned when parsing a MAC address.
#[derive(Copy, Debug, PartialEq, Eq, Clone)]
pub enum ParseMacAddrError {
    /// Input contained more components than the address requires.
    TooManyComponents,
    /// Input contained fewer components than the address requires.
    TooFewComponents,
    /// A component was empty, out of range, or invalid for the selected format.
    InvalidComponent,
}

impl fmt::Display for ParseMacAddrError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match *self {
            ParseMacAddrError::TooManyComponents => "Too many components in a MAC address string",
            ParseMacAddrError::TooFewComponents => "Too few components in a MAC address string",
            ParseMacAddrError::InvalidComponent => "Invalid component in a MAC address string",
        };
        f.write_str(s)
    }
}

impl core::error::Error for ParseMacAddrError {}
