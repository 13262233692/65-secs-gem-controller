use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SType {
    SelectReq = 1,
    SelectRsp = 2,
    DeselectReq = 3,
    DeselectRsp = 4,
    LinktestReq = 5,
    LinktestRsp = 6,
    RejectReq = 7,
    SeparateReq = 9,
}

impl SType {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(SType::SelectReq),
            2 => Some(SType::SelectRsp),
            3 => Some(SType::DeselectReq),
            4 => Some(SType::DeselectRsp),
            5 => Some(SType::LinktestReq),
            6 => Some(SType::LinktestRsp),
            7 => Some(SType::RejectReq),
            9 => Some(SType::SeparateReq),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HsmsPType {
    Secs2 = 0,
    Device = 1,
    Unknown = 2,
}

impl HsmsPType {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(HsmsPType::Secs2),
            1 => Some(HsmsPType::Device),
            2 => Some(HsmsPType::Unknown),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HsmsMessageType {
    Data,
    SelectReq,
    SelectRsp,
    DeselectReq,
    DeselectRsp,
    LinktestReq,
    LinktestRsp,
    Reject,
    Separate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsmsFrame {
    pub session_id: u16,
    pub stream: u8,
    pub function: u8,
    pub p_type: u8,
    pub s_type: u8,
    pub system_bytes: [u8; 4],
    pub message_type: HsmsMessageType,
    pub payload: Vec<u8>,
}

impl HsmsFrame {
    pub const HEADER_LEN: usize = 10;
    pub const SELECT_REQ: u8 = 1;
    pub const SELECT_RSP: u8 = 2;
    pub const DESELECT_REQ: u8 = 3;
    pub const DESELECT_RSP: u8 = 4;
    pub const LINKTEST_REQ: u8 = 5;
    pub const LINKTEST_RSP: u8 = 6;
    pub const REJECT_REQ: u8 = 7;
    pub const SEPARATE_REQ: u8 = 9;

    pub fn data_msg(session_id: u16, stream: u8, function: u8, system_bytes: [u8; 4], payload: Vec<u8>) -> Self {
        Self {
            session_id,
            stream,
            function,
            p_type: 0,
            s_type: 0,
            system_bytes,
            message_type: HsmsMessageType::Data,
            payload,
        }
    }

    pub fn select_req(session_id: u16, system_bytes: [u8; 4]) -> Self {
        Self {
            session_id,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::SELECT_REQ,
            system_bytes,
            message_type: HsmsMessageType::SelectReq,
            payload: Vec::new(),
        }
    }

    pub fn select_rsp(session_id: u16, system_bytes: [u8; 4]) -> Self {
        Self {
            session_id,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::SELECT_RSP,
            system_bytes,
            message_type: HsmsMessageType::SelectRsp,
            payload: Vec::new(),
        }
    }

    pub fn linktest_req(system_bytes: [u8; 4]) -> Self {
        Self {
            session_id: 0,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::LINKTEST_REQ,
            system_bytes,
            message_type: HsmsMessageType::LinktestReq,
            payload: Vec::new(),
        }
    }

    pub fn linktest_rsp(system_bytes: [u8; 4]) -> Self {
        Self {
            session_id: 0,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::LINKTEST_RSP,
            system_bytes,
            message_type: HsmsMessageType::LinktestRsp,
            payload: Vec::new(),
        }
    }

    pub fn separate_req(system_bytes: [u8; 4]) -> Self {
        Self {
            session_id: 0,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::SEPARATE_REQ,
            system_bytes,
            message_type: HsmsMessageType::Separate,
            payload: Vec::new(),
        }
    }

    pub fn reject_req(s_type: u8, reason: u8, system_bytes: [u8; 4]) -> Self {
        let mut payload = vec![0u8; 2];
        payload[0] = s_type;
        payload[1] = reason;
        Self {
            session_id: 0,
            stream: 0,
            function: 0,
            p_type: 0,
            s_type: Self::REJECT_REQ,
            system_bytes,
            message_type: HsmsMessageType::Reject,
            payload,
        }
    }

    pub fn system_bytes_hex(&self) -> String {
        format!(
            "{:02X}{:02X}{:02X}{:02X}",
            self.system_bytes[0], self.system_bytes[1], self.system_bytes[2], self.system_bytes[3]
        )
    }

    pub fn is_reply(&self) -> bool {
        self.function & 0x01 == 1 && self.s_type % 2 == 0
    }

    pub fn is_request(&self) -> bool {
        !self.is_reply()
    }

    pub fn encode(&self) -> Vec<u8> {
        let total_len = (Self::HEADER_LEN + self.payload.len()) as u32;
        let mut buf = Vec::with_capacity(4 + Self::HEADER_LEN + self.payload.len());

        buf.extend_from_slice(&total_len.to_be_bytes());

        buf.extend_from_slice(&self.session_id.to_be_bytes());

        if self.s_type > 0 {
            buf.push(0);
            buf.push(0);
        } else {
            buf.push(self.stream);
            buf.push(self.function);
        }

        buf.push(self.p_type);
        buf.push(self.s_type);

        buf.extend_from_slice(&self.system_bytes);

        buf.extend_from_slice(&self.payload);

        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self, HsmsFrameError> {
        if data.len() < 4 {
            return Err(HsmsFrameError::HeaderTooShort(data.len()));
        }

        let msg_len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
        if data.len() < msg_len + 4 {
            return Err(HsmsFrameError::IncompleteMessage {
                expected: msg_len + 4,
                actual: data.len(),
            });
        }

        let frame_data = &data[4..4 + msg_len];

        if frame_data.len() < Self::HEADER_LEN {
            return Err(HsmsFrameError::HeaderTooShort(frame_data.len()));
        }

        let session_id = u16::from_be_bytes([frame_data[0], frame_data[1]]);
        let stream = frame_data[2];
        let function = frame_data[3];
        let p_type = frame_data[4];
        let s_type_val = frame_data[5];
        let system_bytes = [frame_data[6], frame_data[7], frame_data[8], frame_data[9]];

        let payload = frame_data[Self::HEADER_LEN..].to_vec();

        let message_type = if s_type_val > 0 {
            match s_type_val {
                1 => HsmsMessageType::SelectReq,
                2 => HsmsMessageType::SelectRsp,
                3 => HsmsMessageType::DeselectReq,
                4 => HsmsMessageType::DeselectRsp,
                5 => HsmsMessageType::LinktestReq,
                6 => HsmsMessageType::LinktestRsp,
                7 => HsmsMessageType::Reject,
                9 => HsmsMessageType::Separate,
                _ => HsmsMessageType::Data,
            }
        } else {
            HsmsMessageType::Data
        };

        Ok(Self {
            session_id,
            stream,
            function,
            p_type,
            s_type: s_type_val,
            system_bytes,
            message_type,
            payload,
        })
    }

    pub fn total_encoded_len(&self) -> usize {
        4 + Self::HEADER_LEN + self.payload.len()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum HsmsFrameError {
    #[error("header too short: {0} bytes")]
    HeaderTooShort(usize),
    #[error("incomplete message: expected {expected}, got {actual}")]
    IncompleteMessage { expected: usize, actual: usize },
    #[error("invalid s_type: {0}")]
    InvalidSType(u8),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectReason {
    Accepted = 0,
    CommunicationAlreadyActive = 1,
    EntityNotRecognized = 3,
    NotReady = 4,
    AlreadyUsed = 5,
}

impl SelectReason {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => SelectReason::Accepted,
            1 => SelectReason::CommunicationAlreadyActive,
            3 => SelectReason::EntityNotRecognized,
            4 => SelectReason::NotReady,
            5 => SelectReason::AlreadyUsed,
            _ => SelectReason::NotReady,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RejectReason {
    UnrecognizedSType = 1,
    UnrecognizedPType = 2,
    EntityNotRecognized = 3,
    NotReady = 4,
    TransactionTimerOverflow = 6,
    LengthError = 7,
}

impl RejectReason {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => RejectReason::UnrecognizedSType,
            2 => RejectReason::UnrecognizedPType,
            3 => RejectReason::EntityNotRecognized,
            4 => RejectReason::NotReady,
            6 => RejectReason::TransactionTimerOverflow,
            7 => RejectReason::LengthError,
            _ => RejectReason::UnrecognizedSType,
        }
    }
}
