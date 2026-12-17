#![cfg(feature = "derive")]
#![no_std]

extern crate alloc;

use alloc::string::String;
use core::error::Error as CoreError;

use amplify::error::MultiError;
use amplify::traits::IntoMultiError;

#[derive(amplify::Wrapper, amplify::WrapperMut, amplify::From)]
struct Wrapped(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, amplify::Display, amplify::Error)]
#[display("derived failure: {0}")]
struct DerivedError<T>(T);

#[derive(amplify::Getters)]
struct Record {
    #[getter(as_copy)]
    code: u16,
}

#[test]
fn derives_resolve_the_amplify_trait_paths() {
    use amplify::{Wrapper as _, WrapperMut as _};

    let mut wrapped = Wrapped::from_inner(7);
    assert_eq!(*wrapped.as_inner(), 7);
    *wrapped.as_inner_mut() = 8;
    assert_eq!(*wrapped.as_inner(), 8);
    assert_eq!(Record { code: 9 }.code(), 9);
}

#[test]
fn error_derive_implements_core_error_in_no_std() {
    let err = DerivedError(42u8);
    let dyn_err: &dyn CoreError = &err;
    assert!(dyn_err.source().is_none());
    assert_eq!(String::from(err), "derived failure: 42");
    assert_eq!(err.into_multi_error(), MultiError::A(err));
}
