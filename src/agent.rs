//! 외부 AI 에이전트 (Codex / Claude) 설치 상태 점검 + 사용자 텍스트 라우팅.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::process::Command;

/// 한 에이전트의 설치/버전 정보.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStatus {
    /// CLI 가 PATH 에 있고 `--version` 호출이 성공했는지.
    pub installed: bool,
    /// `--version` 출력 (성공 시).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// 어떤 호출 방식으로 성공했는지 (예: "claude.cmd", "powershell").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// 실패 시 에러 메시지.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl AgentStatus {
    pub fn missing(error: impl Into<String>) -> Self {
        Self {
            installed: false,
            version: None,
            via: None,
            error: Some(error.into()),
        }
    }
}

/// 에이전트 식별·라벨·기능 메타데이터.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorInfo {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub status: AgentStatus,
    pub capabilities: Vec<String>,
}

/// 전체 MCP 상태 (`Conductor::status()` 의 반환).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpStatus {
    pub connectors: Vec<ConnectorInfo>,
    pub safe_mode: bool,
    pub note: String,
}

/// 후보 명령 목록을 차례로 시도해 첫 성공한 것의 버전을 반환.
fn command_version(candidates: &[(&str, &[&str])]) -> AgentStatus {
    let mut last_err = String::new();
    for (cmd, args) in candidates {
        match Command::new(cmd).args(*args).output() {
            Ok(out) if out.status.success() => {
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let version = if stdout.is_empty() { stderr } else { stdout };
                return AgentStatus {
                    installed: true,
                    version: Some(version),
                    via: Some((*cmd).to_string()),
                    error: None,
                };
            }
            Ok(out) => {
                let e = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if !e.is_empty() {
                    last_err = e;
                }
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    AgentStatus::missing(last_err)
}

/// Codex CLI 설치 상태 확인.
///
/// Windows 에서는 `codex` 가 .cmd shim 일 수 있어 여러 경로 시도.
pub fn check_codex() -> AgentStatus {
    if cfg!(windows) {
        command_version(&[
            ("codex", &["--version"]),
            ("codex.cmd", &["--version"]),
            ("cmd", &["/C", "codex --version"]),
            ("powershell", &["-NoProfile", "-Command", "codex --version"]),
        ])
    } else {
        command_version(&[("codex", &["--version"])])
    }
}

/// Claude CLI (Claude Code) 설치 상태 확인.
pub fn check_claude() -> AgentStatus {
    if cfg!(windows) {
        command_version(&[
            ("claude", &["--version"]),
            ("claude.cmd", &["--version"]),
            ("cmd", &["/C", "claude --version"]),
            ("powershell", &["-NoProfile", "-Command", "claude --version"]),
        ])
    } else {
        command_version(&[("claude", &["--version"])])
    }
}

/// 두 에이전트의 종합 상태.
pub fn check_status() -> McpStatus {
    McpStatus {
        connectors: vec![
            ConnectorInfo {
                id: "codex".into(),
                label: "Codex".into(),
                kind: "cli".into(),
                status: check_codex(),
                capabilities: vec![
                    "code".into(),
                    "plan".into(),
                    "app-control".into(),
                    "artifact-adjustment".into(),
                ],
            },
            ConnectorInfo {
                id: "claude".into(),
                label: "Claude".into(),
                kind: "cli".into(),
                status: check_claude(),
                capabilities: vec![
                    "analysis".into(),
                    "document".into(),
                    "plan".into(),
                    "artifact-adjustment".into(),
                ],
            },
        ],
        safe_mode: true,
        note: "1차 구현은 외부 CLI 임의 실행 대신 앱 내부 커맨드와 UI 액션 계획만 수행합니다.".into(),
    }
}

/// 사용자 텍스트를 분석해 적합한 에이전트 선택.
///
/// - `preferred = Some("codex" | "claude")` 면 강제 지정.
/// - `Some("auto")` 또는 `None` 이면 키워드 기반 라우팅:
///   - "코드/구현/수정/codex" → Codex
///   - "문서/분석/claude" → Claude
///   - 그 외 → Codex (기본)
pub fn choose_agent(preferred: Option<&str>, text: &str) -> &'static str {
    match preferred.unwrap_or("auto").to_lowercase().as_str() {
        "codex" => "codex",
        "claude" => "claude",
        _ => {
            let t = text.to_lowercase();
            if t.contains("코드") || t.contains("codex") || t.contains("구현") || t.contains("수정") {
                "codex"
            } else if t.contains("claude") || t.contains("문서") || t.contains("분석") {
                "claude"
            } else {
                "codex"
            }
        }
    }
}

/// (편의) status 결과를 JSON Value 로.
pub fn status_value() -> Value {
    serde_json::to_value(check_status()).unwrap_or(json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_routing_preferred() {
        assert_eq!(choose_agent(Some("codex"), ""), "codex");
        assert_eq!(choose_agent(Some("claude"), ""), "claude");
        assert_eq!(choose_agent(Some("CODEX"), ""), "codex"); // case insensitive
    }

    #[test]
    fn agent_routing_auto_keywords() {
        assert_eq!(choose_agent(None, "코드 수정"), "codex");
        assert_eq!(choose_agent(None, "Codex 로 구현"), "codex");
        assert_eq!(choose_agent(None, "문서 분석 부탁"), "claude");
        assert_eq!(choose_agent(None, "claude 로 정리"), "claude");
    }

    #[test]
    fn agent_routing_default_to_codex() {
        assert_eq!(choose_agent(None, ""), "codex");
        assert_eq!(choose_agent(None, "그냥 일반 작업"), "codex");
    }

    #[test]
    fn missing_status() {
        let s = AgentStatus::missing("not found");
        assert!(!s.installed);
        assert_eq!(s.error.unwrap(), "not found");
    }
}
