//! Integration tests for fixed and runtime-selectable byte order.

use nostdio::*;

fn assert_f32_bits_eq(actual: f32, expected: f32) {
    assert_eq!(actual.to_bits(), expected.to_bits());
}

fn assert_f64_bits_eq(actual: f64, expected: f64) {
    assert_eq!(actual.to_bits(), expected.to_bits());
}

fn all_type_bytes(endian: Endian) -> Vec<u8> {
    let mut bytes = vec![0xAB, (-1i8).to_ne_bytes()[0]];
    match endian {
        Endian::Little => {
            bytes.extend_from_slice(&1000u16.to_le_bytes());
            bytes.extend_from_slice(&(-1000i16).to_le_bytes());
            bytes.extend_from_slice(&100_000u32.to_le_bytes());
            bytes.extend_from_slice(&(-100_000i32).to_le_bytes());
            bytes.extend_from_slice(&u64::MAX.to_le_bytes());
            bytes.extend_from_slice(&i64::MIN.to_le_bytes());
            bytes.extend_from_slice(&u128::MAX.to_le_bytes());
            bytes.extend_from_slice(&i128::MIN.to_le_bytes());
            bytes.extend_from_slice(&1.5f32.to_le_bytes());
            bytes.extend_from_slice(&2.5f64.to_le_bytes());
        }
        Endian::Big => {
            bytes.extend_from_slice(&1000u16.to_be_bytes());
            bytes.extend_from_slice(&(-1000i16).to_be_bytes());
            bytes.extend_from_slice(&100_000u32.to_be_bytes());
            bytes.extend_from_slice(&(-100_000i32).to_be_bytes());
            bytes.extend_from_slice(&u64::MAX.to_be_bytes());
            bytes.extend_from_slice(&i64::MIN.to_be_bytes());
            bytes.extend_from_slice(&u128::MAX.to_be_bytes());
            bytes.extend_from_slice(&i128::MIN.to_be_bytes());
            bytes.extend_from_slice(&1.5f32.to_be_bytes());
            bytes.extend_from_slice(&2.5f64.to_be_bytes());
        }
    }
    bytes
}

struct FailingIo;

impl Read for FailingIo {
    fn read(&mut self, _: &mut [u8]) -> Result<usize, IoError> {
        Err(invalid_seek())
    }
}

