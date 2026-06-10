use super::frame::{HsmsFrame, HsmsFrameError};

const LENGTH_FIELD_BYTES: usize = 4;
const MAX_FRAME_SIZE: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AccumulatorState {
    ReadLength,
    ReadBody,
}

pub struct FrameAccumulator {
    state: AccumulatorState,
    length_buf: [u8; LENGTH_FIELD_BYTES],
    length_filled: usize,
    declared_body_len: usize,
    body_buf: Vec<u8>,
    pending_frames: Vec<HsmsFrame>,
}

impl FrameAccumulator {
    pub fn new() -> Self {
        Self {
            state: AccumulatorState::ReadLength,
            length_buf: [0u8; LENGTH_FIELD_BYTES],
            length_filled: 0,
            declared_body_len: 0,
            body_buf: Vec::new(),
            pending_frames: Vec::new(),
        }
    }

    pub fn feed(&mut self, data: &[u8]) -> Result<(), FrameAccumulatorError> {
        let mut cursor = 0;

        while cursor < data.len() {
            match self.state {
                AccumulatorState::ReadLength => {
                    let needed = LENGTH_FIELD_BYTES - self.length_filled;
                    let available = data.len() - cursor;
                    let consume = needed.min(available);

                    self.length_buf[self.length_filled..self.length_filled + consume]
                        .copy_from_slice(&data[cursor..cursor + consume]);
                    self.length_filled += consume;
                    cursor += consume;

                    if self.length_filled == LENGTH_FIELD_BYTES {
                        let body_len = u32::from_be_bytes(self.length_buf) as usize;

                        if body_len < HsmsFrame::HEADER_LEN {
                            self.reset();
                            return Err(FrameAccumulatorError::FrameTooShort(body_len));
                        }

                        if body_len > MAX_FRAME_SIZE {
                            self.reset();
                            return Err(FrameAccumulatorError::FrameTooLarge(body_len));
                        }

                        self.declared_body_len = body_len;
                        self.body_buf.reserve(body_len);
                        self.state = AccumulatorState::ReadBody;
                    }
                }

                AccumulatorState::ReadBody => {
                    let needed = self.declared_body_len - self.body_buf.len();
                    let available = data.len() - cursor;
                    let consume = needed.min(available);

                    self.body_buf.extend_from_slice(&data[cursor..cursor + consume]);
                    cursor += consume;

                    if self.body_buf.len() == self.declared_body_len {
                        let full_frame_len = LENGTH_FIELD_BYTES + self.declared_body_len;
                        let mut full_frame = Vec::with_capacity(full_frame_len);
                        full_frame.extend_from_slice(&self.length_buf);
                        full_frame.append(&mut self.body_buf);

                        match HsmsFrame::decode(&full_frame) {
                            Ok(frame) => {
                                self.pending_frames.push(frame);
                            }
                            Err(HsmsFrameError::IncompleteMessage { .. }) => {
                                self.reset();
                                return Err(FrameAccumulatorError::InternalConsistency(
                                    "decode says incomplete but we accumulated the declared length",
                                ));
                            }
                            Err(e) => {
                                self.reset();
                                return Err(FrameAccumulatorError::DecodeFailed(e));
                            }
                        }

                        self.reset();
                    }
                }
            }
        }

        Ok(())
    }

    pub fn drain_frames(&mut self) -> Vec<HsmsFrame> {
        std::mem::take(&mut self.pending_frames)
    }

    pub fn has_partial_data(&self) -> bool {
        self.length_filled > 0 || !self.body_buf.is_empty()
    }

    fn reset(&mut self) {
        self.state = AccumulatorState::ReadLength;
        self.length_buf = [0u8; LENGTH_FIELD_BYTES];
        self.length_filled = 0;
        self.declared_body_len = 0;
        self.body_buf.clear();
    }
}

