use core::fmt;

// A single write lets fixed-size sinks check capacity for the entire address.
pub(crate) fn write_hex(f: &mut fmt::Formatter<'_>, octets: &[u8], upper: bool) -> fmt::Result {
    let digits = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut buf = [b':'; 8 * 3 - 1];
    let text = &mut buf[..octets.len() * 3 - 1];
    for (pair, &byte) in text.chunks_mut(3).zip(octets) {
        pair[0] = digits[(byte >> 4) as usize];
        pair[1] = digits[(byte & 0x0f) as usize];
    }
    f.write_str(core::str::from_utf8(text).expect("hex digits and colons are ASCII"))
}
