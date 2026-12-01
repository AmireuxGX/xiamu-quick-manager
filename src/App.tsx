import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./lib/api";
import { searchAll, type SearchHit } from "./lib/search";
import type { Snapshot, Tab } from "./lib/types";
import { TitleBar } from "./components/TitleBar";
import { Segmented } from "./components/Segmented";
import { SearchField } from "./components/SearchField";
import { AppIcon } from "./components/AppIcon";
import { SuggestionsSheet } from "./components/SuggestionsSheet";
import { OrganizeSheet, type OrganizeStart } from "./components/OrganizeSheet";
import { ProjectsOrganizeSheet, type ProjectOrganizeStart } from "./views/ProjectsOrganizeSheet";
import { AppsView } from "./views/AppsView";
import { ProjectsView } from "./views/ProjectsView";
import { SettingsView } from "./views/SettingsView";
import { OverviewView } from "./views/OverviewView";
import { Wizard } from "./components/Wizard";
import { ContextMenu } from "./components/ContextMenu";
import { useAutoTranslate } from "./lib/i18n";

type ToastState = { id: number; text: string; kind: "ok" | "err" };

const RESIZE_DIRS: Array<[string, string]> = [
  ["n", "North"],
  ["s", "South"],
  ["w", "West"],
  ["e", "East"],
  ["nw", "NorthWest"],
  ["ne", "NorthEast"],
  ["sw", "SouthWest"],
  ["se", "SouthEast"],
];

const TABS: Tab[] = ["overview", "apps", "projects", "settings"];

function ResizeHandles() {
  return (
    <>
      {RESIZE_DIRS.map(([cls, dir]) => (
        <div
          key={cls}
          className={`rz rz-${cls}`}
          onMouseDown={async (e) => {
            e.preventDefault();
            try {
              const { getCurrentWindow } = await import("@tauri-apps/api/window");
              await getCurrentWindow().startResizeDragging(
                dir as Parameters<ReturnType<typeof getCurrentWindow>["startResizeDragging"]>[0]
              );
            } catch {
              /* 无边框窗口缩放不可用时忽略 */
            }
          }}
        />
      ))}
    </>
  );
}

