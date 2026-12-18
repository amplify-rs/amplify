#[cfg(all(feature = "alloc", feature = "hex"))]
#[test]
fn confined_blob_uses_the_reexported_hex_trait() {
    use amplify::hex::FromHex;

    let blob: amplify::confined::TinyBlob = amplify::confined::TinyBlob::from_hex("0102").unwrap();
    assert_eq!(blob.as_slice(), &[1, 2]);
}

#[cfg(feature = "alloc")]
#[test]
fn confined_lengths_use_the_reexported_numeric_types() {
    let values = amplify::tiny_vec![1u8, 2, 3];
    let len: amplify::num::u24 = values.len_u24();
    assert_eq!(len, 3u16.into());
}

#[cfg(all(feature = "alloc", feature = "serde"))]
#[test]
fn serde_is_forwarded_to_confined() {
    fn assert_serialize<T: serde::Serialize>() {}

    assert_serialize::<amplify::confined::TinyVec<u8>>();
}

#[test]
fn str_and_ascii_no_std_primitives_are_reexported_unconditionally() {
    use core::fmt;
    use core::str::FromStr;
    use amplify::ascii::{AlphaNumUnderscore, AlphaUnderscore, AsciiStr, HexLower};
    use amplify::stringly::{impl_into_stringly_standard, impl_try_from_stringly_standard};

    const HOST: AsciiStr<'static> = amplify::astr!("localhost");
    const HEX: AsciiStr<'static, HexLower> = amplify::astr!("deadbeef", HexLower);
    const IDENT: AsciiStr<'static, AlphaUnderscore, AlphaNumUnderscore> =
        amplify::str::astr!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);

    assert_eq!(HOST, "localhost");
    assert_eq!(HEX, "deadbeef");
    assert_eq!(IDENT, "my_field_1");

    #[derive(Debug, PartialEq, Eq)]
    struct Port(u16);

    impl FromStr for Port {
        type Err = core::num::ParseIntError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            s.parse().map(Self)
        }
    }

    impl fmt::Display for Port {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl_try_from_stringly_standard!(Port);
    impl_into_stringly_standard!(Port);

    assert_eq!(Port::try_from("8080").unwrap(), Port(8080));

    #[cfg(any(feature = "alloc", feature = "stringly_conversions"))]
    {
        extern crate alloc;
        use alloc::string::String;

        assert_eq!(Port::try_from(String::from("8080")).unwrap(), Port(8080));
        assert_eq!(String::from(Port(8080)), "8080");
    }
}

#[cfg(feature = "alloc")]
#[test]
fn ascii_and_confined_ascii_work_via_amplify_facade() {
    use amplify::ascii::{AlphaNumUnderscore, AlphaUnderscore, AsciiString, HexLower};
    use amplify::confined::{NonEmptyAscii, TinyAscii};

    let owned: AsciiString<HexLower> = amplify::ascii!("deadbeef", HexLower);
    assert_eq!(owned, "deadbeef");

    let bounded: TinyAscii<AlphaUnderscore, AlphaNumUnderscore> =
        amplify::tiny_ascii!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);
    let non_empty: NonEmptyAscii<32, HexLower> = amplify::confined_ascii!("cafe", HexLower);
    assert_eq!(bounded, "my_field_1");
    assert_eq!(non_empty, "cafe");

    let empty_owned: AsciiString<HexLower> = amplify::empty!();
    let empty_bounded: TinyAscii<AlphaUnderscore, AlphaNumUnderscore> = amplify::empty!();
    assert!(empty_owned.is_empty());
    assert!(empty_bounded.is_empty());
}

