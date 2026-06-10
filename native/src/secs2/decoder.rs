use crate::Secs2Node;
use super::format::{FormatHeader, Secs2Format, FormatError};

const MAX_RECURSION_DEPTH: usize = 64;

pub struct Secs2Decoder;

impl Secs2Decoder {
    pub fn decode(data: &[u8]) -> Result<Secs2Node, FormatError> {
        Self::decode_recursive(data, 0)
    }

    fn decode_recursive(data: &[u8], depth: usize) -> Result<Secs2Node, FormatError> {
        if depth > MAX_RECURSION_DEPTH {
            return Err(FormatError::RecursionDepthExceeded(depth));
        }

        if data.is_empty() {
            return Err(FormatError::EmptyData);
        }

        let header = FormatHeader::parse(data)?;
        let payload_start = header.header_len;

        let raw_hex = data.iter()
            .take(header.header_len + header.total_data_len())
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<_>>()
            .join("");

        if header.format == Secs2Format::List {
            let mut children = Vec::new();
            let mut offset = payload_start;
            for _ in 0..header.num_items {
                if offset >= data.len() {
                    return Err(FormatError::DataTruncated {
                        expected: offset + 1,
                        actual: data.len(),
                    });
                }
                let child = Self::decode_recursive(&data[offset..], depth + 1)?;
                let child_consumed = Self::calculate_consumed_bytes(&data[offset..])?;
                offset += child_consumed;
                children.push(child);
            }

            Ok(Secs2Node {
                format: header.format.type_name().to_string(),
                format_code: header.format.format_code(),
                value: if header.num_items == 0 {
                    Some("[]".to_string())
                } else {
                    None
                },
                children: if children.is_empty() { None } else { Some(children) },
                raw_hex,
                byte_length: header.num_items,
            })
        } else {
            let data_len = header.total_data_len();
            if payload_start + data_len > data.len() {
                return Err(FormatError::DataTruncated {
                    expected: payload_start + data_len,
                    actual: data.len(),
                });
            }

            let payload = &data[payload_start..payload_start + data_len];
            let value = Self::interpret_value(header.format, header.num_items, payload);

            Ok(Secs2Node {
                format: header.format.type_name().to_string(),
                format_code: header.format.format_code(),
                value: Some(value),
                children: None,
                raw_hex,
                byte_length: header.num_items,
            })
        }
    }

    fn calculate_consumed_bytes(data: &[u8]) -> Result<usize, FormatError> {
        if data.is_empty() {
            return Err(FormatError::EmptyData);
        }

        let header = FormatHeader::parse(data)?;
        let mut consumed = header.header_len;

        if header.format == Secs2Format::List {
            let mut offset = header.header_len;
            for _ in 0..header.num_items {
                if offset >= data.len() {
                    return Err(FormatError::DataTruncated {
                        expected: offset + 1,
                        actual: data.len(),
                    });
                }
                let child_consumed = Self::calculate_consumed_bytes(&data[offset..])?;
                offset += child_consumed;
                consumed += child_consumed;
            }
        } else {
            consumed += header.total_data_len();
        }

        Ok(consumed)
    }

    fn interpret_value(format: Secs2Format, num_items: u32, payload: &[u8]) -> String {
        match format {
            Secs2Format::ASCII => {
                String::from_utf8_lossy(payload).trim_end_matches('\0').to_string()
            }
            Secs2Format::JIS8 => {
                Self::decode_jis8(payload)
            }
            Secs2Format::Binary | Secs2Format::Boolean => {
                if num_items == 1 {
                    format!("0x{:02X}", payload[0])
                } else {
                    payload.iter()
                        .map(|b| format!("{:02X}", b))
                        .collect::<Vec<_>>()
                        .join(" ")
                }
            }
            Secs2Format::I1 => Self::decode_i1_array(payload, num_items),
            Secs2Format::I2 => Self::decode_i2_array(payload, num_items),
            Secs2Format::I4 => Self::decode_i4_array(payload, num_items),
            Secs2Format::I8 => Self::decode_i8_array(payload, num_items),
            Secs2Format::U1 => Self::decode_u1_array(payload, num_items),
            Secs2Format::U2 => Self::decode_u2_array(payload, num_items),
            Secs2Format::U4 => Self::decode_u4_array(payload, num_items),
            Secs2Format::U8 => Self::decode_u8_array(payload, num_items),
            Secs2Format::F4 => Self::decode_f4_array(payload, num_items),
            Secs2Format::F8 => Self::decode_f8_array(payload, num_items),
            Secs2Format::List => "[]".to_string(),
        }
    }

