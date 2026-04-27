// node --test test/  — 의존성 없는 단위 테스트 (Node 18+ 내장 test runner)

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');

const { chooseAgent, outputActions, uiActions, keyFor, Conductor, VERSION } = require('..');

test('VERSION exported', () => {
  assert.match(VERSION, /^\d+\.\d+\.\d+/);
});

test('chooseAgent: preferred forced', () => {
  assert.equal(chooseAgent('codex', ''), 'codex');
  assert.equal(chooseAgent('claude', ''), 'claude');
  assert.equal(chooseAgent('CODEX', ''), 'codex'); // case insensitive
});

test('chooseAgent: auto by keyword', () => {
  assert.equal(chooseAgent(null, '코드 수정'), 'codex');
  assert.equal(chooseAgent(null, 'Codex 로 구현'), 'codex');
  assert.equal(chooseAgent(null, '문서 분석 부탁'), 'claude');
  assert.equal(chooseAgent(null, 'claude 로 정리'), 'claude');
});

test('chooseAgent: default to codex', () => {
  assert.equal(chooseAgent(null, ''), 'codex');
  assert.equal(chooseAgent(undefined, '그냥 일반 작업'), 'codex');
});

test('outputActions: disabled returns empty', () => {
  assert.deepEqual(outputActions('견적', false), []);
});

test('outputActions: quotation + pdf', () => {
  const v = outputActions('견적 PDF 만들어', true);
  assert.ok(v.some((x) => x.target === 'quotation'));
  assert.ok(v.some((x) => x.target === 'export'));
});

test('outputActions: workspace fallback', () => {
  const v = outputActions('뭐든', true);
  assert.equal(v.length, 1);
  assert.equal(v[0].target, 'workspace');
});

test('uiActions: graph keyword', () => {
  const v = uiActions('지식맵 확장', false, []);
  assert.ok(v.some((x) => x.type === 'switchTab' && x.tab === 'graph'));
  assert.ok(v.some((x) => x.type === 'refreshGraph'));
});

test('uiActions: uses first output tab', () => {
  const outputs = [{ target: 'quotation', tab: 'quotations' }];
  const v = uiActions('견적', false, outputs);
  assert.equal(v[0].tab, 'quotations');
});

test('keyFor: normalizes whitespace and case', () => {
  assert.equal(keyFor('  Hello   World  '), 'hello world');
  assert.equal(keyFor('CODEX'), 'codex');
});

test('Conductor: empty text throws', () => {
  const store = { listNodes: () => [], insertNode: (r) => ({ ...r, id: 'x' }), listEdges: () => [], insertEdge: (r) => ({ ...r, id: 'y' }) };
  const logger = { audit: () => {} };
  const c = new Conductor(store, logger);
  assert.throws(() => c.run(''), /비어있습니다/);
});

test('Conductor: full plan structure', () => {
  let id = 0;
  const store = {
    nodes: [], edges: [],
    listNodes() { return this.nodes; },
    insertNode(r) { const x = { ...r, id: `n${++id}` }; this.nodes.push(x); return x; },
    listEdges() { return this.edges; },
    insertEdge(r) { const x = { ...r, id: `e${++id}` }; this.edges.push(x); return x; },
  };
  const logger = { audit: () => {} };
  const c = new Conductor(store, logger);
  const plan = c.run('견적 PDF 다국어');
  assert.equal(plan.agent, 'codex');
  assert.ok(plan.instruction.includes('견적'));
  assert.ok(plan.uiActions.length > 0);
  assert.ok(plan.outputActions.length > 0);
  assert.ok(plan.graphUpdate.ok);
  assert.ok(plan.graphUpdate.nodesTouched > 0);
  assert.ok(plan.nextSteps.length >= 2);
  assert.match(plan.timestamp, /^\d{4}-\d{2}-\d{2}T/);
});

test('Conductor: dedup nodes on second call', () => {
  let id = 0;
  const store = {
    nodes: [], edges: [],
    listNodes() { return this.nodes; },
    insertNode(r) { const x = { ...r, id: `n${++id}` }; this.nodes.push(x); return x; },
    listEdges() { return this.edges; },
    insertEdge(r) { const x = { ...r, id: `e${++id}` }; this.edges.push(x); return x; },
  };
  const logger = { audit: () => {} };
  const c = new Conductor(store, logger);
  const p1 = c.run('견적 만들기');
  const before = { nodes: store.nodes.length, edges: store.edges.length };
  const p2 = c.run('견적 만들기');
  // 같은 텍스트 → 새 노드/엣지 추가 X
  assert.equal(store.nodes.length, before.nodes);
  assert.equal(store.edges.length, before.edges);
  // 그러나 plan 의 nodesTouched 는 0 이 아님 (touched = ensure_node 호출 횟수)
  assert.ok(p2.graphUpdate.nodesTouched > 0);
});

test('Conductor: invalid store throws', () => {
  const logger = { audit: () => {} };
  assert.throws(() => new Conductor(null, logger), /store/);
  assert.throws(() => new Conductor({}, logger), /store/);
});