impl Write for FailingIo {
    fn write(&mut self, _: &[u8]) -> Result<usize, IoError> {
        Err(invalid_seek())
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

#[test]
fn read_le_primitives() {
    let mut data = Vec::new();
    data.extend_from_slice(&42u16.to_le_bytes());
    data.extend_from_slice(&(-1i32).to_le_bytes());
    data.extend_from_slice(&u64::MAX.to_le_bytes());
    data.extend_from_slice(&u128::MAX.to_le_bytes());
    data.extend_from_slice(&i128::MIN.to_le_bytes());
    data.extend_from_slice(&1.5f32.to_le_bytes());
    data.extend_from_slice(&99.99f64.to_le_bytes());

    let mut cur = Cursor::new(&data);
    assert_eq!(cur.read_u16_le().unwrap(), 42);
    assert_eq!(cur.read_i32_le().unwrap(), -1);
    assert_eq!(cur.read_u64_le().unwrap(), u64::MAX);
    assert_eq!(cur.read_u128_le().unwrap(), u128::MAX);
    assert_eq!(cur.read_i128_le().unwrap(), i128::MIN);
    assert_f32_bits_eq(cur.read_f32_le().unwrap(), 1.5);
    assert_f64_bits_eq(cur.read_f64_le().unwrap(), 99.99);
}

#[test]
fn read_be_primitives() {
    let mut data = Vec::new();
    data.extend_from_slice(&(-5i8).to_be_bytes());
    data.extend_from_slice(&42u16.to_be_bytes());
    data.extend_from_slice(&(-1i32).to_be_bytes());
    data.extend_from_slice(&u64::MAX.to_be_bytes());
    data.extend_from_slice(&u128::MAX.to_be_bytes());
    data.extend_from_slice(&i128::MIN.to_be_bytes());
    data.extend_from_slice(&1.5f32.to_be_bytes());
    data.extend_from_slice(&99.99f64.to_be_bytes());

    let mut cur = Cursor::new(&data);
    assert_eq!(cur.read_i8_be().unwrap(), -5);
    assert_eq!(cur.read_u16_be().unwrap(), 42);
    assert_eq!(cur.read_i32_be().unwrap(), -1);
    assert_eq!(cur.read_u64_be().unwrap(), u64::MAX);
    assert_eq!(cur.read_u128_be().unwrap(), u128::MAX);
    assert_eq!(cur.read_i128_be().unwrap(), i128::MIN);
    assert_f32_bits_eq(cur.read_f32_be().unwrap(), 1.5);
    assert_f64_bits_eq(cur.read_f64_be().unwrap(), 99.99);
}

#[test]
fn write_le_roundtrip() {
    let mut buf = Vec::new();
    let mut cur = Cursor::new(&mut buf);
    cur.write_u8_le(0xFF).unwrap();
    cur.write_i16_le(-1000).unwrap();
    cur.write_u32_le(123_456).unwrap();
    cur.write_i64_le(i64::MIN).unwrap();
    cur.write_u128_le(u128::MAX).unwrap();
    cur.write_i128_le(i128::MIN).unwrap();
    cur.write_f32_le(1.5).unwrap();
    cur.write_f64_le(-99.99).unwrap();

    let mut cur = Cursor::new(&buf);
    assert_eq!(cur.read_u8_le().unwrap(), 0xFF);
    assert_eq!(cur.read_i16_le().unwrap(), -1000);
    assert_eq!(cur.read_u32_le().unwrap(), 123_456);
    assert_eq!(cur.read_i64_le().unwrap(), i64::MIN);
    assert_eq!(cur.read_u128_le().unwrap(), u128::MAX);
    assert_eq!(cur.read_i128_le().unwrap(), i128::MIN);
    assert_f32_bits_eq(cur.read_f32_le().unwrap(), 1.5);
    assert_f64_bits_eq(cur.read_f64_le().unwrap(), -99.99);
}

#[test]
fn write_be_roundtrip() {
    let mut buf = Vec::new();
    let mut cur = Cursor::new(&mut buf);
    cur.write_u8_be(0x42).unwrap();
    cur.write_i8_be(-5).unwrap();
    cur.write_i16_be(1000).unwrap();
    cur.write_u32_be(0xDEAD_BEEF).unwrap();
    cur.write_i64_be(i64::MAX).unwrap();
    cur.write_u128_be(u128::MAX).unwrap();
    cur.write_i128_be(i128::MIN).unwrap();
    cur.write_f32_be(2.5).unwrap();
    cur.write_f64_be(100.001).unwrap();

    let mut cur = Cursor::new(&buf);
    assert_eq!(cur.read_u8_be().unwrap(), 0x42);
    assert_eq!(cur.read_i8_be().unwrap(), -5);
    assert_eq!(cur.read_i16_be().unwrap(), 1000);
    assert_eq!(cur.read_u32_be().unwrap(), 0xDEAD_BEEF);
    assert_eq!(cur.read_i64_be().unwrap(), i64::MAX);
    assert_eq!(cur.read_u128_be().unwrap(), u128::MAX);
    assert_eq!(cur.read_i128_be().unwrap(), i128::MIN);
    assert_f32_bits_eq(cur.read_f32_be().unwrap(), 2.5);
    assert_f64_bits_eq(cur.read_f64_be().unwrap(), 100.001);
}

#[test]
fn read_endian_dispatch() {
    let le_data = 42u32.to_le_bytes();
    let be_data = 42u32.to_be_bytes();

    let mut cur = Cursor::new(&le_data);
    assert_eq!(cur.read_u32(Endian::Little).unwrap(), 42);

    let mut cur = Cursor::new(&be_data);
    assert_eq!(cur.read_u32(Endian::Big).unwrap(), 42);
}

#[test]
fn write_endian_dispatch() {
    let mut buf = Vec::new();
    let mut cur = Cursor::new(&mut buf);
    cur.write_u16(0x1234, Endian::Little).unwrap();
    cur.write_u16(0x1234, Endian::Big).unwrap();

    assert_eq!(&buf[0..2], &0x1234u16.to_le_bytes());
    assert_eq!(&buf[2..4], &0x1234u16.to_be_bytes());
}

#[test]
fn endian_roundtrip_all_types() {
    for endian in [Endian::Little, Endian::Big] {
        let mut buf = Vec::new();
        let mut w = Cursor::new(&mut buf);
        w.write_u8(0xAB, endian).unwrap();
        w.write_i8(-1, endian).unwrap();
        w.write_u16(1000, endian).unwrap();
        w.write_i16(-1000, endian).unwrap();
        w.write_u32(100_000, endian).unwrap();
        w.write_i32(-100_000, endian).unwrap();
        w.write_u64(u64::MAX, endian).unwrap();
        w.write_i64(i64::MIN, endian).unwrap();
        w.write_u128(u128::MAX, endian).unwrap();
        w.write_i128(i128::MIN, endian).unwrap();
        w.write_f32(1.5, endian).unwrap();
        w.write_f64(2.5, endian).unwrap();

        assert_eq!(buf, all_type_bytes(endian));

        let mut r = Cursor::new(&buf);
        assert_eq!(r.read_u8(endian).unwrap(), 0xAB);
        assert_eq!(r.read_i8(endian).unwrap(), -1);
        assert_eq!(r.read_u16(endian).unwrap(), 1000);
        assert_eq!(r.read_i16(endian).unwrap(), -1000);
        assert_eq!(r.read_u32(endian).unwrap(), 100_000);
        assert_eq!(r.read_i32(endian).unwrap(), -100_000);
        assert_eq!(r.read_u64(endian).unwrap(), u64::MAX);
        assert_eq!(r.read_i64(endian).unwrap(), i64::MIN);
        assert_eq!(r.read_u128(endian).unwrap(), u128::MAX);
        assert_eq!(r.read_i128(endian).unwrap(), i128::MIN);
        assert_f32_bits_eq(r.read_f32(endian).unwrap(), 1.5);
        assert_f64_bits_eq(r.read_f64(endian).unwrap(), 2.5);
    }
}

#[test]
fn read_le_eof() {
    let data = [0u8; 1];
    let mut cur = Cursor::new(&data);
    assert!(cur.read_u16_le().is_err());
}

#[test]
fn endian_reads_report_eof_for_both_orders() {
    for endian in [Endian::Little, Endian::Big] {
        let mut cur = Cursor::new(&[0]);
        assert!(cur.read_u16(endian).is_err());
    }
}

#[test]
fn endian_reads_propagate_reader_errors() {
    for endian in [Endian::Little, Endian::Big] {
        let error = FailingIo.read_u32(endian).unwrap_err();
        assert!(!is_unexpected_eof(&error));
    }
}

#[test]
fn endian_writes_propagate_writer_errors() {
    for endian in [Endian::Little, Endian::Big] {
        let error = FailingIo.write_u32(42, endian).unwrap_err();
        assert!(!is_unexpected_eof(&error));
    }
}
