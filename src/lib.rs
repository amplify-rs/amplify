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
//! `amplify_io`, and `confined_io`, and provides a small set of shared wrapper
//! traits, macros, and utilities.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

#[cfg(any(feature = "alloc", test))]
pub extern crate alloc;
#[cfg(test)]
extern crate std;
pub extern crate collections;

pub use amplify_num as num;
#[cfg(feature = "hex")]
pub use amplify_num::hex;
pub use confined;
#[cfg(feature = "std")]
pub use confined_io;
pub use confined::array;
#[cfg(feature = "ascii")]
pub use confined::ascii;

#[cfg(feature = "derive")]
pub use amplify_derive::{Display, Error, From, Getters, Wrapper, WrapperMut};

#[cfg(feature = "proc_attr")]
pub use amplify_syn as proc_attr;
#[cfg(feature = "proc_attr")]
pub use proc_attr::ident;

#[cfg(feature = "stringly_conversions")]
pub use stringly_conversions;

#[cfg(feature = "alloc")]
pub use collections::{bmap, bset, deque, heap, list, s};
#[cfg(feature = "std")]
pub use collections::{map, set};
#[cfg(feature = "alloc")]
pub use confined::{
    medium_blob, medium_deque, medium_heap, medium_list, medium_s, medium_vec, small_blob,
    small_deque, small_heap, small_list, small_s, small_vec, tiny_blob, tiny_deque, tiny_heap,
    tiny_list, tiny_s, tiny_vec, medium_bmap, medium_bset, small_bmap, small_bset, tiny_bmap,
    tiny_bset,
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
#[cfg(feature = "alloc")]
pub mod io {
    //! I/O adapters, byte counters, confined streams, stream splitting, and
    //! traits for deque-backed buffers.

    pub use ::amplify_io::*;
    #[cfg(feature = "std")]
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
