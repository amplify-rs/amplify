#[test]
fn traits_module_exports_shared_traits_and_root_reexports() {
    use core::fmt;
    use amplify::array::{Array, Bytes4, FromSliceError};
    use amplify::error::MultiError;
    use amplify::strategy::Holder;
    use amplify::traits::{ByteArray, IntoMultiError, Wrapper, WrapperMut};

    #[derive(Copy, Clone, PartialEq, Eq)]
    struct Tag(Bytes4);

    impl fmt::Debug for Tag {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_tuple("Tag").field(&self.0.to_byte_array()).finish()
        }
    }

    impl Wrapper for Tag {
        type Inner = Bytes4;

        fn from_inner(inner: Self::Inner) -> Self {
            Self(inner)
        }

        fn as_inner(&self) -> &Self::Inner {
            &self.0
        }

        fn into_inner(self) -> Self::Inner {
            self.0
        }
    }

    impl WrapperMut for Tag {
        fn as_inner_mut(&mut self) -> &mut Self::Inner {
            &mut self.0
        }
    }

    let mut raw = <[u8; 4] as ByteArray<4>>::from_byte_array([1, 2, 3, 4]);
    raw[0] = 9;
    assert_eq!(raw.to_byte_array(), [9, 2, 3, 4]);
    assert_eq!(
        <[u8; 4] as ByteArray<4>>::from_slice([1, 2]),
        Err(FromSliceError {
            expected: 4,
            actual: 2,
        })
    );

    let mut bytes = <Bytes4 as ByteArray<4>>::from_byte_array([1, 2, 3, 4]);
    bytes.as_inner_mut()[0] = 9;
    assert_eq!(
        <Bytes4 as ByteArray<4>>::to_byte_array(&bytes),
        [9, 2, 3, 4]
    );
    assert_eq!(
        <Bytes4 as ByteArray<4>>::from_slice([1, 2]).err(),
        Some(FromSliceError {
            expected: 4,
            actual: 2,
        })
    );

    let mut tag = Tag::from_inner(bytes);
    tag.as_inner_mut()[1] = 8;
    assert_eq!(tag.as_inner().to_byte_array(), [9, 8, 3, 4]);

    let arr: Array<u8, 4> = tag.into_inner();
    let held: Holder<_, ()> = Holder::new(arr);
    assert_eq!(held.as_type().to_byte_array(), [9, 8, 3, 4]);

    let err = FromSliceError {
        expected: 4,
        actual: 2,
    };
    let multi = err.into_multi_error();
    assert_eq!(multi, MultiError::A(err));
}

#[test]
fn multi_error_constructors_conversions_display_and_source() {
    use core::convert::Infallible;
    use core::error::Error;
    use core::fmt;
    use amplify::array::FromSliceError;
    use amplify::error::MultiError;

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    struct LeafError(&'static str);

    impl fmt::Display for LeafError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }

    impl Error for LeafError {}

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    struct WrappedError(LeafError);

    impl fmt::Display for WrappedError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "wrapped: {}", self.0)
        }
    }

    impl Error for WrappedError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }

    impl From<LeafError> for WrappedError {
        fn from(err: LeafError) -> Self {
            Self(err)
        }
    }

    let slice_err = FromSliceError {
        expected: 4,
        actual: 1,
    };
    let leaf = LeafError("leaf");

    let single = MultiError::from_error(leaf);
    assert_eq!(single, MultiError::A(leaf));
    let two: MultiError<LeafError, FromSliceError, Infallible> = MultiError::with_second(single);
    assert_eq!(two, MultiError::A(leaf));
    let three: MultiError<LeafError, FromSliceError, WrappedError> = MultiError::with_third(two);
    assert_eq!(three, MultiError::A(leaf));

    let b_two: MultiError<LeafError, FromSliceError, Infallible> = MultiError::from_b(slice_err);
    let b_three: MultiError<LeafError, FromSliceError, WrappedError> =
        MultiError::with_third(b_two);
    assert_eq!(b_three, MultiError::B(slice_err));

    let a_val: MultiError<LeafError, LeafError, LeafError> = MultiError::from_a(leaf);
    let b_val: MultiError<LeafError, LeafError, LeafError> = MultiError::from_b(leaf);
    let c_val: MultiError<LeafError, LeafError, LeafError> = MultiError::from_c(leaf);

    let conv_a: MultiError<WrappedError, LeafError, LeafError> = MultiError::from_other_a(a_val);
    assert_eq!(conv_a, MultiError::A(WrappedError(leaf)));
    assert_eq!(
        MultiError::<WrappedError, LeafError, LeafError>::from_other_a(b_val),
        MultiError::B(leaf)
    );
    assert_eq!(
        MultiError::<WrappedError, LeafError, LeafError>::from_other_a(c_val),
        MultiError::C(leaf)
    );

    let conv_b: MultiError<LeafError, WrappedError, LeafError> = MultiError::from_other_b(b_val);
    assert_eq!(conv_b, MultiError::B(WrappedError(leaf)));
    assert_eq!(
        MultiError::<LeafError, WrappedError, LeafError>::from_other_b(a_val),
        MultiError::A(leaf)
    );
    assert_eq!(
        MultiError::<LeafError, WrappedError, LeafError>::from_other_b(c_val),
        MultiError::C(leaf)
    );

    let conv_c: MultiError<LeafError, LeafError, WrappedError> = MultiError::from_other_c(c_val);
    assert_eq!(conv_c, MultiError::C(WrappedError(leaf)));
    assert_eq!(
        MultiError::<LeafError, LeafError, WrappedError>::from_other_c(a_val),
        MultiError::A(leaf)
    );
    assert_eq!(
        MultiError::<LeafError, LeafError, WrappedError>::from_other_c(b_val),
        MultiError::B(leaf)
    );

    assert!(conv_a.source().is_some());
    assert!(conv_b.source().is_some());
    assert!(conv_c.source().is_some());
    assert!(a_val.source().is_none());

    #[cfg(feature = "alloc")]
    {
        use amplify::alloc::format;
        assert_eq!(format!("{conv_a}"), "wrapped: leaf");
        assert_eq!(format!("{conv_b}"), "wrapped: leaf");
        assert_eq!(format!("{conv_c}"), "wrapped: leaf");
    }
}

