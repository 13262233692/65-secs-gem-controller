use crate::Secs2Node;
use super::format::{FormatHeader, Secs2Format, FormatError};

const MAX_RECURSION_DEPTH: usize = 64;

pub struct Secs2Encoder;

impl Secs2Encoder {
    pub fn encode(node: &Secs2Node) -> Result<Vec<u8>, EncodeError> {
        let mut buf = Vec::new();
        Self::encode_recursive(node, &mut buf, 0)?;
        Ok(buf)
    }

    fn encode_recursive(node: &Secs2Node, buf: &mut Vec<u8>, depth: usize) -> Result<(), EncodeError> {
        if depth > MAX_RECURSION_DEPTH {
            return Err(EncodeError::RecursionDepthExceeded(depth));
        }

        let format = Secs2Format::from_format_code(node.format_code)
            .ok_or_else(|| EncodeError::UnknownFormatCode(node.format_code))?;

        if format == Secs2Format::List {
            let child_count = node.children.as_ref().map(|c| c.len()).unwrap_or(0) as u32;
            let header = FormatHeader {
                format,
                num_items: child_count,
                header_len: 0,
            };
            buf.extend(header.encode());

            if let Some(ref children) = node.children {
                for child in children {
                    Self::encode_recursive(child, buf, depth + 1)?;
                }
            }
        } else {
            let value_str = node.value.as_deref().unwrap_or("");
            let payload = Self::encode_value(format, value_str)?;

            let num_items = if format.is_string() {
                (payload.len() / format.item_size().max(1)) as u32
            } else if format == Secs2Format::Binary || format == Secs2Format::Boolean {
                payload.len() as u32
            } else {
                let item_size = format.item_size();
                if item_size > 0 {
                    (payload.len() / item_size) as u32
                } else {
                    node.byte_length
                }
            };

            let header = FormatHeader {
                format,
                num_items,
                header_len: 0,
            };
            buf.extend(header.encode());
            buf.extend(payload);
        }

        Ok(())
    }

    fn encode_value(format: Secs2Format, value: &str) -> Result<Vec<u8>, EncodeError> {
        match format {
            Secs2Format::ASCII => Self::encode_ascii(value),
            Secs2Format::JIS8 => Self::encode_jis8(value),
            Secs2Format::Binary => Self::encode_binary(value),
            Secs2Format::Boolean => Self::encode_boolean(value),
            Secs2Format::U1 => Self::encode_u1(value),
            Secs2Format::U2 => Self::encode_u2(value),
            Secs2Format::U4 => Self::encode_u4(value),
            Secs2Format::U8 => Self::encode_u8(value),
            Secs2Format::I1 => Self::encode_i1(value),
            Secs2Format::I2 => Self::encode_i2(value),
            Secs2Format::I4 => Self::encode_i4(value),
            Secs2Format::I8 => Self::encode_i8(value),
            Secs2Format::F4 => Self::encode_f4(value),
            Secs2Format::F8 => Self::encode_f8(value),
            Secs2Format::List => Ok(Vec::new()),
        }
    }

    fn encode_ascii(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut bytes = value.as_bytes().to_vec();
        if bytes.len() % 2 != 0 {
            bytes.push(0x20);
        }
        Ok(bytes)
    }

    fn encode_jis8(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut bytes = value.as_bytes().to_vec();
        if bytes.len() % 2 != 0 {
            bytes.push(0x00);
        }
        Ok(bytes)
    }

    fn encode_binary(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split_whitespace() {
            let trimmed = part.trim_start_matches("0x").trim_start_matches("0X");
            let byte = u8::from_str_radix(trimmed, 16)
                .map_err(|_| EncodeError::ValueParseFailed {
                    format: "Binary",
                    value: part.to_string(),
                    reason: "invalid hex byte".to_string(),
                })?;
            result.push(byte);
        }
        Ok(result)
    }

