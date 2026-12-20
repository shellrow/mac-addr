use core::fmt::{self, Write};
use core::mem::offset_of;
use mac_addr::{MacAddr, MacAddr8, ParseMacAddrError::*};

#[test]
fn c_layout_and_byte_views() {
    assert_eq!((size_of::<MacAddr>(), align_of::<MacAddr>()), (6, 1));
    assert_eq!((size_of::<MacAddr8>(), align_of::<MacAddr8>()), (8, 1));
    assert_eq!(
        [
            offset_of!(MacAddr, 0),
            offset_of!(MacAddr, 1),
            offset_of!(MacAddr, 2),
            offset_of!(MacAddr, 3),
            offset_of!(MacAddr, 4),
            offset_of!(MacAddr, 5),
        ],
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        [
            offset_of!(MacAddr8, 0),
            offset_of!(MacAddr8, 1),
            offset_of!(MacAddr8, 2),
            offset_of!(MacAddr8, 3),
            offset_of!(MacAddr8, 4),
            offset_of!(MacAddr8, 5),
            offset_of!(MacAddr8, 6),
            offset_of!(MacAddr8, 7),
        ],
        [0, 1, 2, 3, 4, 5, 6, 7]
    );
    let a = MacAddr(1, 2, 3, 4, 5, 6);
    let b = MacAddr8(1, 2, 3, 4, 5, 6, 7, 8);
    assert_eq!(a.as_ref().as_ptr(), &a.0 as *const u8);
    assert_eq!(b.as_ref().as_ptr(), &b.0 as *const u8);
    assert_eq!(MacAddr::try_from(&b.octets()[..6]), Ok(a));
    assert_eq!(MacAddr8::try_from(&b.octets()[..]), Ok(b));
    for len in [0, 5, 7, 9] {
        assert_eq!(MacAddr::try_from(&[0; 9][..len]), Err(()));
        assert_eq!(MacAddr8::try_from(&[0; 9][..len]), Err(()));
    }
}

#[test]
fn numeric_components_and_error_order() {
    assert_eq!("+1:2:003:04:5:6".parse(), Ok(MacAddr(1, 2, 3, 4, 5, 6)));
    assert_eq!(
        "+1:2:003:04:5:6:7:8".parse(),
        Ok(MacAddr8(1, 2, 3, 4, 5, 6, 7, 8))
    );
    for input in ["", "00:", ":00", "GG", "00::11", "100:11", "é", " 1", "-1"] {
        assert_eq!(input.parse::<MacAddr>(), Err(InvalidComponent));
        assert_eq!(input.parse::<MacAddr8>(), Err(InvalidComponent));
    }
    assert_eq!("00:11".parse::<MacAddr>(), Err(TooFewComponents));
    assert_eq!(
        "00:11:22:33:44:55:".parse::<MacAddr>(),
        Err(TooManyComponents)
    );
    assert_eq!(
        "00:11:22:33:44:55:66:77:GG".parse::<MacAddr8>(),
        Err(TooManyComponents)
    );
}

struct Limited(usize);

impl Write for Limited {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 = self.0.checked_sub(s.len()).ok_or(fmt::Error)?;
        Ok(())
    }
}

fn check_format(value: impl fmt::Display + fmt::LowerHex + fmt::UpperHex, expected: &str) {
    assert_eq!(value.to_string(), expected);
    assert_eq!(format!("{value:x}"), expected);
    assert_eq!(format!("{value:X}"), expected.to_ascii_uppercase());
    for capacity in [0, expected.len() - 1, expected.len()] {
        let result = if capacity == expected.len() {
            Ok(())
        } else {
            Err(fmt::Error)
        };
        assert_eq!(write!(Limited(capacity), "{value}"), result);
        assert_eq!(write!(Limited(capacity), "{value:x}"), result);
        assert_eq!(write!(Limited(capacity), "{value:X}"), result);
    }
}

#[test]
fn format_48() {
    check_format(MacAddr(0, 1, 2, 3, 0xab, 0xff), "00:01:02:03:ab:ff");
}