#[cfg(feature = "alloc")]
#[test]
fn io_module_retains_deque_traits_and_std_io_types() {
    use amplify::alloc::collections::VecDeque;
    use amplify::io::{AsDequeMut, AsDequeRef};

    let mut deque = VecDeque::from([1u8, 2, 3]);
    assert_eq!(deque.as_deque_ref().len(), 3);
    deque.as_deque_mut().push_back(4);
    assert_eq!(deque.as_deque_ref().len(), 4);

    #[cfg(feature = "std")]
    {
        use std::io::{Read, Write};
        use amplify::io::{
            ConfinedIo, ConfinedIoError, ConfinedReader, ConfinedWriter, CursorDeque, IoCounter,
            IoError, IoPair, JoinIoError, NullIo, ReadCounter, SmallReader, SplitIo, SplitIoError,
            StreamReader, StreamWriter, TinyIo, TinyWriter, UnfinishedIoError, WriteCounter,
        };

        let mut counter = WriteCounter::default();
        counter.write_all(b"abc").unwrap();
        assert_eq!(counter.count(), 3);

        let mut read_counter = ReadCounter::with(std::io::Cursor::new(b"abcd"));
        let mut rbuf = [0u8; 2];
        read_counter.read_exact(&mut rbuf).unwrap();
        assert_eq!(&rbuf, b"ab");
        assert_eq!(read_counter.count(), 2);

        let cursor = CursorDeque::new(deque);
        let mut confined = ConfinedIo::<_, 0, 8>::from(cursor);
        assert_eq!(confined.read_count(), 0);
        assert_eq!(confined.write_count(), 0);
        let mut four = [0u8; 4];
        confined.read_exact(&mut four).unwrap();
        assert_eq!(four, [1, 2, 3, 4]);
        assert_eq!(confined.read_count_u8(), 4);
        let _cursor = confined.release();

        let io_err = IoError::from(std::io::ErrorKind::UnexpectedEof);
        assert_eq!(io_err.kind(), std::io::ErrorKind::UnexpectedEof);

        let (pipe_r, pipe_w) = std::io::pipe().unwrap();
        let counted_pair = IoCounter::from_pair(pipe_r, pipe_w);
        let confined_pair: TinyIo<_> = ConfinedIo::from(counted_pair);
        let (mut r, mut w): (ConfinedReader<_, 0, 255>, ConfinedWriter<_, 0, 255>) =
            confined_pair.split().unwrap();
        w.write_all(b"io").unwrap();
        let mut out = [0u8; 2];
        r.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"io");
        let rejoined: TinyIo<IoCounter<IoPair<_, _>>> = SplitIo::join(r, w);
        assert_eq!(rejoined.counts(), (2, 2));
        let inner_counted = rejoined.release();
        assert_eq!(inner_counted.counts(), (2, 2));

        let mut tiny_buf = TinyWriter::vec();
        tiny_buf.write_all(b"ok").unwrap();
        assert_eq!(tiny_buf.into_confined().unwrap().as_slice(), b"ok");

        let mut small_r = SmallReader::new(NullIo);
        assert_eq!(small_r.read(&mut [0u8; 1]).unwrap(), 0);
        let under: UnfinishedIoError<_> = ConfinedReader::<_, 1, 4>::new(NullIo)
            .try_release()
            .unwrap_err();
        let conf_err: ConfinedIoError = under.into();
        assert_eq!(conf_err, ConfinedIoError::Undersize { count: 0, min: 1 });

        let (u_a, u_b) = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| {
                let c = std::net::TcpStream::connect(l.local_addr()?)?;
                let (s, _) = l.accept()?;
                Ok((c, s))
            })
            .unwrap();
        let (r1, w1): (StreamReader<_>, StreamWriter<_>) = u_a.split().unwrap();
        let (r2, w2) = u_b.split().unwrap();
        let join_err: JoinIoError<_, _> = std::net::TcpStream::try_join(r1, w2).unwrap_err();
        let _ = std::net::TcpStream::join(join_err.reader, w1);
        let _ = std::net::TcpStream::join(r2, join_err.writer);
        let split_err = SplitIoError {
            original: NullIo,
            error: std::io::Error::from(std::io::ErrorKind::Other),
        };
        assert_eq!(split_err.original, NullIo);
    }
}
