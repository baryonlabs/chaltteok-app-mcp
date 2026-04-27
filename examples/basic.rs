//! 인메모리 [`NodeStore`] / 표준출력 [`AuditLogger`] 로 한 번 돌려보기.
//!
//! ```bash
//! cargo run --example basic
//! ```

use anyhow::Result;
use chaltteok_app_mcp::{check_status, AuditLogger, Conductor, NodeStore, RunOptions};
use serde_json::{json, Value};
use std::sync::Mutex;

struct MemStore {
    nodes: Mutex<Vec<Value>>,
    edges: Mutex<Vec<Value>>,
    next_id: Mutex<u64>,
}

impl MemStore {
    fn new() -> Self {
        Self {
            nodes: Mutex::new(Vec::new()),
            edges: Mutex::new(Vec::new()),
            next_id: Mutex::new(1),
        }
    }
    fn next(&self) -> String {
        let mut n = self.next_id.lock().unwrap();
        let id = format!("n{:04}", *n);
        *n += 1;
        id
    }
}

impl NodeStore for MemStore {
    fn list_nodes(&self) -> Vec<Value> {
        self.nodes.lock().unwrap().clone()
    }
    fn insert_node(&self, mut row: Value) -> Result<Value> {
        let id = self.next();
        row.as_object_mut()
            .unwrap()
            .insert("id".into(), Value::String(id));
        self.nodes.lock().unwrap().push(row.clone());
        Ok(row)
    }
    fn list_edges(&self) -> Vec<Value> {
        self.edges.lock().unwrap().clone()
    }
    fn insert_edge(&self, mut row: Value) -> Result<Value> {
        let id = self.next();
        row.as_object_mut()
            .unwrap()
            .insert("id".into(), Value::String(id));
        self.edges.lock().unwrap().push(row.clone());
        Ok(row)
    }
}

struct StdoutLogger;
impl AuditLogger for StdoutLogger {
    fn audit(&self, action: &str, target: &str, detail: String) {
        eprintln!("[audit] {:20} {:6} | {}", action, target, detail);
    }
}

fn main() -> Result<()> {
    println!("=== chaltteok-app-mcp v{} ===\n", chaltteok_app_mcp::version());

    println!("[1] 외부 에이전트 상태 확인");
    let st = check_status();
    println!("{}\n", serde_json::to_string_pretty(&st)?);

    println!("[2] 작업 지휘 실행");
    let conductor = Conductor::new(Box::new(MemStore::new()), Box::new(StdoutLogger));
    let plan = conductor.run(
        "세림패키지 견적 PDF 다국어로 만들고 메일 회신문 정리, 지식맵 확장",
        RunOptions::default(),
    )?;
    println!("\n{}\n", serde_json::to_string_pretty(&plan)?);

    println!("[3] 같은 호출을 한 번 더 — 노드는 중복 안 됨, 엣지는 신규 X (이미 존재)");
    let plan2 = conductor.run(
        "세림패키지 견적 PDF 다국어로 만들고 메일 회신문 정리, 지식맵 확장",
        RunOptions::default(),
    )?;
    println!(
        "두 번째: nodes_touched={}, edges_added={}",
        plan2.graph_update.nodes_touched, plan2.graph_update.edges_added
    );

    Ok(())
}