#[test]
fn format_64() {
    check_format(
        MacAddr8(0, 1, 2, 3, 0xab, 0xff, 4, 5),
        "00:01:02:03:ab:ff:04:05",
    );
}

#[test]
fn strict_components_and_error_order() {
    let short = MacAddr::try_from_hex_format;
    let long = MacAddr8::try_from_hex_format;
    assert_eq!(short("00:00:00:00:00:00"), Ok(MacAddr::zero()));
    assert_eq!(long("00:00:00:00:00:00:00:00"), Ok(MacAddr8::default()));
    for input in [
        "",
        "00:",
        "00::11",
        "00:ZZ",
        "é:11",
        "00-11",
        "00:01:02:03:04:",
    ] {
        assert_eq!(short(input), Err(InvalidComponent));
        assert_eq!(long(input), Err(InvalidComponent));
    }
    for part in ["0", "000", "+1", " 1", "1 ", "1\n", "0g", "ＦＦ", "0x11"] {
        assert_eq!(
            short(&format!("00:11:22:33:44:{part}")),
            Err(InvalidComponent)
        );
        assert_eq!(
            long(&format!("00:11:22:33:44:55:66:{part}")),
            Err(InvalidComponent)
        );
    }
    assert_eq!(short("00:11"), Err(TooFewComponents));
    assert_eq!(long("00:11:22:33:44:55"), Err(TooFewComponents));
    assert_eq!(short("00:11:22:33:44:55:"), Err(TooManyComponents));
    assert_eq!(long("00:11:22:33:44:55:66:77:GG"), Err(TooManyComponents));
    assert_eq!(short("01:02:03:04:5:6:7"), Err(InvalidComponent));
}

#[test]
fn first_octet_bits_and_round_trips() {
    for first in 0..=u8::MAX {
        let a = MacAddr(first, 0xab, 2, 3, 4, 5);
        let b = MacAddr8::from_eui48(a);
        assert_eq!(b.octets(), [first, 0xab, 2, 0xff, 0xfe, 3, 4, 5]);
        assert_eq!(b.to_eui48(), Some(a));
        assert_eq!(a.is_multicast(), first & 1 != 0);
        assert_eq!(b.is_multicast(), a.is_multicast());
        assert_eq!(a.is_unicast(), first & 1 == 0);
        assert_eq!(b.is_unicast(), a.is_unicast());
        assert_eq!(a.is_locally_administered(), first & 2 != 0);
        assert_eq!(b.is_locally_administered(), a.is_locally_administered());
        assert_eq!(a.is_universal(), first & 2 == 0);
        assert_eq!(b.is_universal(), a.is_universal());
        assert_eq!(MacAddr::try_from_hex_format(&a.to_string()), Ok(a));
        assert_eq!(MacAddr8::try_from_hex_format(&format!("{b:X}")), Ok(b));
    }
}

#[test]
fn const_operations_and_special_addresses() {
    const MAC: MacAddr = MacAddr::from_octets([2, 0, 1, 2, 3, 4]);
    const WIDE: MacAddr8 = MacAddr8::from_eui48(MAC);
    const BACK: Option<MacAddr> = WIDE.to_eui48();
    const PREFIX: [u8; 3] = WIDE.oui();
    const FLAGS: [bool; 4] = [
        MAC.is_unicast(),
        WIDE.is_locally_administered(),
        MacAddr::zero().is_zero(),
        MacAddr8::zero().is_zero(),
    ];
    assert_eq!(BACK, Some(MAC));
    assert_eq!(PREFIX, MAC.oui());
    assert_eq!(FLAGS, [true; 4]);
    assert!(MacAddr::zero().is_unicast());
    assert!(MacAddr::broadcast().is_broadcast());
    assert!(MacAddr::broadcast().is_multicast());
    assert!(!MacAddr::broadcast().is_unicast());
    for i in 0..8 {
        let mut bytes = [0; 8];
        bytes[i] = 1;
        assert!(!MacAddr8::from_octets(bytes).is_zero());
        if i < 6 {
            assert!(!MacAddr::try_from(&bytes[..6]).unwrap().is_zero());
        }
    }
}