    fn encode_boolean(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let b: u8 = match trimmed {
                "true" | "TRUE" | "1" => 1,
                "false" | "FALSE" | "0" => 0,
                _ => trimmed.parse::<u8>().map_err(|_| EncodeError::ValueParseFailed {
                    format: "Boolean",
                    value: trimmed.to_string(),
                    reason: "expected true/false/0/1".to_string(),
                })?,
            };
            result.push(b);
        }
        Ok(result)
    }

    fn encode_u1(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: u64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "U1",
                value: trimmed.to_string(),
                reason: "invalid unsigned integer".to_string(),
            })?;
            if v > 0xFF {
                return Err(EncodeError::ValueOutOfRange {
                    format: "U1",
                    value: v,
                    min: 0,
                    max: 0xFF,
                });
            }
            result.push(v as u8);
        }
        Ok(result)
    }

    fn encode_u2(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: u64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "U2",
                value: trimmed.to_string(),
                reason: "invalid unsigned integer".to_string(),
            })?;
            if v > 0xFFFF {
                return Err(EncodeError::ValueOutOfRange {
                    format: "U2",
                    value: v,
                    min: 0,
                    max: 0xFFFF,
                });
            }
            result.extend_from_slice(&(v as u16).to_be_bytes());
        }
        Ok(result)
    }

    fn encode_u4(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: u64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "U4",
                value: trimmed.to_string(),
                reason: "invalid unsigned integer".to_string(),
            })?;
            if v > 0xFFFFFFFF {
                return Err(EncodeError::ValueOutOfRange {
                    format: "U4",
                    value: v,
                    min: 0,
                    max: 0xFFFFFFFF,
                });
            }
            result.extend_from_slice(&(v as u32).to_be_bytes());
        }
        Ok(result)
    }

    fn encode_u8(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: u64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "U8",
                value: trimmed.to_string(),
                reason: "invalid unsigned integer".to_string(),
            })?;
            result.extend_from_slice(&v.to_be_bytes());
        }
        Ok(result)
    }

    fn encode_i1(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: i64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "I1",
                value: trimmed.to_string(),
                reason: "invalid signed integer".to_string(),
            })?;
            if v < -128 || v > 127 {
                return Err(EncodeError::ValueOutOfRange {
                    format: "I1",
                    value: v as u64,
                    min: -128i64 as u64,
                    max: 127,
                });
            }
            result.push(v as i8 as u8);
        }
        Ok(result)
    }

    fn encode_i2(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: i64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "I2",
                value: trimmed.to_string(),
                reason: "invalid signed integer".to_string(),
            })?;
            if v < -32768 || v > 32767 {
                return Err(EncodeError::ValueOutOfRange {
                    format: "I2",
                    value: v as u64,
                    min: -32768i64 as u64,
                    max: 32767,
                });
            }
            result.extend_from_slice(&(v as i16).to_be_bytes());
        }
        Ok(result)
    }

    fn encode_i4(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: i64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "I4",
                value: trimmed.to_string(),
                reason: "invalid signed integer".to_string(),
            })?;
            if v < -2147483648 || v > 2147483647 {
                return Err(EncodeError::ValueOutOfRange {
                    format: "I4",
                    value: v as u64,
                    min: -2147483648i64 as u64,
                    max: 2147483647,
                });
            }
            result.extend_from_slice(&(v as i32).to_be_bytes());
        }
        Ok(result)
    }

    fn encode_i8(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: i64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "I8",
                value: trimmed.to_string(),
                reason: "invalid signed integer".to_string(),
            })?;
            result.extend_from_slice(&v.to_be_bytes());
        }
        Ok(result)
    }

    fn encode_f4(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: f32 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "F4",
                value: trimmed.to_string(),
                reason: "invalid float".to_string(),
            })?;
            result.extend_from_slice(&v.to_be_bytes());
        }
        Ok(result)
    }

    fn encode_f8(value: &str) -> Result<Vec<u8>, EncodeError> {
        let mut result = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            let v: f64 = trimmed.parse().map_err(|_| EncodeError::ValueParseFailed {
                format: "F8",
                value: trimmed.to_string(),
                reason: "invalid float".to_string(),
            })?;
            result.extend_from_slice(&v.to_be_bytes());
        }
        Ok(result)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("unknown format code: 0x{0:02X}")]
    UnknownFormatCode(u8),
    #[error("recursion depth exceeded: {0}")]
    RecursionDepthExceeded(usize),
    #[error("{format} value out of range: {value} (valid: {min}..={max})")]
    ValueOutOfRange {
        format: &'static str,
        value: u64,
        min: u64,
        max: u64,
    },
    #[error("{format} value parse failed: '{value}' - {reason}")]
    ValueParseFailed {
        format: &'static str,
        value: String,
        reason: String,
    },
    #[error("format error: {0}")]
    Format(#[from] FormatError),
}

