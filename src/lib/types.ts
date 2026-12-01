export interface AppItem {
  id: string;
  name: string;
  path: string;
  args: string;
  workdir: string;
  ext: string;
  category: string;
  pinned: boolean;
  hidden: boolean;
  launchCount: number;
  lastUsed: number;
  history: number[];
  source: string;
  addedAt: number;
  customCategory: boolean;
  icon?: string | null;
}

export interface ProjectItem {
  id: string;
  name: string;
  path: string;
  category: string;
  summary: string;
  tech: string[];
  tags: string[];
  hasReadme: boolean;
  generatedReadme: boolean;
  readmeSummary: string;
  status: "active" | "new" | "missing" | string;
  lastModified: number;
  entryCount: number;
  aiAt: number;
  humanEdited: boolean;
  ignored: boolean;
  notes: string;
  seenAt: number;
}

export interface ModelInfo {
  id: string;
  name: string;
}

export interface Usage {
  totalTokens: number;
  calls: number;
  appTokens: number;
  projectTokens: number;
  categoryTokens: number;
  testTokens: number;
  lastAt: number;
}

export interface Settings {
  apiKey: string;
  baseUrl: string;
  model: string;
  root: string;
  autoAi: boolean;
  hotkey: string;
  hideOnLaunch: boolean;
  theme: string;
  reduceMotion: boolean;
  startMinimized: boolean;
  language: string;
  onboarded: boolean;
}

export interface Suggestion {
  id: string;
  kind: string;
  targetId: string;
  targetName: string;
  current: string;
  suggested: string;
  reason: string;
  createdAt: number;
  status: string;
}

export interface BridgeInfo {
  inbox: string;
  outbox: string;
  cliCmd: string;
  cliPs1: string;
  running: boolean;
}

export interface Snapshot {
  apps: AppItem[];
  projects: ProjectItem[];
  settings: Settings;
  appCategories: string[];
  projectCategories: string[];
  suggestions: Suggestion[];
  language: "zh-CN" | "en-US";
  usage: Usage;
  autostart: boolean;
  dataDir: string;
  hotkeyOk: boolean;
  bridge: BridgeInfo;
  version: string;
}

export interface AiRunResult {
  updated: number;
  categorySuggestions: number;
  tokens: number;
  errors: string[];
  remaining: number;
}

export interface ReadmeResult {
  written: number;
  skipped: number;
  errors: string[];
}

export type Tab = "overview" | "apps" | "projects" | "settings";
