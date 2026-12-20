// Serde round-trip tests (only built when the `serde` feature is enabled).

#![cfg(feature = "serde")]

use mac_addr::{MacAddr, MacAddr8};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Wrapper {
    mac: MacAddr,
}

#[test]
fn serde_human_readable_roundtrip() {
    let w = Wrapper {
        mac: MacAddr::new(0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff),
    };
    let s = serde_json::to_string(&w).unwrap();
    assert_eq!(s, r#"{"mac":"aa:bb:cc:dd:ee:ff"}"#);

    let back: Wrapper = serde_json::from_str(&s).unwrap();
    assert_eq!(back, w);
}

#[test]
fn serde_compact_bincode_roundtrip() {
    let w = Wrapper {
        mac: MacAddr(1, 2, 3, 4, 5, 6),
    };
    let fixture = [6, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6];
    assert_eq!(bincode::serialize(&w).unwrap(), fixture);
    assert_eq!(bincode::deserialize::<Wrapper>(&fixture).unwrap(), w);
    assert!(bincode::deserialize::<MacAddr8>(&fixture).is_err());
    assert!(bincode::deserialize::<MacAddr>(&fixture[..13]).is_err());
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Wrap8 {
    mac8: MacAddr8,
    mac6: MacAddr,
}

#[test]
fn serde_human_readable_roundtrip_macaddr8() {
    let w = Wrap8 {
        mac8: MacAddr8::new(0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00, 0x11),
        mac6: MacAddr::new(0x00, 0x25, 0x96, 0x12, 0x34, 0x56),
    };
    let s = serde_json::to_string(&w).unwrap();
    assert_eq!(
        s,
        r#"{"mac8":"aa:bb:cc:dd:ee:ff:00:11","mac6":"00:25:96:12:34:56"}"#
    );
    assert_eq!(serde_json::from_str::<Wrap8>(&s).unwrap(), w);
}

#[test]
fn legacy_numeric_input() {
    let s = r#"{"mac8":"+1:2:003:4:5:6:7:8","mac6":"1:02:3:004:+5:6"}"#;
    let w: Wrap8 = serde_json::from_str(s).unwrap();
    assert_eq!(w.mac8, MacAddr8(1, 2, 3, 4, 5, 6, 7, 8));
    assert_eq!(w.mac6, MacAddr(1, 2, 3, 4, 5, 6));
    assert!(serde_json::from_str::<MacAddr>(r#""00:ZZ:22:33:44:55""#).is_err());
    assert!(serde_json::from_str::<MacAddr8>(r#""00:11:22:33:44:55:66:GG""#).is_err());
}

#[test]
fn serde_compact_bincode_roundtrip_macaddr8() {
    let w = Wrap8 {
        mac8: MacAddr8(1, 2, 3, 4, 5, 6, 7, 8),
        mac6: MacAddr(1, 2, 3, 4, 5, 6),
    };
    // The bincode 1.x convenience functions prefix each byte string with a u64 length.
    let fixture = [
        8, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 6, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6,
    ];
    assert_eq!(bincode::serialize(&w).unwrap(), fixture);
    assert_eq!(bincode::deserialize::<Wrap8>(&fixture).unwrap(), w);
    assert!(bincode::deserialize::<MacAddr>(&fixture).is_err());
    assert!(bincode::deserialize::<MacAddr8>(&fixture[..15]).is_err());
}
