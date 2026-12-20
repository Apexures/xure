use serde::{Deserialize, Serialize};
use std::fs;
use std::time::{Instant, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Thinking,
    Editing,
    ApprovalNeeded,
    Done,
    Error,
}

impl Default for AgentState {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentStatus {
    pub source: String,
    pub state: AgentState,
    pub title: String,
    pub detail: String,
    pub request_id: String,
}

impl Default for AgentStatus {
    fn default() -> Self {
        Self {
            source: "local-agent".into(),
            state: AgentState::Idle,
            title: String::new(),
            detail: String::new(),
            request_id: String::new(),
        }
    }
}

const MAX_STATUS_BYTES: u64 = 64 * 1024;

/// `#23` Parses local AI coding agent status JSON defensively (`<= 64 KB`, zero network).
pub fn parse_agent_status_json(raw: &str) -> Option<AgentStatus> {
    if raw.len() as u64 > MAX_STATUS_BYTES {
        return None;
    }
    let mut st: AgentStatus = serde_json::from_str(raw).ok()?;
    st.title = st.title.chars().take(80).collect();
    st.detail = st.detail.chars().take(160).collect();
    st.source = st.source.chars().take(32).collect();
    st.request_id = st.request_id.chars().take(64).collect();
    Some(st)
}

/// Polls `%LOCALAPPDATA%\Xure\agent-status.json` only when file mtime changed.
pub struct AgentBridge {
    last_mtime: Option<SystemTime>,
    pub current: AgentStatus,
    pub last_active_at: Option<Instant>,
    pub last_request_id: String,
}

impl AgentBridge {
    pub fn new() -> Self {
        Self {
            last_mtime: None,
            current: AgentStatus::default(),
            last_active_at: None,
            last_request_id: String::new(),
        }
    }

    /// Returns `Some(status)` if a new event arrived, or resets to Idle after `timeout_secs`.
    pub fn poll(&mut self, enabled: bool, timeout_secs: u32) -> Option<AgentStatus> {
        if !enabled {
            self.current = AgentStatus::default();
            self.last_active_at = None;
            return None;
        }
        if let Some(t) = self.last_active_at {
            if self.current.state != AgentState::Idle
                && t.elapsed().as_secs() >= timeout_secs as u64
            {
                self.current = AgentStatus::default();
                self.last_active_at = None;
            }
        }
        let path = crate::config::data_dir().join("agent-status.json");
        let meta = fs::metadata(&path).ok()?;
        if meta.len() > MAX_STATUS_BYTES {
            return None;
        }
        let mtime = meta.modified().ok()?;
        if self.last_mtime == Some(mtime) {
            return None;
        }
        self.last_mtime = Some(mtime);
        let raw = fs::read_to_string(&path).ok()?;
        let st = parse_agent_status_json(&raw)?;
        self.current = st.clone();
        self.last_active_at = if st.state == AgentState::Idle { None } else { Some(Instant::now()) };
        if !st.request_id.is_empty() {
            self.last_request_id = st.request_id.clone();
        }
        Some(st)
    }

    pub fn write_decision(&mut self, approved: bool) {
        let req = self.last_request_id.clone();
        let path = crate::config::data_dir().join("agent-decision.json");
        let payload = serde_json::json!({
            "request_id": req,
            "approved": approved,
        });
        if let Ok(s) = serde_json::to_string(&payload) {
            let _ = fs::write(path, s);
        }
        self.current.state = if approved { AgentState::Thinking } else { AgentState::Idle };
        self.last_active_at = if approved { Some(Instant::now()) } else { None };
    }

    pub fn simulate_approval(&mut self) -> AgentStatus {
        let st = AgentStatus {
            source: "claude-code".into(),
            state: AgentState::ApprovalNeeded,
            title: "Run cargo test?".into(),
            detail: "Simulated local approval request".into(),
            request_id: "sim-1".into(),
        };
        self.current = st.clone();
        self.last_active_at = Some(Instant::now());
        self.last_request_id = st.request_id.clone();
        st
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_and_rejects_oversized_agent_json() {
        let ok = parse_agent_status_json(r#"{"source":"claude","state":"approval_needed","title":"Edit file","detail":"src/main.rs","request_id":"r1"}"#).unwrap();
        assert_eq!(ok.state, AgentState::ApprovalNeeded);
        assert_eq!(ok.request_id, "r1");
        assert!(parse_agent_status_json("invalid json").is_none());
        let big = "a".repeat((MAX_STATUS_BYTES + 10) as usize);
        assert!(parse_agent_status_json(&big).is_none());
    }
}
