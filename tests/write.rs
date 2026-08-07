//! Integration tests for fixed-endian writing helpers.

use nostdio::{IoError, Write, WriteBe, WriteLe, invalid_seek, is_unexpected_eof};

fn expected_le_bytes() -> Vec<u8> {
    let mut bytes = vec![0xAB];
    bytes.extend_from_slice(&(-1i8).to_le_bytes());
    bytes.extend_from_slice(&0x1234u16.to_le_bytes());
    bytes.extend_from_slice(&(-1234i16).to_le_bytes());
    bytes.extend_from_slice(&0x1234_5678u32.to_le_bytes());
    bytes.extend_from_slice(&(-123_456i32).to_le_bytes());
    bytes.extend_from_slice(&0x0123_4567_89AB_CDEFu64.to_le_bytes());
    bytes.extend_from_slice(&(-123_456_789i64).to_le_bytes());
    bytes.extend_from_slice(&0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210u128.to_le_bytes());
    bytes.extend_from_slice(&(-123_456_789_012_345_678_901_234_567_890i128).to_le_bytes());
    bytes.extend_from_slice(&1.5f32.to_le_bytes());
    bytes.extend_from_slice(&(-2.5f64).to_le_bytes());
    bytes
}

fn expected_be_bytes() -> Vec<u8> {
    let mut bytes = vec![0xAB];
    bytes.extend_from_slice(&(-1i8).to_be_bytes());
    bytes.extend_from_slice(&0x1234u16.to_be_bytes());
    bytes.extend_from_slice(&(-1234i16).to_be_bytes());
    bytes.extend_from_slice(&0x1234_5678u32.to_be_bytes());
    bytes.extend_from_slice(&(-123_456i32).to_be_bytes());
    bytes.extend_from_slice(&0x0123_4567_89AB_CDEFu64.to_be_bytes());
    bytes.extend_from_slice(&(-123_456_789i64).to_be_bytes());
    bytes.extend_from_slice(&0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210u128.to_be_bytes());
    bytes.extend_from_slice(&(-123_456_789_012_345_678_901_234_567_890i128).to_be_bytes());
    bytes.extend_from_slice(&1.5f32.to_be_bytes());
    bytes.extend_from_slice(&(-2.5f64).to_be_bytes());
    bytes
}

#[test]
fn little_endian_writers_emit_expected_bytes() {
    let mut bytes = Vec::new();

    bytes.write_u8_le(0xAB).unwrap();
    bytes.write_i8_le(-1).unwrap();
    bytes.write_u16_le(0x1234).unwrap();
    bytes.write_i16_le(-1234).unwrap();
    bytes.write_u32_le(0x1234_5678).unwrap();
    bytes.write_i32_le(-123_456).unwrap();
    bytes.write_u64_le(0x0123_4567_89AB_CDEF).unwrap();
    bytes.write_i64_le(-123_456_789).unwrap();
    bytes
        .write_u128_le(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210)
        .unwrap();
    bytes
        .write_i128_le(-123_456_789_012_345_678_901_234_567_890)
        .unwrap();
    bytes.write_f32_le(1.5).unwrap();
    bytes.write_f64_le(-2.5).unwrap();

    assert_eq!(bytes, expected_le_bytes());
}

#[test]
fn big_endian_writers_emit_expected_bytes() {
    let mut bytes = Vec::new();

    bytes.write_u8_be(0xAB).unwrap();
    bytes.write_i8_be(-1).unwrap();
    bytes.write_u16_be(0x1234).unwrap();
    bytes.write_i16_be(-1234).unwrap();
    bytes.write_u32_be(0x1234_5678).unwrap();
    bytes.write_i32_be(-123_456).unwrap();
    bytes.write_u64_be(0x0123_4567_89AB_CDEF).unwrap();
    bytes.write_i64_be(-123_456_789).unwrap();
    bytes
        .write_u128_be(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210)
        .unwrap();
    bytes
        .write_i128_be(-123_456_789_012_345_678_901_234_567_890)
        .unwrap();
    bytes.write_f32_be(1.5).unwrap();
    bytes.write_f64_be(-2.5).unwrap();

    assert_eq!(bytes, expected_be_bytes());
}

struct OneByteWriter {
    bytes: Vec<u8>,
    writes: usize,
}

impl Write for OneByteWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IoError> {
        self.writes += 1;
        let count = usize::from(!buf.is_empty());
        self.bytes.extend_from_slice(&buf[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

#[test]
fn primitive_writers_retry_partial_writes() {
    let mut writer = OneByteWriter {
        bytes: Vec::new(),
        writes: 0,
    };

    writer.write_u32_be(0x1234_5678).unwrap();

    assert_eq!(writer.bytes, 0x1234_5678u32.to_be_bytes());
    assert_eq!(writer.writes, size_of::<u32>());
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> Result<usize, IoError> {
        Err(invalid_seek())
    }

    fn flush(&mut self) -> Result<(), IoError> {
        Ok(())
    }
}

#[test]
fn fixed_endian_writers_propagate_errors() {
    let little_error = FailingWriter.write_u64_le(1).unwrap_err();
    let big_error = FailingWriter.write_u64_be(1).unwrap_err();

    assert!(!is_unexpected_eof(&little_error));
    assert!(!is_unexpected_eof(&big_error));
}
