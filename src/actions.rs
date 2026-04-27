//! 사용자 텍스트로부터 산출물·UI 액션 후보를 만드는 pure 함수들.
//!
//! 모두 부수효과 없음. 단위 테스트 가능.

use serde_json::{json, Value};

/// 사용자 텍스트의 키워드 분석으로 **산출물 조정** 액션 후보 생성.
///
/// `adjust_outputs = false` 면 빈 배열 반환.
/// 매칭되는 키워드가 없으면 일반 워크스페이스 액션 1개.
///
/// # 매칭 규칙
/// - "견적/quotation" → quotation 액션
/// - "pdf/문서/산출물/출력" → export 액션
/// - "메일/email/회신" → mail 액션
/// - "양식/템플릿/회사" → company-template 액션
pub fn output_actions(text: &str, adjust_outputs: bool) -> Vec<Value> {
    if !adjust_outputs {
        return vec![];
    }
    let t = text.to_lowercase();
    let mut out = Vec::new();

    if t.contains("견적") || t.contains("quotation") {
        out.push(json!({
            "target": "quotation",
            "label": "견적 초안/이력 조정",
            "tab": "quotations",
            "intent": "요청 조건에 맞게 견적 항목, 단가, 회신 문안을 점검합니다."
        }));
    }
    if t.contains("pdf") || t.contains("문서") || t.contains("산출물") || t.contains("출력") {
        out.push(json!({
            "target": "export",
            "label": "PDF/DOCX/XLSX 산출물 조정",
            "tab": "quotations",
            "intent": "서명 PDF, 다국어 PDF, DOCX/XLSX 내보내기 조건을 확인합니다."
        }));
    }
    if t.contains("메일") || t.contains("email") || t.contains("회신") {
        out.push(json!({
            "target": "mail",
            "label": "메일 회신 문안 조정",
            "tab": "quotations",
            "intent": "견적 회신 문안과 첨부 산출물 안내를 정리합니다."
        }));
    }
    if t.contains("양식") || t.contains("템플릿") || t.contains("회사") {
        out.push(json!({
            "target": "company-template",
            "label": "회사 양식 반영",
            "tab": "company-template",
            "intent": "회사 표준 양식, 프로필, 출력 스타일을 맞춥니다."
        }));
    }
    if out.is_empty() {
        out.push(json!({
            "target": "workspace",
            "label": "작업 화면과 산출물 전반 조정",
            "tab": "dashboard",
            "intent": "관련 화면으로 이동해 사용자가 다음 조정을 선택할 수 있게 합니다."
        }));
    }
    out
}

/// UI 액션 후보 생성 (탭 전환 + 그래프 갱신 + 로그 추가).
pub fn ui_actions(text: &str, expand_graph: bool, outputs: &[Value]) -> Vec<Value> {
    let t = text.to_lowercase();
    let mut actions = Vec::new();
    if expand_graph || t.contains("지식맵") || t.contains("knowledge") || t.contains("graph") {
        actions.push(json!({ "type": "switchTab", "tab": "graph" }));
        actions.push(json!({ "type": "refreshGraph" }));
    } else if let Some(tab) = outputs
        .first()
        .and_then(|v| v.get("tab"))
        .and_then(|v| v.as_str())
    {
        actions.push(json!({ "type": "switchTab", "tab": tab }));
    } else {
        actions.push(json!({ "type": "switchTab", "tab": "dashboard" }));
    }
    actions.push(json!({ "type": "appendRuntimeLog" }));
    actions
}

/// label 을 정규화한 키 (노드 중복 방지).
pub fn key_for(label: &str) -> String {
    label
        .trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_actions_disabled() {
        assert!(output_actions("견적", false).is_empty());
    }

    #[test]
    fn output_actions_quotation_keyword() {
        let v = output_actions("견적 PDF 만들어", true);
        assert!(v.iter().any(|x| x.get("target").and_then(|v| v.as_str()) == Some("quotation")));
        assert!(v.iter().any(|x| x.get("target").and_then(|v| v.as_str()) == Some("export")));
    }

    #[test]
    fn output_actions_default_workspace() {
        let v = output_actions("뭐든", true);
        assert_eq!(v.len(), 1);
        assert_eq!(
            v[0].get("target").and_then(|v| v.as_str()),
            Some("workspace")
        );
    }

    #[test]
    fn ui_actions_graph_keyword() {
        let v = ui_actions("지식맵 확장", false, &[]);
        assert!(v.iter().any(|x| x.get("type").and_then(|v| v.as_str()) == Some("switchTab")
            && x.get("tab").and_then(|v| v.as_str()) == Some("graph")));
        assert!(v.iter().any(|x| x.get("type").and_then(|v| v.as_str()) == Some("refreshGraph")));
    }

    #[test]
    fn ui_actions_uses_first_output_tab() {
        let outputs = vec![json!({ "target": "quotation", "tab": "quotations" })];
        let v = ui_actions("견적", false, &outputs);
        assert_eq!(
            v[0].get("tab").and_then(|v| v.as_str()),
            Some("quotations")
        );
    }

    #[test]
    fn key_for_normalizes() {
        assert_eq!(key_for("  Hello   World  "), "hello world");
        assert_eq!(key_for("CODEX"), "codex");
    }
}
