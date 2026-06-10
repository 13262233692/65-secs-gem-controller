use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, Mutex};

use super::frame::{HsmsFrame, HsmsMessageType};
use super::state_machine::{HsmsStateMachine, StateTransition};
use super::timeout::HsmsTimeoutConfig;

use crate::{ConnectionStatus, HsmsConfig, HsmsMessage};
use crate::secs2::Secs2Decoder;

struct HsmsInner {
    state_machine: HsmsStateMachine,
    stream: Option<TcpStream>,
    session_id: u16,
    device_id: u16,
    host: String,
    port: u16,
    timeout_config: HsmsTimeoutConfig,
    pending_transactions: Vec<super::timeout::PendingTransaction>,
    system_bytes_counter: u32,
    messages_sent: u32,
    messages_received: u32,
    connected_since: Option<String>,
    last_linktest: Option<String>,
    reply_channels: std::collections::HashMap<[u8; 4], oneshot::Sender<HsmsFrame>>,
    event_tx: Option<mpsc::UnboundedSender<HsmsMessage>>,
}

impl std::fmt::Debug for HsmsInner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HsmsInner")
            .field("state", &self.state_machine.current_state())
            .field("session_id", &self.session_id)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("messages_sent", &self.messages_sent)
            .field("messages_received", &self.messages_received)
            .finish()
    }
}

pub struct HsmsConnection {
    inner: Arc<Mutex<HsmsInner>>,
    timeout_config: HsmsTimeoutConfig,
}

impl HsmsConnection {
    pub fn new(config: HsmsConfig) -> Self {
        let timeout_config = HsmsTimeoutConfig::from_ms(
            config.t3_timeout_ms,
            config.t5_timeout_ms,
            config.t6_timeout_ms,
            config.t7_timeout_ms,
            config.t8_timeout_ms,
            config.linktest_interval_ms,
        );

        let inner = HsmsInner {
            state_machine: HsmsStateMachine::new(),
            stream: None,
            session_id: 0,
            device_id: config.device_id,
            host: config.host,
            port: config.port,
            timeout_config: timeout_config.clone(),
            pending_transactions: Vec::new(),
            system_bytes_counter: 0,
            messages_sent: 0,
            messages_received: 0,
            connected_since: None,
            last_linktest: None,
            reply_channels: std::collections::HashMap::new(),
            event_tx: None,
        };

        Self {
            inner: Arc::new(Mutex::new(inner)),
            timeout_config,
        }
    }

    fn next_system_bytes(inner: &mut HsmsInner) -> [u8; 4] {
        inner.system_bytes_counter = inner.system_bytes_counter.wrapping_add(1);
        let counter = inner.system_bytes_counter;
        [
            ((counter >> 24) & 0xFF) as u8,
            ((counter >> 16) & 0xFF) as u8,
            ((counter >> 8) & 0xFF) as u8,
            (counter & 0xFF) as u8,
        ]
    }

    fn now_iso() -> String {
        let now = std::time::SystemTime::now();
        let duration = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let secs = duration.as_secs();
        format!("{}", secs)
    }

