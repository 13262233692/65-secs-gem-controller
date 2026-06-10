use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Secs2Format {
    List = 0x00,
    Binary = 0x08,
    Boolean = 0x0C,
    ASCII = 0x40,
    JIS8 = 0x44,
    I8 = 0x30,
    I1 = 0x2C,
    I2 = 0x28,
    I4 = 0x24,
    F8 = 0x38,
    F4 = 0x34,
    U8 = 0x20,
    U1 = 0x1C,
    U2 = 0x18,
    U4 = 0x14,
}

impl Secs2Format {
    pub fn from_format_code(code: u8) -> Option<Self> {
        match code {
            0x00 => Some(Secs2Format::List),
            0x08 => Some(Secs2Format::Binary),
            0x0C => Some(Secs2Format::Boolean),
            0x40 => Some(Secs2Format::ASCII),
            0x44 => Some(Secs2Format::JIS8),
            0x30 => Some(Secs2Format::I8),
            0x2C => Some(Secs2Format::I1),
            0x28 => Some(Secs2Format::I2),
            0x24 => Some(Secs2Format::I4),
            0x38 => Some(Secs2Format::F8),
            0x34 => Some(Secs2Format::F4),
            0x20 => Some(Secs2Format::U8),
            0x1C => Some(Secs2Format::U1),
            0x18 => Some(Secs2Format::U2),
            0x14 => Some(Secs2Format::U4),
            _ => None,
        }
    }

    pub fn format_code(self) -> u8 {
        self as u8
    }

    pub fn item_size(self) -> usize {
        match self {
            Secs2Format::List => 0,
            Secs2Format::Binary => 1,
            Secs2Format::Boolean => 1,
            Secs2Format::ASCII => 1,
            Secs2Format::JIS8 => 2,
            Secs2Format::I8 => 8,
            Secs2Format::I1 => 1,
            Secs2Format::I2 => 2,
            Secs2Format::I4 => 4,
            Secs2Format::F8 => 8,
            Secs2Format::F4 => 4,
            Secs2Format::U8 => 8,
            Secs2Format::U1 => 1,
            Secs2Format::U2 => 2,
            Secs2Format::U4 => 4,
        }
    }

    pub fn type_name(self) -> &'static str {
        match self {
            Secs2Format::List => "List",
            Secs2Format::Binary => "Binary",
            Secs2Format::Boolean => "Boolean",
            Secs2Format::ASCII => "ASCII",
            Secs2Format::JIS8 => "JIS-8",
            Secs2Format::I8 => "I8",
            Secs2Format::I1 => "I1",
            Secs2Format::I2 => "I2",
            Secs2Format::I4 => "I4",
            Secs2Format::F8 => "F8",
            Secs2Format::F4 => "F4",
            Secs2Format::U8 => "U8",
            Secs2Format::U1 => "U1",
            Secs2Format::U2 => "U2",
            Secs2Format::U4 => "U4",
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(
            self,
            Secs2Format::I8 | Secs2Format::I1 | Secs2Format::I2 | Secs2Format::I4
                | Secs2Format::U8 | Secs2Format::U1 | Secs2Format::U2 | Secs2Format::U4
                | Secs2Format::F8 | Secs2Format::F4
        )
    }

    pub fn is_signed_integer(self) -> bool {
        matches!(self, Secs2Format::I1 | Secs2Format::I2 | Secs2Format::I4 | Secs2Format::I8)
    }

    pub fn is_unsigned_integer(self) -> bool {
        matches!(self, Secs2Format::U1 | Secs2Format::U2 | Secs2Format::U4 | Secs2Format::U8)
    }

    pub fn is_float(self) -> bool {
        matches!(self, Secs2Format::F4 | Secs2Format::F8)
    }

    pub fn is_string(self) -> bool {
        matches!(self, Secs2Format::ASCII | Secs2Format::JIS8)
    }
}

impl fmt::Display for Secs2Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.type_name())
    }
}

#[derive(Debug, Clone)]
pub struct FormatHeader {
    pub format: Secs2Format,
    pub num_items: u32,
    pub header_len: usize,
}

impl FormatHeader {
    pub fn parse(data: &[u8]) -> Result<Self, FormatError> {
        if data.is_empty() {
            return Err(FormatError::EmptyData);
        }

        let first_byte = data[0];
        let format_code = first_byte & 0xFC;
        let length_indicator = (first_byte & 0x03) as usize;

        let format = Secs2Format::from_format_code(format_code)
            .ok_or_else(|| FormatError::UnknownFormatCode(format_code))?;

        if data.len() < 1 + length_indicator {
            return Err(FormatError::HeaderTruncated {
                needed: 1 + length_indicator,
                available: data.len(),
            });
        }

        let num_items = match length_indicator {
            0 => 0u32,
            1 => data[1] as u32,
            2 => u16::from_be_bytes([data[1], data[2]]) as u32,
            3 => u32::from_be_bytes([data[1], data[2], data[3], 0]) >> 8,
            _ => return Err(FormatError::InvalidLengthIndicator(length_indicator)),
        };

        Ok(Self {
            format,
            num_items,
            header_len: 1 + length_indicator,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let format_code = self.format.format_code();

        if self.num_items == 0 {
            vec![format_code]
        } else if self.num_items <= 0xFF {
            vec![format_code | 0x01, self.num_items as u8]
        } else if self.num_items <= 0xFFFF {
            let bytes = (self.num_items as u16).to_be_bytes();
            vec![format_code | 0x02, bytes[0], bytes[1]]
        } else {
            let bytes = self.num_items.to_be_bytes();
            vec![format_code | 0x03, bytes[1], bytes[2], bytes[3]]
        }
    }

    pub fn total_data_len(&self) -> usize {
        let item_size = self.format.item_size();
        if self.format == Secs2Format::List {
            0
        } else {
            self.num_items as usize * item_size
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("empty data")]
    EmptyData,
    #[error("unknown format code: 0x{0:02X}")]
    UnknownFormatCode(u8),
    #[error("header truncated: needed {needed}, available {available}")]
    HeaderTruncated { needed: usize, available: usize },
    #[error("invalid length indicator: {0}")]
    InvalidLengthIndicator(usize),
    #[error("data truncated: expected {expected} bytes, got {actual}")]
    DataTruncated { expected: usize, actual: usize },
    #[error("recursion depth exceeded: {0}")]
    RecursionDepthExceeded(usize),
}
