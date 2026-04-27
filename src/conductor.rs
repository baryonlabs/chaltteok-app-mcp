//! 작업 지휘자 — `Conductor::run` 으로 사용자 텍스트 → `Plan` 변환.

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::actions::{key_for, output_actions, ui_actions};
use crate::agent::choose_agent;
use crate::traits::{AuditLogger, NodeStore};

/// 사용자가 `run()` 에 넘기는 옵션.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunOptions {
    /// "codex" | "claude" | "auto"
    #[serde(default = "default_auto")]
    pub preferred_agent: String,
    /// 지식맵 확장 (관련 노드/엣지 자동 추가) 여부.
    #[serde(default = "yes")]
    pub expand_graph: bool,
    /// 산출물 후보 (견적/PDF/메일) 표시 여부.
    #[serde(default = "yes")]
    pub adjust_outputs: bool,
}

fn default_auto() -> String { "auto".into() }
fn yes() -> bool { true }

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            preferred_agent: "auto".into(),
            expand_graph: true,
            adjust_outputs: true,
        }
    }
}

/// 실행 계획 — `run()` 의 반환.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub agent: String,
    pub instruction: String,
    /// `[{ "type": "switchTab", "tab": "..." }, ...]`
    pub ui_actions: Vec<Value>,
    /// `[{ "target": "quotation", "label": "...", "tab": "...", "intent": "..." }, ...]`
    pub output_actions: Vec<Value>,
    /// 지식맵 갱신 결과.
    pub graph_update: GraphUpdate,
    pub next_steps: Vec<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphUpdate {
    pub ok: bool,
    pub nodes_touched: usize,
    pub edges_added: usize,
    pub note: Option<String>,
}

/// 작업 지휘자.
///
/// 호스트 앱이 [`NodeStore`] · [`AuditLogger`] 구현체를 주입해서 생성.
pub struct Conductor {
    store: Box<dyn NodeStore>,
    audit: Box<dyn AuditLogger>,
}

impl Conductor {
    pub fn new(store: Box<dyn NodeStore>, audit: Box<dyn AuditLogger>) -> Self {
        Self { store, audit }
    }

