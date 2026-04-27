// 작업 지휘자 — 사용자 텍스트 → Plan (Rust src/conductor.rs 와 동일 로직).
'use strict';

const { chooseAgent } = require('./agent');
const { outputActions, uiActions, keyFor } = require('./actions');

/**
 * 작업 지휘자.
 *
 * 사용자가 NodeStore + AuditLogger 인터페이스 (duck-typed) 를 구현한 객체를 주입.
 *
 * @example
 *   const store = { listNodes(){...}, insertNode(row){...}, listEdges(){...}, insertEdge(row){...} };
 *   const logger = { audit(action, target, detail) { console.log(action, target, detail); } };
 *   const c = new Conductor(store, logger);
 *   const plan = c.run('견적 PDF 다국어로 만들기', { preferredAgent: 'auto', expandGraph: true, adjustOutputs: true });
 */
class Conductor {
  /**
   * @param {object} store - NodeStore: { listNodes(), insertNode(row), listEdges(), insertEdge(row) }
   *                         insertNode/insertEdge 는 id 가 채워진 row 를 반환해야 함.
   * @param {object} logger - AuditLogger: { audit(action, target, detail) }
   */
  constructor(store, logger) {
    if (!store || typeof store.listNodes !== 'function' || typeof store.insertNode !== 'function') {
      throw new TypeError('store must implement listNodes/insertNode/listEdges/insertEdge');
    }
    if (!logger || typeof logger.audit !== 'function') {
      throw new TypeError('logger must implement audit(action, target, detail)');
    }
    this.store = store;
    this.logger = logger;
  }

  /**
   * 사용자 텍스트 → 실행 계획.
   * @param {string} text
   * @param {{preferredAgent?: string, expandGraph?: boolean, adjustOutputs?: boolean}} opts
   * @returns {{agent, instruction, uiActions, outputActions, graphUpdate, nextSteps, timestamp}}
   */
  run(text, opts = {}) {
    const instruction = String(text || '').trim();
    if (!instruction) throw new Error('작업 지시가 비어있습니다.');

    const { preferredAgent = 'auto', expandGraph = true, adjustOutputs = true } = opts;
    const agent = chooseAgent(preferredAgent, instruction);
    const outputs = outputActions(instruction, adjustOutputs);
    const ui = uiActions(instruction, expandGraph, outputs);

    let graphUpdate;
    if (expandGraph) {
      try {
        graphUpdate = this._expandGraph(instruction, agent, outputs);
      } catch (e) {
        graphUpdate = { ok: false, nodesTouched: 0, edgesAdded: 0, note: `graph expand 실패: ${e.message || e}` };
      }
    } else {
      graphUpdate = { ok: false, nodesTouched: 0, edgesAdded: 0 };
    }

    const nextSteps = this._buildNextSteps(agent, outputs, graphUpdate);

    this.logger.audit(
      'MCP_RUN',
      'mcp',
      `agent=${agent} text=${JSON.stringify(instruction.slice(0, 80))} outputs=${outputs.length} ui=${ui.length}`
    );

    return {
      agent,
      instruction,
      uiActions: ui,
      outputActions: outputs,
      graphUpdate,
      nextSteps,
      timestamp: new Date().toISOString(),
    };
  }

  _expandGraph(instruction, agent, outputs) {
    let nodesTouched = 0;
    let edgesAdded = 0;

    const summary = instruction.slice(0, 60);
    const taskId = this._ensureNode(`작업: ${summary}`, 'task', instruction);
    nodesTouched++;

    const agentId = this._ensureNode(`에이전트: ${agent}`, 'agent', 'MCP 작업 지휘자가 라우팅한 외부 AI');
    nodesTouched++;

    if (this._ensureEdge(taskId, agentId, 'routed-to')) edgesAdded++;

    for (const out of outputs) {
      const target = out?.target;
      const label = out?.label || '산출물';
      if (!target) continue;
      const outId = this._ensureNode(label, `output:${target}`, label);
      nodesTouched++;
      if (this._ensureEdge(taskId, outId, 'produces')) edgesAdded++;
    }

    return { ok: true, nodesTouched, edgesAdded };
  }

  _ensureNode(label, kind, note) {
    const key = keyFor(label);
    const existing = this.store.listNodes().find((n) => n && keyFor(n.label) === key);
    if (existing && existing.id) return existing.id;

    const now = new Date().toISOString();
    const row = {
      label,
      kind,
      aliases: [],
      chunkIds: [],
      scopes: ['internal'],
      note,
      createdAt: now,
      updatedAt: now,
    };
    const inserted = this.store.insertNode(row);
    if (!inserted || !inserted.id) {
      throw new Error('insertNode 가 id 를 채우지 않았습니다');
    }
    this.logger.audit('GRAPH_NODE_INSERT', 'mcp', `id=${inserted.id} label=${label}`);
    return inserted.id;
  }

  _ensureEdge(sourceId, targetId, kind) {
    const exists = this.store.listEdges().some(
      (e) => e && e.sourceId === sourceId && e.targetId === targetId && e.kind === kind
    );
    if (exists) return false;

    const now = new Date().toISOString();
    this.store.insertEdge({
      sourceId,
      targetId,
      kind,
      weight: 1.0,
      scope: 'internal',
      createdAt: now,
      updatedAt: now,
    });
    this.logger.audit('GRAPH_EDGE_INSERT', 'mcp', `${sourceId} -> ${targetId} (${kind})`);
    return true;
  }

  _buildNextSteps(agent, outputs, graph) {
    const steps = [`${agent} 에이전트 경로로 작업 지휘됨.`];
    if (outputs.length > 0) steps.push(`${outputs.length}개 산출물 후보를 확인하고 사용자가 선택해 진행.`);
    if (graph.ok && graph.nodesTouched > 0) {
      steps.push(`지식맵에 노드 ${graph.nodesTouched}개·엣지 ${graph.edgesAdded}개 갱신.`);
    }
    steps.push('UI 액션을 차례로 적용 (탭 전환 → 그래프 갱신 → 로그 추가).');
    return steps;
  }
}

module.exports = { Conductor };