impl Default for FrameAccumulator {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FrameAccumulatorError {
    #[error("frame body length {0} is below minimum HSMS header size")]
    FrameTooShort(usize),
    #[error("frame body length {0} exceeds maximum allowed size ({max})", max = MAX_FRAME_SIZE)]
    FrameTooLarge(usize),
    #[error("frame decode failed: {0}")]
    DecodeFailed(#[from] HsmsFrameError),
    #[error("internal consistency error: {0}")]
    InternalConsistency(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::frame::HsmsMessageType;

    fn make_select_rsp() -> Vec<u8> {
        let frame = HsmsFrame::select_rsp(0, [0x00, 0x00, 0x00, 0x01]);
        frame.encode()
    }

    fn make_linktest_req() -> Vec<u8> {
        let frame = HsmsFrame::linktest_req([0x00, 0x00, 0x00, 0x02]);
        frame.encode()
    }

    fn make_data_msg(payload: &[u8]) -> Vec<u8> {
        let frame = HsmsFrame::data_msg(1, 6, 11, [0x00, 0x00, 0x00, 0x03], payload.to_vec());
        frame.encode()
    }

    #[test]
    fn test_single_frame_in_one_read() {
        let mut acc = FrameAccumulator::new();
        let data = make_select_rsp();
        let result = acc.feed(&data);
        assert!(result.is_ok(), "feed returned error: {:?}", result);
        let frames = acc.drain_frames();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].message_type, HsmsMessageType::SelectRsp);
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_frame_split_across_two_reads() {
        let mut acc = FrameAccumulator::new();
        let data = make_select_rsp();

        let mid = data.len() / 2;
        acc.feed(&data[..mid]).unwrap();
        let frames1 = acc.drain_frames();
        assert!(frames1.is_empty());
        assert!(acc.has_partial_data());

        acc.feed(&data[mid..]).unwrap();
        let frames2 = acc.drain_frames();
        assert_eq!(frames2.len(), 1);
        assert_eq!(frames2[0].message_type, HsmsMessageType::SelectRsp);
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_length_field_split_across_reads() {
        let mut acc = FrameAccumulator::new();
        let data = make_select_rsp();

        acc.feed(&data[..2]).unwrap();
        let frames1 = acc.drain_frames();
        assert!(frames1.is_empty());
        assert!(acc.has_partial_data());

        acc.feed(&data[2..]).unwrap();
        let frames2 = acc.drain_frames();
        assert_eq!(frames2.len(), 1);
        assert_eq!(frames2[0].message_type, HsmsMessageType::SelectRsp);
    }

    #[test]
    fn test_byte_by_byte_feeding() {
        let mut acc = FrameAccumulator::new();
        let data = make_select_rsp();

        for i in 0..data.len() - 1 {
            acc.feed(&data[i..i + 1]).unwrap();
            let frames = acc.drain_frames();
            assert!(frames.is_empty(), "unexpected frame at byte {}", i);
        }

        acc.feed(&data[data.len() - 1..data.len()]).unwrap();
        let frames = acc.drain_frames();
        assert_eq!(frames.len(), 1);
    }

    #[test]
    fn test_multiple_frames_in_one_read_sticky_packet() {
        let mut acc = FrameAccumulator::new();
        let frame1 = make_select_rsp();
        let frame2 = make_linktest_req();

        let mut combined = Vec::new();
        combined.extend_from_slice(&frame1);
        combined.extend_from_slice(&frame2);

        acc.feed(&combined).unwrap();
        let frames = acc.drain_frames();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].message_type, HsmsMessageType::SelectRsp);
        assert_eq!(frames[1].message_type, HsmsMessageType::LinktestReq);
    }

    #[test]
    fn test_sticky_with_partial_third_frame() {
        let mut acc = FrameAccumulator::new();
        let frame1 = make_select_rsp();
        let frame2 = make_linktest_req();
        let frame3 = make_data_msg(&[0xAA, 0xBB]);

        let mut combined = Vec::new();
        combined.extend_from_slice(&frame1);
        combined.extend_from_slice(&frame2);
        combined.extend_from_slice(&frame3[..6]);

        acc.feed(&combined).unwrap();
        let frames = acc.drain_frames();
        assert_eq!(frames.len(), 2);
        assert!(acc.has_partial_data());

        acc.feed(&frame3[6..]).unwrap();
        let more_frames = acc.drain_frames();
        assert_eq!(more_frames.len(), 1);
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_many_concurrent_event_reports() {
        let mut acc = FrameAccumulator::new();
        let mut combined = Vec::new();
        let count = 50;

        let payload = vec![0x01, 0x03, 0x15, 0x01, 0x00, 0x00, 0x00, 0x01, 0x15, 0x01, 0x00, 0x00, 0x00, 0x64, 0x41, 0x05, 0x45, 0x56, 0x45, 0x4E, 0x54];
        for i in 0..count {
            let frame = HsmsFrame::data_msg(1, 6, 11, [(i >> 24) as u8, (i >> 16) as u8, (i >> 8) as u8, i as u8], payload.clone());
            combined.extend_from_slice(&frame.encode());
        }

        let chunk_size = 7;
        let mut total_frames = 0;
        for chunk in combined.chunks(chunk_size) {
            acc.feed(chunk).unwrap();
            total_frames += acc.drain_frames().len();
        }

        assert_eq!(total_frames, count);
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_frame_too_short_rejected() {
        let mut acc = FrameAccumulator::new();
        let len_bytes = 3u32.to_be_bytes();
        let mut data = len_bytes.to_vec();
        data.extend_from_slice(&[0x00, 0x00, 0x00]);

        let result = acc.feed(&data);
        assert!(result.is_err());
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_frame_too_large_rejected() {
        let mut acc = FrameAccumulator::new();
        let len_bytes = (MAX_FRAME_SIZE as u32 + 1).to_be_bytes();
        let mut data = len_bytes.to_vec();
        data.extend_from_slice(&[0u8; 10]);

        let result = acc.feed(&data);
        assert!(result.is_err());
        assert!(!acc.has_partial_data());
    }

    #[test]
    fn test_rapid_alternating_reads() {
        let mut acc = FrameAccumulator::new();
        let frame_a = make_select_rsp();
        let frame_b = make_linktest_req();

        for _ in 0..10 {
            acc.feed(&frame_a).unwrap();
            acc.feed(&frame_b).unwrap();
        }

        let frames = acc.drain_frames();
        assert_eq!(frames.len(), 20);
        for (i, frame) in frames.iter().enumerate() {
            if i % 2 == 0 {
                assert_eq!(frame.message_type, HsmsMessageType::SelectRsp);
            } else {
                assert_eq!(frame.message_type, HsmsMessageType::LinktestReq);
            }
        }
    }
}
