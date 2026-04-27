// 산출물·UI 액션 후보 생성 — pure 함수 (Rust src/actions.rs 와 동일 로직).
'use strict';

/**
 * 텍스트에서 산출물 액션 후보를 생성.
 * @param {string} text
 * @param {boolean} adjustOutputs
 * @returns {Array<{target: string, label: string, tab: string, intent: string}>}
 */
function outputActions(text, adjustOutputs) {
  if (!adjustOutputs) return [];
  const t = (text || '').toLowerCase();
  const out = [];

  if (t.includes('견적') || t.includes('quotation')) {
    out.push({
      target: 'quotation',
      label: '견적 초안/이력 조정',
      tab: 'quotations',
      intent: '요청 조건에 맞게 견적 항목, 단가, 회신 문안을 점검합니다.',
    });
  }
  if (t.includes('pdf') || t.includes('문서') || t.includes('산출물') || t.includes('출력')) {
    out.push({
      target: 'export',
      label: 'PDF/DOCX/XLSX 산출물 조정',
      tab: 'quotations',
      intent: '서명 PDF, 다국어 PDF, DOCX/XLSX 내보내기 조건을 확인합니다.',
    });
  }
  if (t.includes('메일') || t.includes('email') || t.includes('회신')) {
    out.push({
      target: 'mail',
      label: '메일 회신 문안 조정',
      tab: 'quotations',
      intent: '견적 회신 문안과 첨부 산출물 안내를 정리합니다.',
    });
  }
  if (t.includes('양식') || t.includes('템플릿') || t.includes('회사')) {
    out.push({
      target: 'company-template',
      label: '회사 양식 반영',
      tab: 'company-template',
      intent: '회사 표준 양식, 프로필, 출력 스타일을 맞춥니다.',
    });
  }
  if (out.length === 0) {
    out.push({
      target: 'workspace',
      label: '작업 화면과 산출물 전반 조정',
      tab: 'dashboard',
      intent: '관련 화면으로 이동해 사용자가 다음 조정을 선택할 수 있게 합니다.',
    });
  }
  return out;
}

/**
 * UI 액션 후보 — 탭 전환 + 그래프 갱신 + 로그 기록.
 * @param {string} text
 * @param {boolean} expandGraph
 * @param {Array<object>} outputs
 * @returns {Array<object>}
 */
function uiActions(text, expandGraph, outputs) {
  const t = (text || '').toLowerCase();
  const actions = [];
  if (expandGraph || t.includes('지식맵') || t.includes('knowledge') || t.includes('graph')) {
    actions.push({ type: 'switchTab', tab: 'graph' });
    actions.push({ type: 'refreshGraph' });
  } else if (outputs && outputs.length > 0 && outputs[0].tab) {
    actions.push({ type: 'switchTab', tab: outputs[0].tab });
  } else {
    actions.push({ type: 'switchTab', tab: 'dashboard' });
  }
  actions.push({ type: 'appendRuntimeLog' });
  return actions;
}

/** label 정규화 (노드 중복 방지용 키). */
function keyFor(label) {
  return String(label || '')
    .trim()
    .toLowerCase()
    .split(/\s+/)
    .join(' ');
}

module.exports = { outputActions, uiActions, keyFor };
