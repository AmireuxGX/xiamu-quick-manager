import { invoke } from "@tauri-apps/api/core";
import type {
  AiRunResult,
  ModelInfo,
  AppItem,
  ProjectItem,
  ReadmeResult,
  Settings,
  Snapshot,
} from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  scanApps: () => invoke<{ added: number; updated: number; total: number }>("scan_apps_cmd"),
  scanProjects: () =>
    invoke<{
      added: number;
      updated: number;
      missing: number;
      total: number;
      newProjects: ProjectItem[];
    }>("scan_projects_cmd"),
  launch: (id: string) =>
    invoke<{ focusedExisting: boolean }>("launch_app", { id }),
  openPath: (path: string) => invoke<void>("open_path", { path }),
  openTerminal: (path: string) => invoke<void>("open_terminal", { path }),
  openVscode: (path: string) => invoke<void>("open_vscode", { path }),
  reveal: (path: string) => invoke<void>("reveal_path", { path }),
  updateApp: (
    id: string,
    patch: { name?: string; category?: string; pinned?: boolean; hidden?: boolean }
  ) => invoke<void>("update_app", { id, patch }),
  removeApp: (id: string) => invoke<void>("remove_app", { id }),
  addApp: (path: string, name?: string, category?: string) =>
    invoke<AppItem>("add_app", { path, name, category }),
  updateProject: (
    id: string,
    patch: {
      category?: string;
      summary?: string;
      tags?: string[];
      ignored?: boolean;
      notes?: string;
    }
  ) => invoke<void>("update_project", { id, patch }),
  addProject: (path: string, category?: string, summary?: string) =>
    invoke<ProjectItem>("add_project", { path, category, summary }),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  aiTest: () => invoke<string>("ai_test"),
  aiAnalyze: (req: {
    ids?: string[];
    categories?: string[];
    onlyPending?: boolean;
    restructure?: boolean;
  }) =>
    invoke<AiRunResult>("ai_analyze", {
      ids: req.ids ?? [],
      categories: req.categories ?? [],
      onlyPending: req.onlyPending ?? false,
      restructure: req.restructure ?? false,
    }),
  generateReadmes: (ids: string[]) => invoke<ReadmeResult>("generate_readmes", { ids }),
  clearGeneratedReadmes: () => invoke<number>("clear_generated_readmes"),
  setAutostart: (enabled: boolean) => invoke<boolean>("set_autostart_cmd", { enabled }),
  pickFolder: (initial?: string) => invoke<string>("pick_folder", { initial: initial ?? "" }),
  pickFile: (initial?: string) => invoke<string>("pick_file", { initial: initial ?? "" }),
  listModels: () => invoke<ModelInfo[]>("list_models_cmd"),
  resetUsage: () => invoke<void>("reset_usage"),
  addCategory: (kind: "app" | "project", name: string) =>
    invoke<void>("add_category", { kind, name }),
  deleteCategory: (kind: "app" | "project", name: string) =>
    invoke<number>("delete_category", { kind, name }),
  aiOrganize: (req: {
    ids?: string[];
    categories?: string[];
    onlyUncategorized?: boolean;
    restructure?: boolean;
  }) =>
    invoke<{
      suggestions: number;
      categorySuggestions: number;
      tokens: number;
      analyzed: number;
    }>("ai_organize_apps", {
      ids: req.ids ?? [],
      categories: req.categories ?? [],
      onlyUncategorized: req.onlyUncategorized ?? false,
      restructure: req.restructure ?? false,
    }),
  applyCategoryOp: (id: string) => invoke<void>("apply_category_op", { id }),
  resolveSuggestion: (id: string, action: "apply" | "create" | "other" | "dismiss") =>
    invoke<void>("resolve_suggestion", { id, action }),
  resolveSuggestionCustom: (id: string, category: string) =>
    invoke<void>("resolve_suggestion_custom", { id, category }),
  minimize: () => invoke<void>("window_minimize"),
  hide: () => invoke<void>("window_hide"),
  show: () => invoke<void>("window_show"),
  quit: () => invoke<void>("app_quit"),
};
