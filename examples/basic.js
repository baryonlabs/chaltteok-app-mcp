// node examples/basic.js — 인메모리 store + console logger 로 한 번 돌려보기.

'use strict';

const { Conductor, checkStatus, VERSION } = require('..');

class MemStore {
  constructor() {
    this.nodes = [];
    this.edges = [];
    this.nextId = 1;
  }
  _next() { return `n${String(this.nextId++).padStart(4, '0')}`; }
  listNodes() { return this.nodes.slice(); }
  insertNode(row) {
    const r = { ...row, id: this._next() };
    this.nodes.push(r);
    return r;
  }
  listEdges() { return this.edges.slice(); }
  insertEdge(row) {
    const r = { ...row, id: this._next() };
    this.edges.push(r);
    return r;
  }
}

const stdoutLogger = {
  audit(action, target, detail) {
    process.stderr.write(`[audit] ${action.padEnd(20)} ${target.padEnd(6)} | ${detail}\n`);
  },
};

console.log(`=== chaltteok-app-mcp v${VERSION} (npm) ===\n`);

console.log('[1] 외부 에이전트 상태 확인');
console.log(JSON.stringify(checkStatus(), null, 2));
console.log('');

console.log('[2] 작업 지휘 실행');
const conductor = new Conductor(new MemStore(), stdoutLogger);
const plan = conductor.run('세림패키지 견적 PDF 다국어로 만들고 메일 회신문 정리, 지식맵 확장');
console.log(JSON.stringify(plan, null, 2));
console.log('');

console.log('[3] 같은 호출 한 번 더 — 노드 중복 X, 엣지도 이미 존재');
const store2 = new MemStore();
const c2 = new Conductor(store2, stdoutLogger);
c2.run('견적 PDF 만들어');
const plan2 = c2.run('견적 PDF 만들어');
console.log(`두 번째: nodesTouched=${plan2.graphUpdate.nodesTouched}, edgesAdded=${plan2.graphUpdate.edgesAdded}`);
