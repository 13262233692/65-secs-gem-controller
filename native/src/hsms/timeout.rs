use std::time::Duration;

#[derive(Debug, Clone)]
pub struct HsmsTimeoutConfig {
    pub t3: Duration,
    pub t5: Duration,
    pub t6: Duration,
    pub t7: Duration,
    pub t8: Duration,
    pub linktest_interval: Duration,
}

impl Default for HsmsTimeoutConfig {
    fn default() -> Self {
        Self {
            t3: Duration::from_secs(45),
            t5: Duration::from_secs(10),
            t6: Duration::from_secs(5),
            t7: Duration::from_secs(10),
            t8: Duration::from_secs(60),
            linktest_interval: Duration::from_secs(30),
        }
    }
}

impl HsmsTimeoutConfig {
    pub fn from_ms(t3: u32, t5: u32, t6: u32, t7: u32, t8: u32, linktest: u32) -> Self {
        Self {
            t3: Duration::from_millis(t3 as u64),
            t5: Duration::from_millis(t5 as u64),
            t6: Duration::from_millis(t6 as u64),
            t7: Duration::from_millis(t7 as u64),
            t8: Duration::from_millis(t8 as u64),
            linktest_interval: Duration::from_millis(linktest as u64),
        }
    }
}

#[derive(Debug, Clone)]
pub enum TimeoutKind {
    T3,
    T5,
    T6,
    T7,
    T8,
}

impl TimeoutKind {
    pub fn duration(&self, config: &HsmsTimeoutConfig) -> Duration {
        match self {
            TimeoutKind::T3 => config.t3,
            TimeoutKind::T5 => config.t5,
            TimeoutKind::T6 => config.t6,
            TimeoutKind::T7 => config.t7,
            TimeoutKind::T8 => config.t8,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            TimeoutKind::T3 => "T3",
            TimeoutKind::T5 => "T5",
            TimeoutKind::T6 => "T6",
            TimeoutKind::T7 => "T7",
            TimeoutKind::T8 => "T8",
        }
    }
}

#[derive(Debug)]
pub struct PendingTransaction {
    pub system_bytes: [u8; 4],
    pub timeout_kind: TimeoutKind,
    pub deadline: tokio::time::Instant,
}

impl PendingTransaction {
    pub fn new(system_bytes: [u8; 4], timeout_kind: TimeoutKind, config: &HsmsTimeoutConfig) -> Self {
        let duration = timeout_kind.duration(config);
        Self {
            system_bytes,
            timeout_kind,
            deadline: tokio::time::Instant::now() + duration,
        }
    }

    pub fn is_expired(&self) -> bool {
        tokio::time::Instant::now() > self.deadline
    }

    pub fn remaining(&self) -> Duration {
        self.deadline.saturating_duration_since(tokio::time::Instant::now())
    }
}
