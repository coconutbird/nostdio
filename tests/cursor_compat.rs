//! Differential tests against `std::io::Cursor`.

#[cfg(feature = "std")]
mod tests {
    use nostdio::Cursor;
    use std::{
        io::{
            BufRead, Cursor as StdCursor, ErrorKind, IoSlice, IoSliceMut, Read, Seek, SeekFrom,
            Write,
        },
        panic::{AssertUnwindSafe, catch_unwind},
    };

    const EMPTY: Cursor<[u8; 0]> = Cursor::new([]);
    const STD_EMPTY: StdCursor<[u8; 0]> = StdCursor::new([]);

    fn kind<T>(result: std::io::Result<T>) -> Result<T, ErrorKind> {
        result.map_err(|error| error.kind())
    }

    #[test]
    fn construction_accessors_and_debug_match_std() {
        assert_eq!(EMPTY.position(), STD_EMPTY.position());

        let mut ours = Cursor::new(vec![1, 2]);
        let mut std = StdCursor::new(vec![1, 2]);
        ours.get_mut().push(3);
        std.get_mut().push(3);
        ours.set_position(2);
        std.set_position(2);

        assert_eq!(ours.get_ref(), std.get_ref());
        assert_eq!(ours.position(), std.position());
        assert_eq!(format!("{ours:?}"), format!("{std:?}"));
        assert_eq!(ours.into_inner(), std.into_inner());
    }

    #[test]
    fn scalar_reads_match_std() {
        for position in [0, 2, 4, 10, u64::MAX] {
            let data = [1, 2, 3, 4];
            let mut ours = Cursor::new(&data);
            let mut std = StdCursor::new(&data);
            ours.set_position(position);
            std.set_position(position);
            let mut ours_buf = [0xAA; 3];
            let mut std_buf = [0xAA; 3];

            assert_eq!(kind(ours.read(&mut ours_buf)), kind(std.read(&mut std_buf)));
            assert_eq!(ours_buf, std_buf);
            assert_eq!(ours.position(), std.position());
        }
    }

    #[test]
    fn exact_reads_and_eof_positions_match_std() {
        for position in [0, 2, 4, 10] {
            let data = [1, 2, 3, 4];
            let mut ours = Cursor::new(&data);
            let mut std = StdCursor::new(&data);
            ours.set_position(position);
            std.set_position(position);
            let mut ours_buf = [0xAA; 3];
            let mut std_buf = [0xAA; 3];

            assert_eq!(
                kind(ours.read_exact(&mut ours_buf)),
                kind(std.read_exact(&mut std_buf))
            );
            assert_eq!(ours_buf, std_buf);
            assert_eq!(ours.position(), std.position());
        }
    }

    #[test]
    fn bulk_reads_match_std() {
        let data = b"hello";
        let mut ours = Cursor::new(data);
        let mut std = StdCursor::new(data);
        ours.set_position(2);
        std.set_position(2);
        let mut ours_bytes = vec![0];
        let mut std_bytes = vec![0];

        assert_eq!(
            kind(ours.read_to_end(&mut ours_bytes)),
            kind(std.read_to_end(&mut std_bytes))
        );
        assert_eq!(ours_bytes, std_bytes);
        assert_eq!(ours.position(), std.position());

        let mut ours = Cursor::new("héllo".as_bytes());
        let mut std = StdCursor::new("héllo".as_bytes());
        let mut ours_string = String::from(">");
        let mut std_string = String::from(">");
        assert_eq!(
            kind(ours.read_to_string(&mut ours_string)),
            kind(std.read_to_string(&mut std_string))
        );
        assert_eq!(ours_string, std_string);
        assert_eq!(ours.position(), std.position());

        let invalid = [0xFF];
        let mut ours = Cursor::new(&invalid);
        let mut std = StdCursor::new(&invalid);
        let mut ours_string = String::new();
        let mut std_string = String::new();
        assert_eq!(
            kind(ours.read_to_string(&mut ours_string)),
            kind(std.read_to_string(&mut std_string))
        );
        assert_eq!(ours_string, std_string);
        assert_eq!(ours.position(), std.position());
    }

    #[test]
    fn vectored_reads_match_std() {
        let data = [1, 2, 3, 4];
        let mut ours = Cursor::new(&data);
        let mut std = StdCursor::new(&data);
        let mut ours_a = [0; 2];
        let mut ours_b = [0; 3];
        let mut std_a = [0; 2];
        let mut std_b = [0; 3];

        let ours_result = {
            let mut bufs = [IoSliceMut::new(&mut ours_a), IoSliceMut::new(&mut ours_b)];
            ours.read_vectored(&mut bufs)
        };
        let std_result = {
            let mut bufs = [IoSliceMut::new(&mut std_a), IoSliceMut::new(&mut std_b)];
            std.read_vectored(&mut bufs)
        };

        assert_eq!(kind(ours_result), kind(std_result));
        assert_eq!(ours_a, std_a);
        assert_eq!(ours_b, std_b);
        assert_eq!(ours.position(), std.position());
    }

    #[test]
    fn buffered_reads_match_std() {
        let data = [1, 2, 3, 4];
        let mut ours = Cursor::new(&data);
        let mut std = StdCursor::new(&data);
        ours.set_position(2);
        std.set_position(2);

        assert_eq!(ours.fill_buf().unwrap(), std.fill_buf().unwrap());
        ours.consume(1);
        std.consume(1);
        assert_eq!(ours.fill_buf().unwrap(), std.fill_buf().unwrap());
        assert_eq!(ours.position(), std.position());
    }

