use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsmsState {
    NotConnected,
    TcpConnected,
    Selecting,
    Selected,
    Disconnecting,
}

impl fmt::Display for HsmsState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HsmsState::NotConnected => write!(f, "NOT_CONNECTED"),
            HsmsState::TcpConnected => write!(f, "TCP_CONNECTED"),
            HsmsState::Selecting => write!(f, "SELECTING"),
            HsmsState::Selected => write!(f, "SELECTED"),
            HsmsState::Disconnecting => write!(f, "DISCONNECTING"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeoutEvent {
    T3Expired,
    T5Expired,
    T6Expired,
    T7Expired,
    T8Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateTransition {
    TcpConnectOk,
    TcpConnectFail,
    SelectSent,
    SelectAccepted,
    SelectRejected,
    SelectTimeout,
    SeparateReceived,
    SeparateSent,
    T7Timeout,
    DisconnectInitiated,
    DisconnectComplete,
    ConnectionLost,
    LinktestOk,
    LinktestTimeout,
}

impl HsmsState {
    pub fn transition(self, event: StateTransition) -> Result<HsmsState, StateMachineError> {
        match (self, event) {
            (HsmsState::NotConnected, StateTransition::TcpConnectOk) => Ok(HsmsState::TcpConnected),
            (HsmsState::NotConnected, StateTransition::TcpConnectFail) => Ok(HsmsState::NotConnected),

            (HsmsState::TcpConnected, StateTransition::SelectSent) => Ok(HsmsState::Selecting),
            (HsmsState::TcpConnected, StateTransition::T7Timeout) => Ok(HsmsState::NotConnected),
            (HsmsState::TcpConnected, StateTransition::SeparateReceived) => Ok(HsmsState::NotConnected),
            (HsmsState::TcpConnected, StateTransition::DisconnectInitiated) => Ok(HsmsState::Disconnecting),

            (HsmsState::Selecting, StateTransition::SelectAccepted) => Ok(HsmsState::Selected),
            (HsmsState::Selecting, StateTransition::SelectRejected) => Ok(HsmsState::NotConnected),
            (HsmsState::Selecting, StateTransition::SelectTimeout) => Ok(HsmsState::NotConnected),
            (HsmsState::Selecting, StateTransition::SeparateReceived) => Ok(HsmsState::NotConnected),
            (HsmsState::Selecting, StateTransition::ConnectionLost) => Ok(HsmsState::NotConnected),

            (HsmsState::Selected, StateTransition::SeparateReceived) => Ok(HsmsState::NotConnected),
            (HsmsState::Selected, StateTransition::SeparateSent) => Ok(HsmsState::NotConnected),
            (HsmsState::Selected, StateTransition::DisconnectInitiated) => Ok(HsmsState::Disconnecting),
            (HsmsState::Selected, StateTransition::ConnectionLost) => Ok(HsmsState::NotConnected),
            (HsmsState::Selected, StateTransition::LinktestTimeout) => Ok(HsmsState::NotConnected),

            (HsmsState::Disconnecting, StateTransition::DisconnectComplete) => Ok(HsmsState::NotConnected),
            (HsmsState::Disconnecting, StateTransition::ConnectionLost) => Ok(HsmsState::NotConnected),

            _ => Err(StateMachineError::InvalidTransition { from: self, event }),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StateMachineError {
    #[error("invalid transition from {from} on event {event:?}")]
    InvalidTransition {
        from: HsmsState,
        event: StateTransition,
    },
}

#[derive(Debug)]
pub struct HsmsStateMachine {
    state: HsmsState,
}

impl HsmsStateMachine {
    pub fn new() -> Self {
        Self {
            state: HsmsState::NotConnected,
        }
    }

    pub fn current_state(&self) -> HsmsState {
        self.state
    }

    pub fn transition(&mut self, event: StateTransition) -> Result<HsmsState, StateMachineError> {
        let new_state = self.state.transition(event)?;
        self.state = new_state;
        Ok(new_state)
    }

    pub fn is_selected(&self) -> bool {
        self.state == HsmsState::Selected
    }

    pub fn is_connected(&self) -> bool {
        matches!(self.state, HsmsState::TcpConnected | HsmsState::Selecting | HsmsState::Selected)
    }
}

impl Default for HsmsStateMachine {
    fn default() -> Self {
        Self::new()
    }
}
