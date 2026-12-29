use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Mode {
    Cloud,
    HybridLan,
}

// Contexto interno. Nunca se recibe desde la WebView.
#[derive(PartialEq, Eq)]
pub struct Scope {
    pub tenant: String,
    pub establishment: String,
}

pub struct Assignment {
    pub scope: Scope,
    pub mode: Mode,
    pub lan_base: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum DesktopStatus {
    Pending { mode: (), establishment: () },
    Ready { mode: Mode, establishment: String },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GovernanceError {
    InvalidScope,
    InvalidDestination,
}
