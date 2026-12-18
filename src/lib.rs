// Rust language amplification library providing multiple generic trait
// implementations, type wrappers, derive macros and other language enhancements
//
// Written in 2019-2022 by
//     Dr. Maxim Orlovsky <orlovsky@ubideco.org>
//     Martin Habovstiak <martin.habovstiak@gmail.com>
//
// To the extent possible under law, the author(s) have dedicated all
// copyright and related and neighboring rights to this software to
// the public domain worldwide. This software is distributed without
// any warranty.
//
// You should have received a copy of the MIT License
// along with this software.
// If not, see <https://opensource.org/licenses/MIT>.

//! The umbrella crate for the Rust Amplify family.
//!
//! This crate re-exports [`collections`], [`confined`], [`amplify_num`],
//! [`str`](mod@str) (`amplify_str`), `amplify_io`, and `confined_io`, and
//! provides a small set of shared wrapper traits, macros, and utilities.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

#[cfg(any(feature = "alloc", test))]
pub extern crate alloc;
#[cfg(test)]
extern crate std;
pub extern crate amplify_str as str;
pub extern crate collections;

pub use amplify_num as num;
#[cfg(feature = "hex")]
pub use amplify_num::hex;
pub use amplify_str::{ascii, astr, stringly};
#[cfg(feature = "serde")]
pub use amplify_str::serde;
pub use confined;
pub use confined_io;
pub use confined::array;

#[cfg(feature = "derive")]
pub use amplify_derive::{Display, Error, From, Getters, Wrapper, WrapperMut};

#[cfg(feature = "proc_attr")]
pub use amplify_syn as proc_attr;

#[cfg(feature = "alloc")]
pub use amplify_str::s;
#[cfg(feature = "alloc")]
pub use collections::{bmap, bset, deque, heap, list};
#[cfg(feature = "std")]
pub use collections::{map, set};
#[cfg(feature = "alloc")]
pub use confined::{
    confined_ascii, medium_ascii, medium_blob, medium_bmap, medium_bset, medium_deque, medium_heap,
    medium_list, medium_s, medium_vec, small_ascii, small_blob, small_bmap, small_bset,
    small_deque, small_heap, small_list, small_s, small_vec, tiny_ascii, tiny_blob, tiny_bmap,
    tiny_bset, tiny_deque, tiny_heap, tiny_list, tiny_s, tiny_vec,
};
#[cfg(feature = "std")]
pub use confined::{medium_map, medium_set, small_map, small_set, tiny_map, tiny_set};
#[cfg(all(feature = "indexmap", feature = "std"))]
pub use confined::{medium_imap, medium_iset, small_imap, small_iset, tiny_imap, tiny_iset};

mod macros;
#[doc(hidden)]
pub mod __private {
    pub use crate::macros::{Empty, Zero, Zeros};
}

pub mod error;
pub mod io {
    //! I/O adapters, byte counters, cursors, confined streams, stream
    //! splitting, and `no_std` byte-stream traits.

    pub use ::amplify_io::*;
    pub use ::confined_io::{
        self as confined, ConfinedIo, ConfinedIoError, ConfinedReader, ConfinedWriter, LargeIo,
        LargeReader, LargeWriter, MediumIo, MediumReader, MediumWriter, NonEmptyIo, NonEmptyReader,
        NonEmptyWriter, SmallIo, SmallReader, SmallWriter, TinyIo, TinyReader, TinyWriter,
        UnfinishedIoError,
    };
}
pub mod strategy;
pub mod traits;

pub use traits::wrapper;

pub use confined::array::*;
pub use strategy::Holder;
pub use traits::{ByteArray, Wrapper, WrapperMut};
