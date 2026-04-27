// 찰떡AI MCP 작업 지휘자 — npm entry.
//
// Rust crate (Cargo) 로 동시 배포. 같은 로직, 같은 라우팅, 같은 trait/duck-typed 인터페이스.
// JS 측 인터페이스는 NodeStore/AuditLogger 가 trait 가 아니라 일반 객체 (camelCase 메서드).

'use strict';

const { checkStatus, checkCodex, checkClaude, chooseAgent } = require('./lib/agent');
const { outputActions, uiActions, keyFor } = require('./lib/actions');
const { Conductor } = require('./lib/conductor');

/** 패키지 버전 (package.json 과 동기). */
const VERSION = require('./package.json').version;

module.exports = {
  // 메인 클래스
  Conductor,

  // 외부 에이전트 상태 확인
  checkStatus,
  checkCodex,
  checkClaude,

  // 라우팅 / 액션 (pure 함수, 단위 테스트 가능)
  chooseAgent,
  outputActions,
  uiActions,
  keyFor,

  VERSION,
};
