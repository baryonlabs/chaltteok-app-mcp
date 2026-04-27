//! 호스트 앱이 구현해야 할 trait — 저장소와 로그를 추상화.
//!
//! 이 crate 는 어떤 데이터베이스도 직접 다루지 않고, 호스트 앱이 주입한
//! [`NodeStore`] / [`AuditLogger`] 구현체를 통해서만 동작합니다.

use anyhow::Result;
use serde_json::Value;

/// 지식 그래프 노드·엣지 저장소.
///
/// 호스트 앱이 자신의 저장 매체 (JSON 파일 / SQLite / 메모리 등) 를 trait
/// 메서드로 노출하면, MCP 모듈이 그것을 통해 노드·엣지를 추가합니다.
///
/// 노드/엣지 형식은 호스트 앱이 자유롭게 정의 (이 crate 는 단지 `Value` 로 패스).
/// 권장 키:
/// - 노드: `{ "id": "...", "label": "...", "kind": "concept|action|...", "createdAt": "...", "updatedAt": "..." }`
/// - 엣지: `{ "id": "...", "sourceId": "...", "targetId": "...", "kind": "related|requires|...", "createdAt": "...", "updatedAt": "..." }`
pub trait NodeStore: Send + Sync {
    /// 모든 노드 조회.
    fn list_nodes(&self) -> Vec<Value>;

    /// 새 노드 삽입. 반환 값은 `id` 가 채워진 row (그 외 필드는 그대로).
    fn insert_node(&self, row: Value) -> Result<Value>;

    /// 모든 엣지 조회.
    fn list_edges(&self) -> Vec<Value>;

    /// 새 엣지 삽입. 반환 값은 `id` 가 채워진 row.
    fn insert_edge(&self, row: Value) -> Result<Value>;
}

/// 감사 로그 인터페이스 (선택).
///
/// MCP 가 수행한 모든 작업 (지휘 명령, 노드 생성, 외부 에이전트 라우팅) 을
/// 호스트 앱의 감사 로그에 기록합니다. 빈 구현으로 두어도 동작.
///
/// # 예시 구현
///
/// ```
/// use chaltteok_app_mcp::AuditLogger;
///
/// struct StdoutLogger;
/// impl AuditLogger for StdoutLogger {
///     fn audit(&self, action: &str, target: &str, detail: String) {
///         eprintln!("[audit] {} {} — {}", action, target, detail);
///     }
/// }
/// ```
pub trait AuditLogger: Send + Sync {
    /// 감사 이벤트 기록.
    ///
    /// - `action`: 동사 (예: "MCP_RUN", "GRAPH_NODE_INSERT")
    /// - `target`: 대상 도메인 (예: "mcp", "graph")
    /// - `detail`: 자유 텍스트 (id·요약 등)
    fn audit(&self, action: &str, target: &str, detail: String);
}