    #[test]
    fn seeks_match_std() {
        for position in [
            SeekFrom::Start(10),
            SeekFrom::Current(-3),
            SeekFrom::Current(3),
            SeekFrom::End(-2),
            SeekFrom::End(3),
            SeekFrom::Current(i64::MIN),
        ] {
            let data = [0; 4];
            let mut ours = Cursor::new(&data);
            let mut std = StdCursor::new(&data);
            ours.set_position(2);
            std.set_position(2);

            assert_eq!(kind(ours.seek(position)), kind(std.seek(position)));
            assert_eq!(ours.position(), std.position());
        }

        let data = [0; 4];
        let mut ours = Cursor::new(&data);
        let mut std = StdCursor::new(&data);
        ours.seek(SeekFrom::Start(2)).unwrap();
        std.seek(SeekFrom::Start(2)).unwrap();
        assert_eq!(kind(ours.seek_relative(1)), kind(std.seek_relative(1)));
        assert_eq!(kind(ours.rewind()), kind(std.rewind()));
        assert_eq!(ours.position(), std.position());
    }

    #[test]
    fn vec_writes_match_std() {
        for position in [0, 2, 6] {
            for input in [&b"abc"[..], &b""[..]] {
                let mut ours = Cursor::new(vec![1, 2, 3, 4]);
                let mut std = StdCursor::new(vec![1, 2, 3, 4]);
                ours.set_position(position);
                std.set_position(position);

                assert_eq!(kind(ours.write(input)), kind(std.write(input)));
                assert_eq!(ours.position(), std.position());
                assert_eq!(ours.into_inner(), std.into_inner());
            }
        }
    }

    #[test]
    fn fixed_writes_and_write_zero_match_std() {
        for position in [0, 3, 4, 8] {
            let mut ours = Cursor::new([0; 4]);
            let mut std = StdCursor::new([0; 4]);
            ours.set_position(position);
            std.set_position(position);

            assert_eq!(kind(ours.write(b"abc")), kind(std.write(b"abc")));
            assert_eq!(ours.position(), std.position());
            assert_eq!(ours.into_inner(), std.into_inner());
        }

        let mut ours = Cursor::new([0; 4]);
        let mut std = StdCursor::new([0; 4]);
        ours.set_position(3);
        std.set_position(3);
        assert_eq!(kind(ours.write_all(b"abc")), kind(std.write_all(b"abc")));
        assert_eq!(ours.position(), std.position());
        assert_eq!(ours.into_inner(), std.into_inner());
    }

    #[test]
    fn vectored_writes_match_std() {
        let parts = [IoSlice::new(b"ab"), IoSlice::new(b""), IoSlice::new(b"cd")];
        let mut ours = Cursor::new(Vec::new());
        let mut std = StdCursor::new(Vec::new());

        assert_eq!(
            kind(ours.write_vectored(&parts)),
            kind(std.write_vectored(&parts))
        );
        assert_eq!(ours.position(), std.position());
        assert_eq!(ours.into_inner(), std.into_inner());

        let parts = [IoSlice::new(b"abc"), IoSlice::new(b"de")];
        let mut ours = Cursor::new([0; 4]);
        let mut std = StdCursor::new([0; 4]);
        assert_eq!(
            kind(ours.write_vectored(&parts)),
            kind(std.write_vectored(&parts))
        );
        assert_eq!(ours.position(), std.position());
        assert_eq!(ours.into_inner(), std.into_inner());
    }

    #[test]
    fn borrowed_and_boxed_write_targets_match_std() {
        let mut ours_vec = Vec::new();
        let mut std_vec = Vec::new();
        {
            let mut ours = Cursor::new(&mut ours_vec);
            let mut std = StdCursor::new(&mut std_vec);
            assert_eq!(kind(ours.write_all(b"vec")), kind(std.write_all(b"vec")));
            assert_eq!(kind(ours.flush()), kind(std.flush()));
            assert_eq!(ours.position(), std.position());
        }
        assert_eq!(ours_vec, std_vec);

        let mut ours_slice = [0; 4];
        let mut std_slice = [0; 4];
        {
            let mut ours = Cursor::new(&mut ours_slice[..]);
            let mut std = StdCursor::new(&mut std_slice[..]);
            assert_eq!(
                kind(ours.write_all(b"slice")),
                kind(std.write_all(b"slice"))
            );
            assert_eq!(ours.position(), std.position());
        }
        assert_eq!(ours_slice, std_slice);

        let mut ours = Cursor::new(Box::<[u8]>::from([0; 4]));
        let mut std = StdCursor::new(Box::<[u8]>::from([0; 4]));
        assert_eq!(kind(ours.write_all(b"box")), kind(std.write_all(b"box")));
        assert_eq!(ours.position(), std.position());
        assert_eq!(ours.into_inner(), std.into_inner());
    }

    #[test]
    fn overflowing_vec_writes_panic_like_std() {
        let mut ours = Cursor::new(Vec::new());
        let mut std = StdCursor::new(Vec::new());
        ours.set_position(u64::MAX);
        std.set_position(u64::MAX);

        let ours_panicked = catch_unwind(AssertUnwindSafe(|| ours.write(b"x"))).is_err();
        let std_panicked = catch_unwind(AssertUnwindSafe(|| std.write(b"x"))).is_err();

        assert_eq!(ours_panicked, std_panicked);
    }
}