#[cfg(feature = "serde")]
#[test]
fn amplify_serde_and_stringly_work_without_requiring_alloc() {
    use core::fmt;
    use core::str::FromStr;
    use amplify::serde::DeserBorrowStr;
    use amplify::stringly::impl_try_from_stringly_standard;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Eq, Deserialize)]
    #[serde(try_from = "DeserBorrowStr")]
    struct Port(u16);

    impl FromStr for Port {
        type Err = core::num::ParseIntError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            s.parse().map(Self)
        }
    }

    impl_try_from_stringly_standard!(Port);

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Endpoint {
        #[serde(with = "amplify::serde")]
        port: u16,
    }

    impl fmt::Display for Port {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    let helper = DeserBorrowStr::from("deadbeef");
    assert_eq!(&*helper, "deadbeef");

    let parsed: Port = serde_json::from_str("\"8080\"").unwrap();
    assert_eq!(parsed, Port(8080));

    let endpoint: Endpoint = serde_json::from_str(r#"{"port":"443"}"#).unwrap();
    assert_eq!(endpoint, Endpoint { port: 443 });
    assert_eq!(
        serde_json::to_string(&endpoint).unwrap(),
        r#"{"port":"443"}"#
    );
}

#[cfg(all(feature = "alloc", feature = "serde"))]
#[test]
fn amplify_serde_and_confined_ascii_serde_roundtrip() {
    use amplify::ascii::HexLower;
    use amplify::confined::TinyAscii;
    use amplify::serde::DeserBorrowStr;

    let helper = DeserBorrowStr::from("deadbeef");
    assert_eq!(&*helper, "deadbeef");

    let value: TinyAscii<HexLower> = amplify::tiny_ascii!("deadbeef", HexLower);
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, "\"deadbeef\"");
    let decoded: TinyAscii<HexLower> = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, value);
}

#[cfg(all(feature = "alloc", feature = "std", feature = "indexmap"))]
#[test]
fn indexmap_is_forwarded_to_confined() {
    let values: amplify::confined::TinyIndexMap<u8, u8> = amplify::tiny_imap! { 1 => 2 };
    assert_eq!(values.len(), 1);
}

#[test]
fn array_and_byte_array_share_types_across_family_crates() {
    use amplify::collections::ByteArray;

    let bytes: amplify::Bytes4 = amplify::confined::Bytes4::from_byte_array([1, 2, 3, 4]);
    assert_eq!(
        <amplify::Bytes4 as ByteArray<4>>::to_byte_array(&bytes),
        [1, 2, 3, 4]
    );
}

#[cfg(feature = "alloc")]
#[test]
fn io_module_unifies_amplify_io_and_confined_io_in_no_std() {
    use amplify::io::traits::{Read, Write};

    let deque: amplify::confined::TinyDeque<u8> = amplify::tiny_deque![b'o', b'k'];
    let mut cursor = amplify::io::CursorDeque::new(deque.as_unconfined());
    let mut buf = [0u8; 2];
    cursor.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"ok");

    let mut writer: amplify::confined_io::TinyWriter<_> =
        amplify::io::ConfinedWriter::cursor_deque();
    writer.write_all(b"io").unwrap();
    let written = writer.into_confined().unwrap();
    assert_eq!(written.as_slices(), (b"io".as_slice(), b"".as_slice()));
}

#[cfg(feature = "std")]
#[test]
fn io_module_unifies_amplify_io_and_confined_io() {
    use std::io::{Read, Write};

    let deque: amplify::confined::TinyDeque<u8> = amplify::tiny_deque![b'o', b'k'];
    let mut cursor = amplify::io::CursorDeque::new(deque.as_unconfined());
    let mut buf = [0u8; 2];
    cursor.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"ok");

    let mut writer: amplify::confined_io::TinyWriter<_> =
        amplify::io::ConfinedWriter::cursor_deque();
    writer.write_all(b"io").unwrap();
    let written = writer.into_confined().unwrap();
    assert_eq!(written.as_slices(), (b"io".as_slice(), b"".as_slice()));
}

#[cfg(feature = "proc_attr")]
#[test]
fn proc_attr_reexports_amplify_syn() {
    let rules = amplify::proc_attr::AttrReq::new("example");
    assert!(rules.single(&[]).unwrap().is_none());
}
