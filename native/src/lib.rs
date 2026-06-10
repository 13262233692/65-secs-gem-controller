#![deny(clippy::all)]

mod hsms;
mod secs2;

use napi::bindgen_prelude::*;
use napi_derive::napi;

use hsms::HsmsConnection;
use secs2::{Secs2Decoder, Secs2Encoder};

#[napi(object)]
pub struct HsmsConfig {
    pub host: String,
    pub port: u16,
    pub device_id: u16,
    pub t3_timeout_ms: u32,
    pub t5_timeout_ms: u32,
    pub t6_timeout_ms: u32,
    pub t7_timeout_ms: u32,
    pub t8_timeout_ms: u32,
    pub linktest_interval_ms: u32,
}

impl Default for HsmsConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5000,
            device_id: 0,
            t3_timeout_ms: 45000,
            t5_timeout_ms: 10000,
            t6_timeout_ms: 5000,
            t7_timeout_ms: 10000,
            t8_timeout_ms: 60000,
            linktest_interval_ms: 30000,
        }
    }
}

#[napi(object)]
pub struct ConnectionStatus {
    pub state: String,
    pub session_id: u16,
    pub peer_ip: String,
    pub peer_port: u16,
    pub connected_since: Option<String>,
    pub last_linktest: Option<String>,
    pub messages_sent: u32,
    pub messages_received: u32,
}

#[napi(object)]
pub struct HsmsMessage {
    pub stream: u8,
    pub function: u8,
    pub p_type: u8,
    pub s_type: u8,
    pub direction: String,
    pub system_bytes: String,
    pub timestamp: String,
    pub payload_hex: String,
    pub decoded: Option<Secs2Node>,
}

#[napi(object)]
pub struct Secs2Node {
    pub format: String,
    pub format_code: u8,
    pub value: Option<String>,
    pub children: Option<Vec<Secs2Node>>,
    pub raw_hex: String,
    pub byte_length: u32,
}

#[napi]
pub struct HsmsClient {
    conn: HsmsConnection,
}

#[napi]
impl HsmsClient {
    #[napi(constructor)]
    pub fn new(config: HsmsConfig) -> Self {
        Self {
            conn: HsmsConnection::new(config),
        }
    }

    #[napi]
    pub async fn connect(&self) -> Result<ConnectionStatus> {
        self.conn.connect().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn disconnect(&self) -> Result<()> {
        self.conn.disconnect().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn get_status(&self) -> Result<ConnectionStatus> {
        self.conn.get_status().map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_message(&self, stream: u8, function: u8, payload: Buffer) -> Result<HsmsMessage> {
        self.conn.send_message(stream, function, payload.to_vec())
            .await
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_select(&self) -> Result<HsmsMessage> {
        self.conn.send_select().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_linktest(&self) -> Result<HsmsMessage> {
        self.conn.send_linktest().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_s1f1(&self) -> Result<HsmsMessage> {
        self.conn.send_s1f1().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_s1f13(&self) -> Result<HsmsMessage> {
        self.conn.send_s1f13().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_s1f17(&self) -> Result<HsmsMessage> {
        self.conn.send_s1f17().await.map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn decode_secs2(&self, data: Buffer) -> Result<Secs2Node> {
        Secs2Decoder::decode(&data).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn encode_secs2(&self, node: Secs2Node) -> Result<Buffer> {
        Secs2Encoder::encode(&node)
            .map(|v| Buffer::from(v))
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn build_and_encode(&self, stream: u8, function: u8, node: Secs2Node) -> Result<BuildResult> {
        let payload = Secs2Encoder::encode(&node)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(BuildResult {
            stream,
            function,
            payload: Buffer::from(payload),
        })
    }

    #[napi]
    pub async fn send_s2f41(&self, node: Secs2Node) -> Result<HsmsMessage> {
        let payload = Secs2Encoder::encode(&node)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        self.conn.send_message(2, 41, payload)
            .await
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub async fn send_s7f3(&self, node: Secs2Node) -> Result<HsmsMessage> {
        let payload = Secs2Encoder::encode(&node)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        self.conn.send_message(7, 3, payload)
            .await
            .map_err(|e| Error::from_reason(e.to_string()))
    }
}

#[napi(object)]
pub struct BuildResult {
    pub stream: u8,
    pub function: u8,
    pub payload: Buffer,
}
