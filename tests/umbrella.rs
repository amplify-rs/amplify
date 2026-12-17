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

#[cfg(all(feature = "alloc", feature = "ascii"))]
#[test]
fn ascii_is_forwarded_to_confined() {
    let _: Option<amplify::confined::TinyAscii> = None;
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