export default function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  useAutoTranslate(snap?.language);
  const [tab, setTab] = useState<Tab>("overview");
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const [toastState, setToastState] = useState<ToastState | null>(null);
  const [scanning, setScanning] = useState(false);
  const [projScanning, setProjScanning] = useState(false);
  const [aiRunning, setAiRunning] = useState(false);
  const [readmeRunning, setReadmeRunning] = useState(false);
  const [organizing, setOrganizing] = useState(false);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [showOrganize, setShowOrganize] = useState(false);
  const [showProjOrganize, setShowProjOrganize] = useState(false);
  const [hitMenu, setHitMenu] = useState<{ x: number; y: number; hit: SearchHit } | null>(
    null
  );
  const [progress, setProgress] = useState<{ done: number; total: number } | null>(null);
  const searchRef = useRef<HTMLInputElement | null>(null);
  const contentRef = useRef<HTMLElement | null>(null);
  const booted = useRef(false);
  const agentRan = useRef(false);

  const toast = useCallback((text: string, kind: "ok" | "err" = "ok") => {
    setToastState({ id: Date.now(), text, kind });
  }, []);

  useEffect(() => {
    if (!toastState) return;
    const t = setTimeout(() => setToastState(null), 3400);
    return () => clearTimeout(t);
  }, [toastState]);

  const refresh = useCallback(async () => {
    const s = await api.snapshot();
    setSnap(s);
  }, []);

  const runOrganize = useCallback(
    async (req: OrganizeStart, silent = false) => {
      if (organizing) return;
      setOrganizing(true);
      try {
        const r = await api.aiOrganize({
          categories: req.categories,
          onlyUncategorized: req.mode === "uncategorized",
          restructure: req.restructure,
        });
        await refresh();
        const count = r.suggestions + r.categorySuggestions;
        if (count > 0) {
          toast(`管家给了 ${count} 条建议（${r.analyzed} 个软件 · ${r.tokens} tokens）`);
          setShowSuggestions(true);
        } else if (!silent) {
          toast(r.analyzed ? `管家看完 ${r.analyzed} 个软件，没有要改的` : "没有需要整理的软件");
        }
        setShowOrganize(false);
      } catch (e) {
        if (!silent) toast(String(e), "err");
      } finally {
        setOrganizing(false);
      }
    },
    [organizing, refresh, toast]
  );

  useEffect(() => {
    if (booted.current) return;
    booted.current = true;
    (async () => {
      try {
        let s = await api.snapshot();
        setSnap(s);
        if (s.apps.length === 0) {
          setScanning(true);
          try {
            const r = await api.scanApps();
            s = await api.snapshot();
            setSnap(s);
            toast(`已收录 ${r.total} 个软件`);
          } catch (e) {
            toast(`扫描软件失败：${e}`, "err");
          } finally {
            setScanning(false);
          }
        }
        if (s.projects.length === 0 && s.settings.root.trim()) {
          setProjScanning(true);
          try {
            await api.scanProjects();
            await refresh();
          } catch (e) {
            toast(`扫描项目失败：${e}`, "err");
          } finally {
            setProjScanning(false);
          }
        }

        // 后台静默巡检：新装的软件、新建的项目
        setTimeout(() => {
          void (async () => {
            if (s.settings.root.trim()) {
              try {
                const r = await api.scanProjects();
                if (r.added > 0) {
                  toast(`发现 ${r.added} 个新项目，已放进「待整理」`);
                }
                await refresh();
              } catch {
                /* 静默 */
              }
            }
            try {
              await api.scanApps();
              const fresh = await api.snapshot();
              setSnap(fresh);
              // 管家自动上岗：有未分类的软件、且填了 Key
              const uncategorized = fresh.apps.filter(
                (a) => !a.hidden && a.category === "其它"
              ).length;
              if (
                !agentRan.current &&
                fresh.settings.autoAi &&
                fresh.settings.apiKey.trim().length > 0 &&
                uncategorized > 0
              ) {
                agentRan.current = true;
                void runOrganize(
                  { mode: "uncategorized", categories: [], restructure: false },
                  true
                );
              }
            } catch {
              /* 静默 */
            }
          })();
        }, 1200);
      } catch (e) {
        toast(String(e), "err");
      }
    })();
  }, [refresh, toast, runOrganize]);

  useEffect(() => {
    const onCtx = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && target.closest("input, textarea")) return;
      e.preventDefault();
    };
    window.addEventListener("contextmenu", onCtx);
    return () => window.removeEventListener("contextmenu", onCtx);
  }, []);

  useEffect(() => {
    const unsubs: Array<() => void> = [];
    void (async () => {
      try {
        unsubs.push(await listen("db-changed", () => void refresh()));
      } catch {
        /* ignore */
      }
      try {
        unsubs.push(await listen("suggestions-changed", () => void refresh()));
      } catch {
        /* ignore */
      }
      try {
        unsubs.push(
          await listen<{ done: number; total: number }>("ai-progress", (e) =>
            setProgress({ done: e.payload.done, total: e.payload.total })
          )
        );
      } catch {
        /* ignore */
      }
    })();
    return () => unsubs.forEach((u) => u());
  }, [refresh]);

  const hits = useMemo<SearchHit[]>(() => {
    if (!snap) return [];
    return searchAll(snap.apps, snap.projects, query).slice(0, 30);
  }, [snap, query]);

  useEffect(() => {
    setActive(0);
  }, [query]);

  useEffect(() => {
    contentRef.current?.scrollTo({ top: 0 });
  }, [tab, query]);

  const doLaunch = useCallback(
    async (hit: SearchHit) => {
      try {
        if (hit.kind === "app" && hit.app) {
          const r = await api.launch(hit.app.id);
          if (r?.focusedExisting) {
            toast(`「${hit.app.name}」已经在运行，已切到前台`);
          }
          setQuery("");
          setTimeout(() => void refresh(), 400);
        } else if (hit.kind === "project" && hit.project) {
          await api.openPath(hit.project.path);
          setQuery("");
        }
      } catch (e) {
        toast(String(e), "err");
      }
    },
    [refresh, toast]
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
        return;
      }
      if ((e.ctrlKey || e.metaKey) && ["1", "2", "3", "4"].includes(e.key)) {
        e.preventDefault();
        setTab(TABS[Number(e.key) - 1]);
        return;
      }
      if (e.key === "Escape") {
        if (showSuggestions) return;
        if (query) setQuery("");
        else void api.hide();
        return;
      }
      if (query && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
        e.preventDefault();
        setActive((i) =>
          e.key === "ArrowDown" ? Math.min(i + 1, hits.length - 1) : Math.max(i - 1, 0)
        );
      }
      if (query && e.key === "Enter" && hits[active]) {
        e.preventDefault();
        void doLaunch(hits[active]);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [query, hits, active, doLaunch, showSuggestions]);

  useEffect(() => {
    let un: (() => void) | undefined;
    void (async () => {
      try {
        const { getCurrentWebview } = await import("@tauri-apps/api/webview");
        const wv = getCurrentWebview();
        un = await wv.onDragDropEvent(async (event) => {
          if (event.payload.type !== "drop") return;
          const paths = event.payload.paths;
          for (const p of paths) {
            const lower = p.toLowerCase();
            try {
              if (lower.endsWith(".exe") || lower.endsWith(".url")) {
                await api.addApp(p);
                toast(`已加入软件：「${p.split(/[\\/]/).pop()}」`);
              } else if (!lower.includes(".")) {
                await api.addProject(p);
                toast(`已登记项目：「${p.split(/[\\/]/).pop()}」`);
              } else {
                toast("拖 exe 进来加软件，拖文件夹进来加项目");
              }
            } catch (e) {
              toast(String(e), "err");
            }
          }
          await refresh();
        });
      } catch {
        /* 拖拽不可用就算了 */
      }
    })();
    return () => un?.();
  }, [refresh, toast]);

  const runProjectAnalyze = useCallback(
    async (req: ProjectOrganizeStart) => {
      if (aiRunning) return;
      setAiRunning(true);
      setProgress({ done: 0, total: 1 });
      try {
        const r = await api.aiAnalyze({
          categories: req.categories,
          onlyPending: req.mode === "pending",
          restructure: req.restructure,
        });
        await refresh();
        if (r.categorySuggestions > 0) {
          toast(
            `已更新 ${r.updated} 个项目，另有 ${r.categorySuggestions} 条分组结构建议（${r.tokens} tokens）`
          );
        } else if (r.updated > 0) {
          toast(`AI 分析完成：${r.updated} 个项目，消耗 ${r.tokens} tokens`);
        } else if (r.errors.length) {
          toast(r.errors[0], "err");
        } else {
          toast("没有需要分析的项目");
        }
        setShowProjOrganize(false);
      } catch (e) {
        toast(String(e), "err");
      } finally {
        setAiRunning(false);
        setProgress(null);
      }
    },
    [aiRunning, refresh, toast]
  );

  const runReadme = useCallback(async () => {
    setReadmeRunning(true);
    try {
      const r = await api.generateReadmes([]);
      await refresh();
      if (r.written === 0 && r.errors.length) {
        toast(r.errors[0], "err");
      } else {
        toast(
          `README 已生成 ${r.written} 个${r.skipped ? `，跳过 ${r.skipped} 个已有` : ""}${
            r.errors.length ? `，${r.errors.length} 个失败` : ""
          }`
        );
      }
    } catch (e) {
      toast(String(e), "err");
    } finally {
      setReadmeRunning(false);
    }
  }, [refresh, toast]);

  const onScanProjects = useCallback(async () => {
    setProjScanning(true);
    try {
      const r = await api.scanProjects();
      await refresh();
      toast(
        `扫描完成：新增 ${r.added} 个，共 ${r.total} 个${
          r.missing ? `，${r.missing} 个目录不在了` : ""
        }`
      );
    } catch (e) {
      toast(String(e), "err");
    } finally {
      setProjScanning(false);
    }
  }, [refresh, toast]);

  if (!snap) {
    return (
      <div className="win boot">
        <TitleBar />
        <div className="boot-inner">
          <div className="boot-spinner" />
          <div>正在读取本地索引…</div>
        </div>
      </div>
    );
  }

  const appsVisible = snap.apps.filter((a) => !a.hidden);
  const withReadme = snap.projects.filter((p) => p.hasReadme).length;
  const pending = snap.suggestions;

  const title =
    tab === "overview"
      ? "总览"
      : tab === "apps"
        ? "软件"
        : tab === "projects"
          ? "项目"
          : "设置";

  const subtitle =
    tab === "overview"
      ? `${appsVisible.length} 个软件 · ${snap.projects.length} 个项目${
          pending.length ? ` · ${pending.length} 条管家建议` : ""
        }`
      : tab === "apps"
        ? `${appsVisible.length} 个软件 · 常用的自动往前排`
        : tab === "projects"
          ? `${snap.projects.length} 个项目 · ${withReadme} 个已有说明${
              snap.projects.filter((p) => !p.hasReadme && !p.ignored).length
                ? ` · 缺 ${snap.projects.filter((p) => !p.hasReadme && !p.ignored).length}`
                : ""
            }`
          : "本地存储与行为设置";

  return (
    <div className={`win ${snap.settings.reduceMotion ? "no-motion" : ""}`}>
      <TitleBar hotkey={snap.settings.hotkey} />
      <header className="header">
        <div className="header-top">
          <div className="header-titles">
            <h1 className="large-title">{title}</h1>
            <p className="subtitle">{subtitle}</p>
          </div>
          <div className="header-right">
            <button
              className="bell"
              title="管家建议"
              onClick={() => setShowSuggestions(true)}
            >
              <svg viewBox="0 0 20 20" width="17" height="17">
                <path
                  d="M10 2.8a4.6 4.6 0 00-4.6 4.6v2.5L4 13.2h12l-1.4-3.3V7.4A4.6 4.6 0 0010 2.8z"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.5"
                  strokeLinejoin="round"
                />
                <path
                  d="M8.2 15.2a1.9 1.9 0 003.6 0"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.5"
                  strokeLinecap="round"
                />
              </svg>
              {pending.length > 0 && <span className="bell-badge">{pending.length}</span>}
            </button>
            <Segmented value={tab} onChange={setTab} />
          </div>
        </div>
        <SearchField
          large
          value={query}
          onChange={setQuery}
          inputRef={searchRef}
          onEnter={() => {
            if (hits[active]) void doLaunch(hits[active]);
          }}
        />
        {aiRunning && progress && (
          <div className="progress-row">
            <div className="progress-track">
              <div
                className="progress-bar"
                style={{
                  width: `${Math.round((progress.done / Math.max(1, progress.total)) * 100)}%`,
                }}
              />
            </div>
            <span className="progress-text">
              AI 整理中 {progress.done}/{progress.total}
            </span>
          </div>
        )}
      </header>

      <main className="content" ref={contentRef}>
        {query.trim() ? (
          <div className="search-results">
            {hits.length === 0 ? (
              <div className="empty">
                <div className="empty-title">没找到「{query}」</div>
                <div className="empty-desc">
                  试试拼音首字母（夸克 → kk，百度网盘 → bd）、全拼，或者名字里的字
                </div>
              </div>
            ) : (
              hits.map((h, i) => (
                <button
                  key={`${h.kind}-${h.id}`}
                  className={`hit ${i === active ? "active" : ""}`}
                  onMouseEnter={() => setActive(i)}
                  onClick={() => void doLaunch(h)}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    setHitMenu({ x: e.clientX, y: e.clientY, hit: h });
                  }}
                >
                  {h.kind === "app" && h.app ? (
                    <AppIcon name={h.app.name} icon={h.app.icon} size={34} />
                  ) : (
                    <span className="hit-folder">
                      <svg viewBox="0 0 20 20" width="18" height="18">
                        <path
                          d="M2.6 6.3c0-.8.6-1.4 1.4-1.4h3.2l1.5 1.7h7.3c.8 0 1.4.6 1.4 1.4v7c0 .8-.6 1.4-1.4 1.4H4c-.8 0-1.4-.6-1.4-1.4V6.3z"
                          fill="currentColor"
                        />
                      </svg>
                    </span>
                  )}
                  <span className="hit-text">
                    <span className="hit-name">
                      {h.name}
                      {h.why && <span className="hit-why">{h.why}</span>}
                    </span>
                    <span className="hit-sub">{h.sub}</span>
                  </span>
                  <span className="hit-kind">{h.kind === "app" ? "软件" : "项目"}</span>
                </button>
              ))
            )}
          </div>
        ) : tab === "overview" ? (
          <OverviewView
            snap={snap}
            refresh={refresh}
            toast={toast}
            onOpenSuggestions={() => setShowSuggestions(true)}
            onOpenSettings={() => setTab("settings")}
            onOrganize={() => setShowOrganize(true)}
            organizing={organizing}
            onLaunch={async (id) => {
              try {
                const r = await api.launch(id);
                if (r?.focusedExisting) {
                  const a = snap.apps.find((x) => x.id === id);
                  toast(`「${a?.name ?? "软件"}」已经在运行，已切到前台`);
                }
              } catch (e) {
                toast(String(e), "err");
              }
            }}
          />
        ) : tab === "apps" ? (
          <AppsView
            snap={snap}
            refresh={refresh}
            toast={toast}
            scanning={scanning}
            setScanning={setScanning}
            onOrganize={() => setShowOrganize(true)}
          />
        ) : tab === "projects" ? (
          <ProjectsView
            snap={snap}
            refresh={refresh}
            toast={toast}
            organizing={aiRunning}
            onOrganize={() => setShowProjOrganize(true)}
            readmeRunning={readmeRunning}
            onReadme={() => void runReadme()}
            onScan={() => void onScanProjects()}
            scanning={projScanning}
          />
        ) : (
          <SettingsView
            snap={snap}
            refresh={refresh}
            toast={toast}
            onReadme={() => void runReadme()}
            readmeRunning={readmeRunning}
          />
        )}
      </main>

      {hitMenu && (
        <ContextMenu
          x={hitMenu.x}
          y={hitMenu.y}
          onClose={() => setHitMenu(null)}
          items={
            hitMenu.hit.kind === "app" && hitMenu.hit.app
              ? [
                  {
                    label: "启动",
                    onClick: () => void doLaunch(hitMenu.hit),
                  },
                  {
                    label: "在文件夹中显示",
                    onClick: () => {
                      const p = hitMenu.hit.app?.path;
                      if (p) void api.reveal(p).catch((e) => toast(String(e), "err"));
                    },
                  },
                ]
              : [
                  {
                    label: "打开目录",
                    onClick: () => {
                      const p = hitMenu.hit.project?.path;
                      if (p) void api.openPath(p).catch((e) => toast(String(e), "err"));
                    },
                  },
                  {
                    label: "用 VSCode 打开",
                    onClick: () => {
                      const p = hitMenu.hit.project?.path;
                      if (p) void api.openVscode(p).catch((e) => toast(String(e), "err"));
                    },
                  },
                  {
                    label: "在此开终端",
                    onClick: () => {
                      const p = hitMenu.hit.project?.path;
                      if (p) void api.openTerminal(p).catch((e) => toast(String(e), "err"));
                    },
                  },
                ]
          }
        />
      )}

      {showOrganize && (
        <OrganizeSheet
          snap={snap}
          organizing={organizing}
          onClose={() => setShowOrganize(false)}
          onStart={(req) => runOrganize(req)}
        />
      )}

      {showProjOrganize && (
        <ProjectsOrganizeSheet
          snap={snap}
          organizing={aiRunning}
          onClose={() => setShowProjOrganize(false)}
          onStart={(req) => runProjectAnalyze(req)}
        />
      )}

      {showSuggestions && (
        <SuggestionsSheet
          suggestions={snap.suggestions}
          apps={snap.apps}
          categories={snap.appCategories}
          organizing={organizing}
          onOrganize={() => setShowOrganize(true)}
          onClose={() => setShowSuggestions(false)}
          onResolve={async (id, action) => {
            await api.resolveSuggestion(id, action);
            await refresh();
          }}
          onResolveCustom={async (id, category) => {
            await api.resolveSuggestionCustom(id, category);
            await refresh();
            toast(`已归到「${category}」`);
          }}
          onApplyCategory={async (id) => {
            await api.applyCategoryOp(id);
            await refresh();
            toast("分组结构已更新");
          }}
          onApplyAll={async () => {
            const plain = snap.suggestions.filter((s) => !s.kind.startsWith("new_"));
            for (const s of plain) {
              await api.resolveSuggestion(s.id, "apply");
            }
            await refresh();
            toast(`已应用 ${plain.length} 条归类建议`);
          }}
        />
      )}

      {toastState && (
        <div key={toastState.id} className={`toast ${toastState.kind === "err" ? "err" : ""}`}>
          {toastState.text}
        </div>
      )}
      {!snap.settings.onboarded && <Wizard snap={snap} onDone={refresh} />}
      <ResizeHandles />
    </div>
  );
}
