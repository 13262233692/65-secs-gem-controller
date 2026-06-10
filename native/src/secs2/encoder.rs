use crate::Secs2Node;
use super::format::FormatError;

pub struct Secs2Encoder;

impl Secs2Encoder {
    pub fn encode(node: &Secs2Node) -> Result<Vec<u8>, FormatError> {
        super::decoder::Secs2Decoder::encode(node)
    }
}