    /// 사용자 텍스트를 받아 액션 계획 생성 + 지식맵 노드/엣지 추가.
    pub fn run(&self, text: &str, opts: RunOptions) -> Result<Plan> {
        let instruction = text.trim().to_string();
        if instruction.is_empty() {
            return Err(anyhow::anyhow!("작업 지시가 비어있습니다."));
        }

        let agent = choose_agent(Some(&opts.preferred_agent), &instruction).to_string();
        let outputs = output_actions(&instruction, opts.adjust_outputs);
        let ui = ui_actions(&instruction, opts.expand_graph, &outputs);

        // 지식맵 노드/엣지 추가 (옵션)
        let graph_update = if opts.expand_graph {
            self.expand_graph(&instruction, &agent, &outputs)
                .unwrap_or_else(|e| GraphUpdate {
                    ok: false,
                    nodes_touched: 0,
                    edges_added: 0,
                    note: Some(format!("graph expand 실패: {}", e)),
                })
        } else {
            GraphUpdate::default()
        };

        let next_steps = build_next_steps(&agent, &outputs, &graph_update);

        self.audit.audit(
            "MCP_RUN",
            "mcp",
            format!(
                "agent={} text={:?} outputs={} ui={}",
                agent,
                instruction.chars().take(80).collect::<String>(),
                outputs.len(),
                ui.len()
            ),
        );

        Ok(Plan {
            agent,
            instruction,
            ui_actions: ui,
            output_actions: outputs,
            graph_update,
            next_steps,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    /// 지식맵에 작업 노드 + 에이전트 노드 + 산출물 노드 + 엣지 추가.
    fn expand_graph(
        &self,
        instruction: &str,
        agent: &str,
        outputs: &[Value],
    ) -> Result<GraphUpdate> {
        let mut nodes_touched = 0;
        let mut edges_added = 0;

        // 1. 작업 노드 (지시문 자체)
        let summary = instruction.chars().take(60).collect::<String>();
        let task_label = format!("작업: {}", summary);
        let task_id = self.ensure_node(&task_label, "task", instruction)?;
        nodes_touched += 1;

        // 2. 에이전트 노드
        let agent_id = self.ensure_node(
            &format!("에이전트: {}", agent),
            "agent",
            "MCP 작업 지휘자가 라우팅한 외부 AI",
        )?;
        nodes_touched += 1;

        // 3. 작업 → 에이전트 엣지
        if self.ensure_edge(&task_id, &agent_id, "routed-to")? {
            edges_added += 1;
        }

        // 4. 산출물 노드 + 엣지
        for out in outputs {
            let target = out.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let label = out.get("label").and_then(|v| v.as_str()).unwrap_or("산출물");
            if target.is_empty() {
                continue;
            }
            let out_id = self.ensure_node(label, &format!("output:{}", target), label)?;
            nodes_touched += 1;
            if self.ensure_edge(&task_id, &out_id, "produces")? {
                edges_added += 1;
            }
        }

        Ok(GraphUpdate {
            ok: true,
            nodes_touched,
            edges_added,
            note: None,
        })
    }

    /// 같은 label 의 노드가 있으면 기존 ID 반환, 없으면 새로 삽입.
    fn ensure_node(&self, label: &str, kind: &str, note: &str) -> Result<String> {
        let key = key_for(label);
        for n in self.store.list_nodes() {
            let same = n
                .get("label")
                .and_then(|v| v.as_str())
                .map(|l| key_for(l) == key)
                .unwrap_or(false);
            if same {
                if let Some(id) = n.get("id").and_then(|v| v.as_str()) {
                    return Ok(id.to_string());
                }
            }
        }
        let now = Utc::now().to_rfc3339();
        let row = json!({
            "label": label,
            "kind": kind,
            "aliases": [],
            "chunkIds": [],
            "scopes": ["internal"],
            "note": note,
            "createdAt": now,
            "updatedAt": now,
        });
        let inserted = self.store.insert_node(row)?;
        let id = inserted
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("insert_node 가 id 를 채우지 않았습니다"))?
            .to_string();
        self.audit.audit("GRAPH_NODE_INSERT", "mcp", format!("id={} label={}", id, label));
        Ok(id)
    }

    /// (source, target, kind) 트리플이 이미 있으면 false, 새로 삽입하면 true.
    fn ensure_edge(&self, source_id: &str, target_id: &str, kind: &str) -> Result<bool> {
        for e in self.store.list_edges() {
            let s = e.get("sourceId").and_then(|v| v.as_str());
            let t = e.get("targetId").and_then(|v| v.as_str());
            let k = e.get("kind").and_then(|v| v.as_str());
            if s == Some(source_id) && t == Some(target_id) && k == Some(kind) {
                return Ok(false);
            }
        }
        let now = Utc::now().to_rfc3339();
        let row = json!({
            "sourceId": source_id,
            "targetId": target_id,
            "kind": kind,
            "weight": 1.0,
            "scope": "internal",
            "createdAt": now,
            "updatedAt": now,
        });
        let _ = self.store.insert_edge(row)?;
        self.audit.audit(
            "GRAPH_EDGE_INSERT",
            "mcp",
            format!("{} -> {} ({})", source_id, target_id, kind),
        );
        Ok(true)
    }
}

fn build_next_steps(agent: &str, outputs: &[Value], graph: &GraphUpdate) -> Vec<String> {
    let mut steps = Vec::new();
    steps.push(format!("{} 에이전트 경로로 작업 지휘됨.", agent));
    if !outputs.is_empty() {
        steps.push(format!(
            "{}개 산출물 후보를 확인하고 사용자가 선택해 진행.",
            outputs.len()
        ));
    }
    if graph.ok && graph.nodes_touched > 0 {
        steps.push(format!(
            "지식맵에 노드 {}개·엣지 {}개 갱신.",
            graph.nodes_touched, graph.edges_added
        ));
    }
    steps.push("UI 액션을 차례로 적용 (탭 전환 → 그래프 갱신 → 로그 추가).".into());
    steps
}
