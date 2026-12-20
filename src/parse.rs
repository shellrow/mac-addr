use crate::ParseMacAddrError::{self, *};

// Preserve the numeric grammar and left-to-right errors of FromStr and Serde.
pub(crate) fn numeric<const N: usize>(s: &str) -> Result<[u8; N], ParseMacAddrError> {
    let mut octets = [0; N];
    let mut parts = s.split(':');
    for octet in &mut octets {
        let part = parts.next().ok_or(TooFewComponents)?;
        *octet = u8::from_str_radix(part, 16).map_err(|_| InvalidComponent)?;
    }
    if parts.next().is_some() {
        return Err(TooManyComponents);
    }
    Ok(octets)
}

fn digit(byte: u8) -> Result<u8, ParseMacAddrError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(InvalidComponent),
    }
}

// Read at most two digits and one separator per octet, even for oversized input.
pub(crate) fn fixed<const N: usize>(s: &str) -> Result<[u8; N], ParseMacAddrError> {
    let mut octets = [0; N];
    let mut bytes = s.bytes();
    for (i, octet) in octets.iter_mut().enumerate() {
        let hi = digit(bytes.next().ok_or(InvalidComponent)?)?;
        let lo = digit(bytes.next().ok_or(InvalidComponent)?)?;
        *octet = hi << 4 | lo;
        match bytes.next() {
            Some(b':') if i + 1 == N => return Err(TooManyComponents),
            Some(b':') => (),
            Some(_) => return Err(InvalidComponent),
            None if i + 1 < N => return Err(TooFewComponents),
            None => (),
        }
    }
    Ok(octets)
}