impl From<EncodeError> for FormatError {
    fn from(_: EncodeError) -> Self {
        FormatError::EmptyData
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secs2::decoder::Secs2Decoder;

    fn roundtrip_encode_decode(node: &Secs2Node) -> Secs2Node {
        let encoded = Secs2Encoder::encode(node).unwrap();
        Secs2Decoder::decode(&encoded).unwrap()
    }

    #[test]
    fn test_encode_ascii_no_padding() {
        let node = Secs2Node {
            format: "ASCII".to_string(),
            format_code: Secs2Format::ASCII.format_code(),
            value: Some("AB".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 0,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x41, 0x02, 0x41, 0x42]);
    }

    #[test]
    fn test_encode_ascii_odd_padding() {
        let node = Secs2Node {
            format: "ASCII".to_string(),
            format_code: Secs2Format::ASCII.format_code(),
            value: Some("ABC".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 0,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x41, 0x04, 0x41, 0x42, 0x43, 0x20]);
    }

    #[test]
    fn test_encode_u2_single() {
        let node = Secs2Node {
            format: "U2".to_string(),
            format_code: Secs2Format::U2.format_code(),
            value: Some("1000".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x19, 0x01, 0x03, 0xE8]);
    }

    #[test]
    fn test_encode_u2_max_value() {
        let node = Secs2Node {
            format: "U2".to_string(),
            format_code: Secs2Format::U2.format_code(),
            value: Some("65535".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x19, 0x01, 0xFF, 0xFF]);
    }

    #[test]
    fn test_encode_u2_overflow_rejected() {
        let node = Secs2Node {
            format: "U2".to_string(),
            format_code: Secs2Format::U2.format_code(),
            value: Some("65536".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let result = Secs2Encoder::encode(&node);
        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            EncodeError::ValueOutOfRange { format, value, min, max } => {
                assert_eq!(format, "U2");
                assert_eq!(value, 65536);
                assert_eq!(max, 0xFFFF);
            }
            _ => panic!("expected ValueOutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_encode_u4_overflow_rejected() {
        let node = Secs2Node {
            format: "U4".to_string(),
            format_code: Secs2Format::U4.format_code(),
            value: Some("4294967296".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let result = Secs2Encoder::encode(&node);
        assert!(result.is_err());
    }

    #[test]
    fn test_encode_i2_negative() {
        let node = Secs2Node {
            format: "I2".to_string(),
            format_code: Secs2Format::I2.format_code(),
            value: Some("-1".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x29, 0x01, 0xFF, 0xFF]);
    }

    #[test]
    fn test_encode_i2_overflow_rejected() {
        let node = Secs2Node {
            format: "I2".to_string(),
            format_code: Secs2Format::I2.format_code(),
            value: Some("32768".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let result = Secs2Encoder::encode(&node);
        assert!(result.is_err());
    }

    #[test]
    fn test_encode_u4_single() {
        let node = Secs2Node {
            format: "U4".to_string(),
            format_code: Secs2Format::U4.format_code(),
            value: Some("42".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x15, 0x01, 0x00, 0x00, 0x00, 0x2A]);
    }

    #[test]
    fn test_encode_binary() {
        let node = Secs2Node {
            format: "Binary".to_string(),
            format_code: Secs2Format::Binary.format_code(),
            value: Some("0xFF 0xAA".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 2,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x09, 0x02, 0xFF, 0xAA]);
    }

    #[test]
    fn test_encode_nested_list_roundtrip() {
        let original = Secs2Node {
            format: "List".to_string(),
            format_code: Secs2Format::List.format_code(),
            value: None,
            children: Some(vec![
                Secs2Node {
                    format: "ASCII".to_string(),
                    format_code: Secs2Format::ASCII.format_code(),
                    value: Some("TEST".to_string()),
                    children: None,
                    raw_hex: String::new(),
                    byte_length: 0,
                },
                Secs2Node {
                    format: "List".to_string(),
                    format_code: Secs2Format::List.format_code(),
                    value: None,
                    children: Some(vec![
                        Secs2Node {
                            format: "U4".to_string(),
                            format_code: Secs2Format::U4.format_code(),
                            value: Some("100".to_string()),
                            children: None,
                            raw_hex: String::new(),
                            byte_length: 1,
                        },
                    ]),
                    raw_hex: String::new(),
                    byte_length: 1,
                },
            ]),
            raw_hex: String::new(),
            byte_length: 2,
        };

        let decoded = roundtrip_encode_decode(&original);
        assert_eq!(decoded.format, "List");
        let children = decoded.children.unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].format, "ASCII");
        assert_eq!(children[0].value.as_ref().unwrap().trim_end_matches('\0').trim_end_matches(' '), "TEST");
        assert_eq!(children[1].format, "List");
    }

    #[test]
    fn test_encode_s2f41_like() {
        let s2f41_tree = Secs2Node {
            format: "List".to_string(),
            format_code: Secs2Format::List.format_code(),
            value: None,
            children: Some(vec![
                Secs2Node {
                    format: "U4".to_string(),
                    format_code: Secs2Format::U4.format_code(),
                    value: Some("1".to_string()),
                    children: None,
                    raw_hex: String::new(),
                    byte_length: 1,
                },
                Secs2Node {
                    format: "ASCII".to_string(),
                    format_code: Secs2Format::ASCII.format_code(),
                    value: Some("PP-SELECT".to_string()),
                    children: None,
                    raw_hex: String::new(),
                    byte_length: 0,
                },
                Secs2Node {
                    format: "List".to_string(),
                    format_code: Secs2Format::List.format_code(),
                    value: None,
                    children: Some(vec![
                        Secs2Node {
                            format: "ASCII".to_string(),
                            format_code: Secs2Format::ASCII.format_code(),
                            value: Some("RECIPE01".to_string()),
                            children: None,
                            raw_hex: String::new(),
                            byte_length: 0,
                        },
                    ]),
                    raw_hex: String::new(),
                    byte_length: 1,
                },
            ]),
            raw_hex: String::new(),
            byte_length: 3,
        };

        let encoded = Secs2Encoder::encode(&s2f41_tree).unwrap();
        let decoded = Secs2Decoder::decode(&encoded).unwrap();
        assert_eq!(decoded.format, "List");
        let children = decoded.children.unwrap();
        assert_eq!(children.len(), 3);
        assert_eq!(children[0].format, "U4");
        assert_eq!(children[0].value.as_ref().unwrap(), "1");
        assert_eq!(children[1].format, "ASCII");
        assert_eq!(children[2].format, "List");
    }

    #[test]
    fn test_encode_s7f3_like() {
        let s7f3_tree = Secs2Node {
            format: "List".to_string(),
            format_code: Secs2Format::List.format_code(),
            value: None,
            children: Some(vec![
                Secs2Node {
                    format: "ASCII".to_string(),
                    format_code: Secs2Format::ASCII.format_code(),
                    value: Some("RECIPE_P01".to_string()),
                    children: None,
                    raw_hex: String::new(),
                    byte_length: 0,
                },
                Secs2Node {
                    format: "Binary".to_string(),
                    format_code: Secs2Format::Binary.format_code(),
                    value: Some("0x01 0x02 0x03 0x04".to_string()),
                    children: None,
                    raw_hex: String::new(),
                    byte_length: 4,
                },
            ]),
            raw_hex: String::new(),
            byte_length: 2,
        };

        let encoded = Secs2Encoder::encode(&s7f3_tree).unwrap();
        let decoded = Secs2Decoder::decode(&encoded).unwrap();
        assert_eq!(decoded.format, "List");
        let children = decoded.children.unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].format, "ASCII");
        assert_eq!(children[1].format, "Binary");
    }

    #[test]
    fn test_encode_u2_multi_value() {
        let node = Secs2Node {
            format: "U2".to_string(),
            format_code: Secs2Format::U2.format_code(),
            value: Some("100, 200, 300".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 3,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        let decoded = Secs2Decoder::decode(&encoded).unwrap();
        assert_eq!(decoded.format, "U2");
        assert_eq!(decoded.value.unwrap(), "100, 200, 300");
    }

    #[test]
    fn test_encode_f4_value() {
        let node = Secs2Node {
            format: "F4".to_string(),
            format_code: Secs2Format::F4.format_code(),
            value: Some("3.14".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        let decoded = Secs2Decoder::decode(&encoded).unwrap();
        assert_eq!(decoded.format, "F4");
    }

    #[test]
    fn test_encode_invalid_hex_binary_rejected() {
        let node = Secs2Node {
            format: "Binary".to_string(),
            format_code: Secs2Format::Binary.format_code(),
            value: Some("0xZZ".to_string()),
            children: None,
            raw_hex: String::new(),
            byte_length: 1,
        };
        let result = Secs2Encoder::encode(&node);
        assert!(result.is_err());
    }

    #[test]
    fn test_encode_empty_list() {
        let node = Secs2Node {
            format: "List".to_string(),
            format_code: Secs2Format::List.format_code(),
            value: None,
            children: None,
            raw_hex: String::new(),
            byte_length: 0,
        };
        let encoded = Secs2Encoder::encode(&node).unwrap();
        assert_eq!(encoded, vec![0x00]);
    }
}
