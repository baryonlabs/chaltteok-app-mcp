//! 찰떡AI MCP 작업 지휘자
//!
//! 외부 AI 에이전트 (OpenAI Codex CLI, Anthropic Claude CLI) 와 호스트 앱의
//! 내부 액션 (UI 전환, 지식맵 노드 추가, 산출물 후보 표시) 을 한 안전한 실행 계획
//! (`Plan`) 으로 정규화합니다.
//!
//! # 설계 원칙
//!
//! 1. **안전 모드 first** — 외부 CLI 의 임의 명령 실행은 하지 않음. 호스트 앱의
//!    정의된 액션 어휘 (UI 전환, 그래프 갱신 등) 만 계획에 포함.
//! 2. **의존성 분리** — 호스트 앱의 저장소·로그를 직접 만지지 않고
//!    [`NodeStore`] · [`AuditLogger`] trait 를 통해서만 상호작용.
//! 3. **pure 라우팅** — 에이전트 선택·액션 매핑은 부수효과 없는 함수
//!    ([`choose_agent`], [`output_actions`], [`ui_actions`]).
//!
//! # 사용 예
//!
//! ```no_run
//! use chaltteok_app_mcp::{Conductor, Plan, RunOptions, NodeStore, AuditLogger};
//! use serde_json::Value;
//! use anyhow::Result;
//!
//! struct MyStore;
//! impl NodeStore for MyStore {
//!     fn list_nodes(&self) -> Vec<Value> { vec![] }
//!     fn insert_node(&self, _row: Value) -> Result<Value> { Ok(Value::Null) }
//!     fn list_edges(&self) -> Vec<Value> { vec![] }
//!     fn insert_edge(&self, _row: Value) -> Result<Value> { Ok(Value::Null) }
//! }
//!
//! struct MyLogger;
//! impl AuditLogger for MyLogger {
//!     fn audit(&self, _action: &str, _target: &str, _detail: String) {}
//! }
//!
//! let conductor = Conductor::new(Box::new(MyStore), Box::new(MyLogger));
//! let plan: Plan = conductor.run("견적 PDF 다국어로 만들고 회신문 정리", RunOptions::default())?;
//! println!("{}", serde_json::to_string_pretty(&plan)?);
//! # Ok::<(), anyhow::Error>(())
//! ```

mod actions;
mod agent;
mod conductor;
mod traits;

pub use actions::{output_actions, ui_actions};
pub use agent::{check_status, choose_agent, AgentStatus, ConnectorInfo, McpStatus};
pub use conductor::{Conductor, Plan, RunOptions};
pub use traits::{AuditLogger, NodeStore};

/// 라이브러리 버전 (Cargo.toml 과 동기)
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
