// TypeScript 타입 정의 — IDE 자동완성·타입 체크 지원.

export interface AgentStatus {
  installed: boolean;
  version?: string;
  via?: string;
  error?: string;
}

export interface ConnectorInfo {
  id: 'codex' | 'claude' | string;
  label: string;
  kind: string;
  status: AgentStatus;
  capabilities: string[];
}

export interface McpStatus {
  connectors: ConnectorInfo[];
  safeMode: boolean;
  note: string;
}

export interface OutputAction {
  target: string;
  label: string;
  tab: string;
  intent: string;
}

export interface UiAction {
  type: 'switchTab' | 'refreshGraph' | 'appendRuntimeLog' | string;
  tab?: string;
}

export interface GraphUpdate {
  ok: boolean;
  nodesTouched: number;
  edgesAdded: number;
  note?: string;
}

export interface Plan {
  agent: 'codex' | 'claude' | string;
  instruction: string;
  uiActions: UiAction[];
  outputActions: OutputAction[];
  graphUpdate: GraphUpdate;
  nextSteps: string[];
  timestamp: string;
}

export interface RunOptions {
  preferredAgent?: 'codex' | 'claude' | 'auto';
  expandGraph?: boolean;
  adjustOutputs?: boolean;
}

export interface NodeStore {
  listNodes(): any[];
  insertNode(row: Record<string, any>): { id: string; [k: string]: any };
  listEdges(): any[];
  insertEdge(row: Record<string, any>): { id: string; [k: string]: any };
}

export interface AuditLogger {
  audit(action: string, target: string, detail: string): void;
}

export class Conductor {
  constructor(store: NodeStore, logger: AuditLogger);
  run(text: string, opts?: RunOptions): Plan;
}

export function checkStatus(): McpStatus;
export function checkCodex(): AgentStatus;
export function checkClaude(): AgentStatus;
export function chooseAgent(
  preferred: 'codex' | 'claude' | 'auto' | null | undefined,
  text: string
): 'codex' | 'claude';
export function outputActions(text: string, adjustOutputs: boolean): OutputAction[];
export function uiActions(text: string, expandGraph: boolean, outputs: OutputAction[]): UiAction[];
export function keyFor(label: string): string;

export const VERSION: string;