    pub async fn connect(&self) -> Result<ConnectionStatus, Box<dyn std::error::Error + Send + Sync>> {
        let mut inner = self.inner.lock().await;

        if inner.state_machine.is_connected() {
            return Err("Already connected".into());
        }

        let stream = TcpStream::connect((&*inner.host, inner.port)).await?;
        stream.set_nodelay(true)?;

        inner.stream = Some(stream);
        inner.state_machine.transition(StateTransition::TcpConnectOk)?;
        inner.connected_since = Some(Self::now_iso());
        inner.session_id = inner.device_id;

        let system_bytes = Self::next_system_bytes(&mut inner);
        let select_frame = HsmsFrame::select_req(inner.session_id, system_bytes);

        {
            let stream = inner.stream.as_mut().ok_or("No stream")?;
            let data = select_frame.encode();
            stream.write_all(&data).await?;
        }

        inner.state_machine.transition(StateTransition::SelectSent)?;
        inner.messages_sent += 1;

        let t7_timeout = inner.timeout_config.t7;
        let select_system_bytes = system_bytes;
        let inner_arc = self.inner.clone();

        let (reply_tx, reply_rx) = oneshot::channel();
        inner.reply_channels.insert(select_system_bytes, reply_tx);

        tokio::spawn(async move {
            let read_stream = {
                let mut inner = inner_arc.lock().await;
                inner.stream.take()
            };

            if let Some(mut stream) = read_stream {
                let mut buf = Vec::with_capacity(4096);
                let mut read_buf = [0u8; 4096];
                loop {
                    let timeout = tokio::time::timeout(
                        t7_timeout,
                        stream.read(&mut read_buf)
                    );

                    match timeout.await {
                        Ok(Ok(0)) => {
                            let mut inner = inner_arc.lock().await;
                            let _ = inner.state_machine.transition(StateTransition::ConnectionLost);
                            break;
                        }
                        Ok(Ok(n)) => {
                            buf.extend_from_slice(&read_buf[..n]);
                            let mut inner = inner_arc.lock().await;
                            inner.messages_received += 1;

                            while buf.len() >= 4 {
                                let msg_len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
                                if buf.len() < msg_len + 4 {
                                    break;
                                }

                                if let Ok(frame) = HsmsFrame::decode(&buf[..msg_len + 4]) {
                                    let sys_bytes = frame.system_bytes;

                                    if frame.message_type == HsmsMessageType::SelectRsp {
                                        let mut inner = inner_arc.lock().await;
                                        let _ = inner.state_machine.transition(StateTransition::SelectAccepted);
                                        if let Some(tx) = inner.reply_channels.remove(&sys_bytes) {
                                            let _ = tx.send(frame);
                                        }
                                    } else if frame.message_type == HsmsMessageType::Separate {
                                        let mut inner = inner_arc.lock().await;
                                        let _ = inner.state_machine.transition(StateTransition::SeparateReceived);
                                        break;
                                    } else if frame.message_type == HsmsMessageType::LinktestReq {
                                        let rsp = HsmsFrame::linktest_rsp(frame.system_bytes);
                                        let data = rsp.encode();
                                        let mut inner = inner_arc.lock().await;
                                        if let Some(ref mut s) = inner.stream {
                                            let _ = s.write_all(&data).await;
                                        }
                                        inner.messages_sent += 1;
                                    } else if frame.is_reply() {
                                        let mut inner = inner_arc.lock().await;
                                        if let Some(tx) = inner.reply_channels.remove(&sys_bytes) {
                                            let _ = tx.send(frame);
                                        }
                                    } else {
                                        if let Some(ref tx) = inner.event_tx {
                                            let msg = Self::frame_to_hsms_message(&frame, "RECV");
                                            let _ = tx.send(msg);
                                        }
                                    }
                                }

                                buf.drain(..msg_len + 4);
                            }

                            {
                                let mut inner = inner_arc.lock().await;
                                inner.stream = Some(stream);
                                stream = inner.stream.take().unwrap();
                            }
                        }
                        Ok(Err(_)) => {
                            let mut inner = inner_arc.lock().await;
                            let _ = inner.state_machine.transition(StateTransition::ConnectionLost);
                            break;
                        }
                        Err(_) => {
                            let mut inner = inner_arc.lock().await;
                            let _ = inner.state_machine.transition(StateTransition::T7Timeout);
                            break;
                        }
                    }
                }
            }
        });

        drop(inner);

        match tokio::time::timeout(t7_timeout, reply_rx).await {
            Ok(Ok(_frame)) => {
                let inner = self.inner.lock().await;
                Ok(Self::build_status(&inner))
            }
            _ => {
                let mut inner = self.inner.lock().await;
                let _ = inner.state_machine.transition(StateTransition::SelectTimeout);
                Err("Select timeout (T7)".into())
            }
        }
    }

    pub async fn disconnect(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut inner = self.inner.lock().await;

        if !inner.state_machine.is_connected() {
            return Ok(());
        }

        let system_bytes = Self::next_system_bytes(&mut inner);
        let separate = HsmsFrame::separate_req(system_bytes);

        if let Some(ref mut stream) = inner.stream {
            let data = separate.encode();
            stream.write_all(&data).await?;
            let _ = stream.shutdown().await;
        }

        inner.state_machine.transition(StateTransition::SeparateSent)?;
        inner.stream = None;
        inner.connected_since = None;

        Ok(())
    }