    fn decode_i1_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| payload.get(i).map(|&b| i8::from_be_bytes([b]).to_string()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_i2_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 2;
                if start + 2 <= payload.len() {
                    Some(i16::from_be_bytes([payload[start], payload[start + 1]]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_i4_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 4;
                if start + 4 <= payload.len() {
                    Some(i32::from_be_bytes([payload[start], payload[start + 1], payload[start + 2], payload[start + 3]]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_i8_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 8;
                if start + 8 <= payload.len() {
                    Some(i64::from_be_bytes([
                        payload[start], payload[start + 1], payload[start + 2], payload[start + 3],
                        payload[start + 4], payload[start + 5], payload[start + 6], payload[start + 7],
                    ]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_u1_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| payload.get(i).map(|&b| b.to_string()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_u2_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 2;
                if start + 2 <= payload.len() {
                    Some(u16::from_be_bytes([payload[start], payload[start + 1]]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_u4_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 4;
                if start + 4 <= payload.len() {
                    Some(u32::from_be_bytes([payload[start], payload[start + 1], payload[start + 2], payload[start + 3]]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_u8_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 8;
                if start + 8 <= payload.len() {
                    Some(u64::from_be_bytes([
                        payload[start], payload[start + 1], payload[start + 2], payload[start + 3],
                        payload[start + 4], payload[start + 5], payload[start + 6], payload[start + 7],
                    ]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_f4_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 4;
                if start + 4 <= payload.len() {
                    Some(f32::from_be_bytes([payload[start], payload[start + 1], payload[start + 2], payload[start + 3]]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_f8_array(payload: &[u8], num_items: u32) -> String {
        (0..num_items as usize)
            .filter_map(|i| {
                let start = i * 8;
                if start + 8 <= payload.len() {
                    Some(f64::from_be_bytes([
                        payload[start], payload[start + 1], payload[start + 2], payload[start + 3],
                        payload[start + 4], payload[start + 5], payload[start + 6], payload[start + 7],
                    ]).to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decode_jis8(payload: &[u8]) -> String {
        payload.iter()
            .map(|&b| {
                if b >= 0x21 && b <= 0x7E {
                    (b as char).to_string()
                } else {
                    format!("\\x{:02X}", b)
                }
            })
            .collect()
    }

    pub fn encode(node: &Secs2Node) -> Result<Vec<u8>, FormatError> {
        let mut buf = Vec::new();
        Self::encode_recursive(node, &mut buf, 0)?;
        Ok(buf)
    }

    fn encode_recursive(node: &Secs2Node, buf: &mut Vec<u8>, depth: usize) -> Result<(), FormatError> {
        if depth > MAX_RECURSION_DEPTH {
            return Err(FormatError::RecursionDepthExceeded(depth));
        }

        let format = Secs2Format::from_format_code(node.format_code)
            .ok_or_else(|| FormatError::UnknownFormatCode(node.format_code))?;

        if format == Secs2Format::List {
            let num_items = node.byte_length;
            let header = FormatHeader {
                format,
                num_items,
                header_len: 0,
            };
            buf.extend(header.encode());

            if let Some(ref children) = node.children {
                for child in children {
                    Self::encode_recursive(child, buf, depth + 1)?;
                }
            }
        } else {
            let payload = Self::encode_value(format, node.value.as_deref().unwrap_or(""), node.byte_length);
            let num_items = if format.is_string() {
                (payload.len() / format.item_size().max(1)) as u32
            } else {
                node.byte_length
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

    fn encode_value(format: Secs2Format, value: &str, _num_items: u32) -> Vec<u8> {
        match format {
            Secs2Format::ASCII => {
                let mut bytes = value.as_bytes().to_vec();
                let pad_len = bytes.len() % 2;
                if pad_len > 0 {
                    bytes.push(0x20);
                }
                bytes
            }
            Secs2Format::U1 => Self::encode_uint_values::<1>(value),
            Secs2Format::U2 => Self::encode_uint_values::<2>(value),
            Secs2Format::U4 => Self::encode_uint_values::<4>(value),
            Secs2Format::U8 => Self::encode_uint_values::<8>(value),
            Secs2Format::I1 => Self::encode_int_values::<1>(value),
            Secs2Format::I2 => Self::encode_int_values::<2>(value),
            Secs2Format::I4 => Self::encode_int_values::<4>(value),
            Secs2Format::I8 => Self::encode_int_values::<8>(value),
            Secs2Format::F4 => Self::encode_float_values::<4>(value),
            Secs2Format::F8 => Self::encode_float_values::<8>(value),
            Secs2Format::Binary | Secs2Format::Boolean => {
                value.split_whitespace()
                    .filter_map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).ok())
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn encode_uint_values<const N: usize>(value: &str) -> Vec<u8> {
        let mut buf = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            if let Ok(v) = trimmed.parse::<u64>() {
                let bytes = v.to_be_bytes();
                buf.extend_from_slice(&bytes[8 - N..8]);
            }
        }
        buf
    }

    fn encode_int_values<const N: usize>(value: &str) -> Vec<u8> {
        let mut buf = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            if let Ok(v) = trimmed.parse::<i64>() {
                let bytes = v.to_be_bytes();
                buf.extend_from_slice(&bytes[8 - N..8]);
            }
        }
        buf
    }

    fn encode_float_values<const N: usize>(value: &str) -> Vec<u8> {
        let mut buf = Vec::new();
        for part in value.split(',') {
            let trimmed = part.trim();
            if N == 4 {
                if let Ok(v) = trimmed.parse::<f32>() {
                    buf.extend_from_slice(&v.to_be_bytes());
                }
            } else if let Ok(v) = trimmed.parse::<f64>() {
                buf.extend_from_slice(&v.to_be_bytes());
            }
        }
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_list() {
        let data = vec![0x01, 0x02, 0x09, 0x01, 0xAA, 0x09, 0x01, 0xBB];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "List");
        assert_eq!(result.byte_length, 2);
        let children = result.children.unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].format, "Binary");
        assert_eq!(children[1].format, "Binary");
    }

    #[test]
    fn test_decode_ascii() {
        let data = vec![0x41, 0x05, 0x48, 0x45, 0x4C, 0x4C, 0x4F];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "ASCII");
        assert_eq!(result.value.unwrap(), "HELLO");
    }

    #[test]
    fn test_decode_u4() {
        let data = vec![0x15, 0x01, 0x00, 0x00, 0x00, 0x2A];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "U4");
        assert_eq!(result.value.unwrap(), "42");
    }

    #[test]
    fn test_decode_binary() {
        let data = vec![0x09, 0x01, 0xFF];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "Binary");
        assert_eq!(result.value.unwrap(), "0xFF");
    }

    #[test]
    fn test_decode_nested_list() {
        let data = vec![
            0x01, 0x02,
            0x41, 0x04, 0x54, 0x45, 0x53, 0x54,
            0x01, 0x01,
            0x15, 0x01, 0x00, 0x00, 0x00, 0x64,
        ];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "List");
        assert!(result.children.is_some());
        let children = result.children.unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].format, "ASCII");
        assert_eq!(children[1].format, "List");
    }

    #[test]
    fn test_decode_s6f11_like() {
        let data = vec![
            0x01, 0x03,
            0x15, 0x01, 0x00, 0x00, 0x00, 0x01,
            0x15, 0x01, 0x00, 0x00, 0x00, 0x64,
            0x41, 0x05, 0x45, 0x56, 0x45, 0x4E, 0x54,
        ];
        let result = Secs2Decoder::decode(&data).unwrap();
        assert_eq!(result.format, "List");
        let children = result.children.unwrap();
        assert_eq!(children.len(), 3);
        assert_eq!(children[0].format, "U4");
        assert_eq!(children[1].format, "U4");
        assert_eq!(children[2].format, "ASCII");
        assert_eq!(children[2].value.as_deref(), Some("EVENT"));
    }
}
