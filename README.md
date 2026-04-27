# chaltteok-app-mcp

> 찰떡AI MCP 작업 지휘자 — 외부 AI 에이전트 (OpenAI Codex / Anthropic Claude) 와 호스트 앱의 내부 액션을 한 안전한 실행 계획으로 정규화.

[![crates.io](https://img.shields.io/badge/crate-chaltteok--app--mcp-blue)](https://crates.io/crates/chaltteok-app-mcp) (배포 예정)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

## 무엇인가

찰떡AI 의 [`tauri-app/src-tauri/src/mcp.rs`](https://github.com/baryonlabs/win-ai-app/blob/main/tauri-app/src-tauri/src/mcp.rs) 모듈을 독립 패키지로 분리한 것입니다.
**Rust crate (Cargo) + npm 패키지 동시 배포** — 같은 로직을 두 생태계에서 동일하게 사용 가능.

호스트 앱이 인터페이스 (저장소·로그) 만 구현하면, 사용자 텍스트를 분석해
**외부 AI 에이전트 라우팅 + UI 액션 + 산출물 후보 + 지식맵 노드/엣지 갱신** 을 한 번에 만들어줍니다.

## 한 줄 설치

### npm (Node.js / Tauri renderer / Electron 등)

```bash
npm install github:baryonlabs/chaltteok-app-mcp
```

### Cargo (Rust / Tauri backend)

```bash
cargo add --git https://github.com/baryonlabs/chaltteok-app-mcp
```

특정 버전 고정:
```bash
npm install github:baryonlabs/chaltteok-app-mcp#v0.1.0
cargo add --git https://github.com/baryonlabs/chaltteok-app-mcp --tag v0.1.0
```

**crates.io / npm registry publish 안 함** — git URL 만으로 모든 기능 사용 가능.

## 설계 원칙

1. **안전 모드 first** — 외부 CLI 의 임의 명령 실행 X. 호스트 앱의 정의된 액션 어휘만 계획에 포함.
2. **의존성 분리** — 호스트의 저장소·로그 인터페이스만 의존 (`NodeStore` / `AuditLogger`).
3. **Pure 라우팅** — 에이전트 선택·산출물 매핑은 부수효과 없는 함수 (단위 테스트 가능).

## 외부 에이전트 한 줄 설치

```bash
# Codex + Claude 둘 다
npm install -g @openai/codex @anthropic-ai/claude-code

# Codex 만
npm install -g @openai/codex && codex login

# Claude 만
npm install -g @anthropic-ai/claude-code

# Node.js 가 없으면 (Windows)
winget install OpenJS.NodeJS.LTS
```

## 사용

### 한 줄 설치 (git URL — npm 의 `npm install github:user/repo` 와 동일)

```bash
cargo add --git https://github.com/baryonlabs/chaltteok-app-mcp
```

Cargo.toml 에 자동 추가됩니다. **crates.io publish 불필요** — git URL 만으로 모든 기능 사용 가능.

### 또는 Cargo.toml 에 직접

```toml
[dependencies]
chaltteok-app-mcp = { git = "https://github.com/baryonlabs/chaltteok-app-mcp" }

# 특정 태그 / 커밋 / 브랜치 고정 권장 (재현성)
chaltteok-app-mcp = { git = "https://github.com/baryonlabs/chaltteok-app-mcp", tag = "v0.1.0" }
```

### 2. 호스트 앱이 trait 구현

```rust
use chaltteok_app_mcp::{NodeStore, AuditLogger};
use anyhow::Result;
use serde_json::Value;

struct MyStore { /* JSON 파일·DB 등 */ }
impl NodeStore for MyStore {
    fn list_nodes(&self) -> Vec<Value> { /* ... */ vec![] }
    fn insert_node(&self, row: Value) -> Result<Value> { /* id 채워서 반환 */ Ok(row) }
    fn list_edges(&self) -> Vec<Value> { vec![] }
    fn insert_edge(&self, row: Value) -> Result<Value> { Ok(row) }
}

struct MyLogger;
impl AuditLogger for MyLogger {
    fn audit(&self, action: &str, target: &str, detail: String) {
        eprintln!("[audit] {} {} | {}", action, target, detail);
    }
}
```

### 3. Conductor 생성 + 실행

```rust
use chaltteok_app_mcp::{Conductor, RunOptions, check_status};

// 외부 에이전트 설치 상태 (UI 카드 표시용)
let st = check_status();
println!("{}", serde_json::to_string_pretty(&st).unwrap());

// 작업 지휘
let conductor = Conductor::new(Box::new(MyStore { /*...*/ }), Box::new(MyLogger));
let plan = conductor.run(
    "세림패키지 견적 PDF 다국어로 만들고 회신문 정리",
    RunOptions::default(),
)?;

// plan 사용:
//   plan.agent           — "codex" / "claude"
//   plan.ui_actions      — 탭 전환 / 그래프 갱신 명령
//   plan.output_actions  — 견적/PDF/메일/양식 후보
//   plan.graph_update    — 지식맵 노드·엣지 갱신 결과
//   plan.next_steps      — 사람이 읽기 좋은 다음 단계
```

### 4. 실제로 돌려보기 (인메모리)

```bash
git clone https://github.com/baryonlabs/chaltteok-app-mcp
cd chaltteok-app-mcp
cargo run --example basic
```

## API

### `check_status() -> McpStatus`

Codex / Claude CLI 의 PATH·버전 확인. UI 카드에 그대로 직렬화.

### `Conductor::run(text, opts) -> Plan`

사용자 텍스트 → 실행 계획 (`Plan`).

### `Plan` 필드

| 필드 | 타입 | 의미 |
|---|---|---|
| `agent` | String | "codex" / "claude" |
| `instruction` | String | 정규화된 사용자 텍스트 |
| `ui_actions` | Vec<Value> | `[{type, tab}, {type:"refreshGraph"}, ...]` |
| `output_actions` | Vec<Value> | `[{target, label, tab, intent}, ...]` |
| `graph_update` | GraphUpdate | `{ok, nodes_touched, edges_added}` |
| `next_steps` | Vec<String> | 사람용 한국어 요약 |
| `timestamp` | String | RFC3339 |

### Trait

| Trait | 메서드 | 책임 |
|---|---|---|
| `NodeStore` | `list_nodes`, `insert_node`, `list_edges`, `insert_edge` | 지식맵 데이터 영속 |
| `AuditLogger` | `audit(action, target, detail)` | 감사 로그 (선택, 빈 구현도 가능) |

## 자동 라우팅 규칙 (auto)

| 텍스트 키워드 | → 에이전트 |
|---|---|
| 코드 / 구현 / 수정 / codex | Codex |
| 문서 / 분석 / claude | Claude |
| 매칭 없음 | Codex (기본) |

`preferred_agent: "codex"` 또는 `"claude"` 로 강제 지정 가능.

## 산출물 액션 매핑

| 텍스트 키워드 | → 액션 |
|---|---|
| 견적 / quotation | quotation |
| pdf / 문서 / 산출물 / 출력 | export |
| 메일 / email / 회신 | mail |
| 양식 / 템플릿 / 회사 | company-template |
| 매칭 없음 | workspace |

## 단위 테스트

```bash
cargo test
```

Pure 함수 (라우팅·액션 매핑·키 정규화) 만 테스트. 외부 CLI 호출 (`check_codex` / `check_claude`) 은 환경 의존이라 통합 테스트로.

## 라이선스

[MIT](LICENSE) © 2026 Baryon Labs (Sungwoo Hong)

누구나 fork · 수정 · 재배포 · 상업 사용 가능. 출처 표기만 유지.

## 기여

이슈 · PR 환영합니다: https://github.com/baryonlabs/chaltteok-app-mcp/issues

이 crate 는 **찰떡AI 의 모듈** 에서 분리된 만큼, 실사용 사례 (찰떡AI 자체) 를 항상 first-class citizen 으로 둡니다. 다른 호스트 앱 통합 사례도 환영.

## 관련 프로젝트

- 메인 앱: [baryonlabs/win-ai-app](https://github.com/baryonlabs/win-ai-app) (찰떡AI Tauri/Electron)
- 서버: [baryonlabs/rfq-board-server-win-ai-app](https://github.com/baryonlabs/rfq-board-server-win-ai-app)
- 랜딩: [baryonlabs/jjalttuk-website](https://github.com/baryonlabs/jjalttuk-website)