    pub fn get_status(&self) -> Result<ConnectionStatus, Box<dyn std::error::Error + Send + Sync>> {
        let inner = self.inner.try_lock();
        match inner {
            Ok(guard) => Ok(Self::build_status(&guard)),
            Err(_) => Err("Lock contention".into()),
        }
    }

    pub async fn send_message(
        &self,
        stream: u8,
        function: u8,
        payload: Vec<u8>,
    ) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut inner = self.inner.lock().await;

        if !inner.state_machine.is_selected() {
            return Err("Not in SELECTED state".into());
        }

        let system_bytes = Self::next_system_bytes(&mut inner);
        let frame = HsmsFrame::data_msg(inner.session_id, stream, function, system_bytes, payload);

        if let Some(ref mut tcp_stream) = inner.stream {
            let data = frame.encode();
            tcp_stream.write_all(&data).await?;
            inner.messages_sent += 1;
        }

        let is_reply_expected = function & 0x01 == 0;
        if is_reply_expected {
            let (reply_tx, reply_rx) = oneshot::channel();
            inner.reply_channels.insert(system_bytes, reply_tx);
            drop(inner);

            let t3 = self.timeout_config.t3;
            match tokio::time::timeout(t3, reply_rx).await {
                Ok(Ok(reply_frame)) => {
                    let mut inner = self.inner.lock().await;
                    inner.messages_received += 1;
                    Ok(Self::frame_to_hsms_message(&reply_frame, "RECV"))
                }
                _ => Err("T3 timeout: reply not received".into()),
            }
        } else {
            Ok(Self::frame_to_hsms_message(&frame, "SEND"))
        }
    }

    pub async fn send_select(&self) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut inner = self.inner.lock().await;

        if !inner.state_machine.is_connected() {
            return Err("Not connected".into());
        }

        let system_bytes = Self::next_system_bytes(&mut inner);
        let frame = HsmsFrame::select_req(inner.session_id, system_bytes);

        if let Some(ref mut stream) = inner.stream {
            let data = frame.encode();
            stream.write_all(&data).await?;
            inner.messages_sent += 1;
        }

        Ok(Self::frame_to_hsms_message(&frame, "SEND"))
    }

    pub async fn send_linktest(&self) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut inner = self.inner.lock().await;

        let system_bytes = Self::next_system_bytes(&mut inner);
        let frame = HsmsFrame::linktest_req(system_bytes);

        if let Some(ref mut stream) = inner.stream {
            let data = frame.encode();
            stream.write_all(&data).await?;
            inner.messages_sent += 1;
        }

        inner.last_linktest = Some(Self::now_iso());
        Ok(Self::frame_to_hsms_message(&frame, "SEND"))
    }

    pub async fn send_s1f1(&self) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.send_message(1, 1, Vec::new()).await
    }

    pub async fn send_s1f13(&self) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.send_message(1, 13, Vec::new()).await
    }

    pub async fn send_s1f17(&self) -> Result<HsmsMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.send_message(1, 17, Vec::new()).await
    }

    fn frame_to_hsms_message(frame: &HsmsFrame, direction: &str) -> HsmsMessage {
        let decoded = if !frame.payload.is_empty() && frame.s_type == 0 {
            match Secs2Decoder::decode(&frame.payload) {
                Ok(node) => Some(node),
                Err(_) => None,
            }
        } else {
            None
        };

        HsmsMessage {
            stream: frame.stream,
            function: frame.function,
            p_type: frame.p_type,
            s_type: frame.s_type,
            direction: direction.to_string(),
            system_bytes: frame.system_bytes_hex(),
            timestamp: Self::now_iso(),
            payload_hex: frame.payload.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(""),
            decoded,
        }
    }

    fn build_status(inner: &HsmsInner) -> ConnectionStatus {
        ConnectionStatus {
            state: inner.state_machine.current_state().to_string(),
            session_id: inner.session_id,
            peer_ip: inner.host.clone(),
            peer_port: inner.port,
            connected_since: inner.connected_since.clone(),
            last_linktest: inner.last_linktest.clone(),
            messages_sent: inner.messages_sent,
            messages_received: inner.messages_received,
        }
    }
}
