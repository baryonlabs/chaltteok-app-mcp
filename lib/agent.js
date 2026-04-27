// 외부 AI 에이전트 (Codex / Claude) 설치 상태 + 사용자 텍스트 라우팅 (Rust src/agent.rs 와 동일 로직).
'use strict';

const { execSync } = require('node:child_process');

/**
 * 후보 명령들을 차례로 시도해 첫 성공한 것의 버전 반환.
 * @param {Array<{cmd: string, args: string[]}>} candidates
 * @returns {{installed: boolean, version?: string, via?: string, error?: string}}
 */
function commandVersion(candidates) {
  let lastErr = '';
  for (const { cmd, args } of candidates) {
    try {
      const out = execSync(`${cmd} ${args.join(' ')}`, {
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'pipe'],
        timeout: 5000,
      }).trim();
      return { installed: true, version: out, via: cmd };
    } catch (e) {
      lastErr = e?.stderr?.toString().trim() || e?.message || String(e);
    }
  }
  return { installed: false, error: lastErr };
}

/** Codex CLI 상태 확인. */
function checkCodex() {
  if (process.platform === 'win32') {
    return commandVersion([
      { cmd: 'codex', args: ['--version'] },
      { cmd: 'codex.cmd', args: ['--version'] },
      { cmd: 'cmd', args: ['/C', '"codex --version"'] },
      { cmd: 'powershell', args: ['-NoProfile', '-Command', '"codex --version"'] },
    ]);
  }
  return commandVersion([{ cmd: 'codex', args: ['--version'] }]);
}

/** Claude CLI (Claude Code) 상태 확인. */
function checkClaude() {
  if (process.platform === 'win32') {
    return commandVersion([
      { cmd: 'claude', args: ['--version'] },
      { cmd: 'claude.cmd', args: ['--version'] },
      { cmd: 'cmd', args: ['/C', '"claude --version"'] },
      { cmd: 'powershell', args: ['-NoProfile', '-Command', '"claude --version"'] },
    ]);
  }
  return commandVersion([{ cmd: 'claude', args: ['--version'] }]);
}

/** 두 에이전트 종합 상태 — UI 카드 직렬화 그대로 가능. */
function checkStatus() {
  return {
    connectors: [
      {
        id: 'codex',
        label: 'Codex',
        kind: 'cli',
        status: checkCodex(),
        capabilities: ['code', 'plan', 'app-control', 'artifact-adjustment'],
      },
      {
        id: 'claude',
        label: 'Claude',
        kind: 'cli',
        status: checkClaude(),
        capabilities: ['analysis', 'document', 'plan', 'artifact-adjustment'],
      },
    ],
    safeMode: true,
    note: '1차 구현은 외부 CLI 임의 실행 대신 앱 내부 커맨드와 UI 액션 계획만 수행합니다.',
  };
}

/**
 * 사용자 텍스트로부터 적합한 에이전트 결정.
 * @param {string|null|undefined} preferred  "codex" | "claude" | "auto" (또는 null)
 * @param {string} text
 * @returns {"codex"|"claude"}
 */
function chooseAgent(preferred, text) {
  const p = (preferred || 'auto').toLowerCase();
  if (p === 'codex') return 'codex';
  if (p === 'claude') return 'claude';
  const t = (text || '').toLowerCase();
  if (t.includes('코드') || t.includes('codex') || t.includes('구현') || t.includes('수정')) return 'codex';
  if (t.includes('claude') || t.includes('문서') || t.includes('분석')) return 'claude';
  return 'codex';
}

module.exports = { checkCodex, checkClaude, checkStatus, chooseAgent };
