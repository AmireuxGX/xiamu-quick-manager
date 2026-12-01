import { useMemo, useState } from "react";
import type { ProjectItem, Snapshot } from "../lib/types";
import { api } from "../lib/api";
import { ContextMenu } from "../components/ContextMenu";
import { Sheet } from "../components/Sheet";

interface Props {
  snap: Snapshot;
  refresh: () => Promise<void>;
  toast: (text: string, kind?: "ok" | "err") => void;
  organizing: boolean;
  onOrganize: () => void;
  readmeRunning: boolean;
  onReadme: () => void;
  onScan: () => void;
  scanning: boolean;
}

function fmtDate(ts: number): string {
  if (!ts) return "—";
  const d = new Date(ts);
  const diff = Date.now() - ts;
  const day = 86400000;
  if (diff < day) return "今天";
  if (diff < 2 * day) return "昨天";
  if (diff < 7 * day) return `${Math.floor(diff / day)} 天前`;
  if (diff < 30 * day) return `${Math.floor(diff / (7 * day))} 周前`;
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(
    d.getDate()
  ).padStart(2, "0")}`;
}

export function ProjectsView({
  snap,
  refresh,
  toast,
  organizing,
  onOrganize,
  readmeRunning,
  onReadme,
  onScan,
  scanning,
}: Props) {
  const [cat, setCat] = useState<string>("全部");
  const [menu, setMenu] = useState<{ x: number; y: number; p: ProjectItem } | null>(null);
  const [editing, setEditing] = useState<ProjectItem | null>(null);
  const [editSummary, setEditSummary] = useState("");
  const [editCat, setEditCat] = useState("");
  const [newCat, setNewCat] = useState("");
  const [sortBy, setSortBy] = useState<"time" | "name">("time");

  const projects = useMemo(() => snap.projects.filter((p) => !p.ignored), [snap.projects]);
  const pending = useMemo(
    () => projects.filter((p) => p.aiAt === 0 && p.status !== "missing"),
    [projects]
  );
  const missingReadme = useMemo(
    () => projects.filter((p) => !p.hasReadme && p.status !== "missing"),
    [projects]
  );
  const staleReadme = useMemo(
    () =>
      projects.filter(
        (p) =>
          p.hasReadme &&
          p.generatedReadme &&
          p.readmeSummary !== p.summary &&
          p.status !== "missing"
      ),
    [projects]
  );
  const readmeTodo = missingReadme.length + staleReadme.length;

  const counts = useMemo(() => {
    const m = new Map<string, number>();
    for (const p of projects) m.set(p.category, (m.get(p.category) ?? 0) + 1);
    return m;
  }, [projects]);

  const list = useMemo(() => {
    let out = projects;
    if (cat === "待整理") out = out.filter((p) => p.status === "new" || !p.summary);
    else if (cat === "未分类") out = out.filter((p) => !p.category);
    else if (cat !== "全部") out = out.filter((p) => p.category === cat);
    out = [...out].sort((a, b) =>
      sortBy === "time"
        ? b.lastModified - a.lastModified
        : a.name.localeCompare(b.name, "zh-CN")
    );
    return out;
  }, [projects, cat, sortBy]);

  const chooseRoot = async () => {
    const p = await api.pickFolder(snap.settings.root);
    if (!p) return;
    await api.saveSettings({ ...snap.settings, root: p });
    await refresh();
    onScan();
  };

  const run = async (fn: () => Promise<void>) => {
    try {
      await fn();
    } catch (e) {
      toast(String(e), "err");
    }
  };

  return (
    <div className="projects-wrap">
      <aside className="sidebar">
        <button
          className={`side-item ${cat === "全部" ? "active" : ""}`}
          onClick={() => setCat("全部")}
        >
          <span>全部项目</span>
          <span className="side-n">{projects.length}</span>
        </button>
        <button
          className={`side-item ${cat === "待整理" ? "active" : ""}`}
          onClick={() => setCat("待整理")}
        >
          <span>待整理</span>
          <span className="side-n">{pending.length}</span>
        </button>
        <div className="side-sep" />
        {projects.some((p) => !p.category) && (
          <button
            className={`side-item ${cat === "未分类" ? "active" : ""}`}
            onClick={() => setCat("未分类")}
          >
            <span>未分类</span>
            <span className="side-n">{counts.get("") ?? 0}</span>
          </button>
        )}
        {snap.projectCategories.length === 0 && projects.length > 0 && (
          <div className="side-note">还没有分组，AI 整理时会按你的项目自动创建</div>
        )}
        {snap.projectCategories.map((c) => (
          <button
            key={c}
            className={`side-item ${cat === c ? "active" : ""}`}
            onClick={() => setCat(c)}
          >
            <span>{c}</span>
            <span className="side-n">{counts.get(c) ?? 0}</span>
          </button>
        ))}
      </aside>

      <div className="proj-main">
        <div className="proj-toolbar">
          <div className="proj-stats">
            <strong>{projects.length}</strong> 个项目 · 已有 README{" "}
            {projects.filter((p) => p.hasReadme).length}
            {missingReadme.length ? ` · 缺 ${missingReadme.length}` : ""}
            {staleReadme.length ? ` · 待刷新 ${staleReadme.length}` : ""}
          </div>
          <div className="toolbar-actions">
            <button
              className="btn"
              onClick={() => {
                setSortBy(sortBy === "time" ? "name" : "time");
              }}
            >
              {sortBy === "time" ? "按修改时间" : "按名称"}
            </button>
            <button className="btn" onClick={onScan} disabled={scanning}>
              {scanning ? "扫描中…" : "重新扫描"}
            </button>
            <button
              className="btn"
              onClick={onReadme}
              disabled={readmeRunning || readmeTodo === 0}
              title="只补缺失的；工作台生成过的会按最新摘要刷新，你手写的 README 不动"
            >
              {readmeRunning ? "生成中…" : `补/刷新 README (${readmeTodo})`}
            </button>
            <button
              className="btn btn-primary"
              onClick={onOrganize}
              disabled={organizing}
              title="读目录树、git、README 和主代码，重新判断分类与用途"
            >
              {organizing ? "AI 分析中…" : `AI 整理 (${pending.length})`}
            </button>
          </div>
        </div>

        {projects.length > 0 && snap.projectCategories.length === 0 && (
          <div className="banner">
            <span>还没有项目分组。点「AI 整理」会按你的项目自动建立分类。</span>
            <button className="btn btn-sm btn-primary" onClick={onOrganize} disabled={organizing}>
              AI 整理
            </button>
          </div>
        )}

        {staleReadme.length > 0 && !readmeRunning && (
          <div className="banner">
            <span>
              {staleReadme.length} 个项目的 README 待刷新
            </span>
            <button className="btn btn-sm btn-primary" onClick={onReadme}>
              刷新 README
            </button>
          </div>
        )}

        {projects.length === 0 ? (
          <div className="empty">
            <div className="empty-title">还没有项目</div>
            <div className="empty-desc">
              {snap.settings.root ? "扫描目录里的项目" : "先选择放项目的目录"}
            </div>
            {!snap.settings.root && (
              <button className="btn btn-primary" onClick={() => void chooseRoot()}>
                选择目录
              </button>
            )}
            <button className="btn" onClick={onScan} disabled={!snap.settings.root}>
              扫描项目
            </button>
          </div>
        ) : (
          <div className="rows">
            {list.map((p) => (
              <div
                className={`row ${p.status === "missing" ? "row-missing" : ""}`}
                key={p.id}
                onContextMenu={(e) => {
                  e.preventDefault();
                  setMenu({ x: e.clientX, y: e.clientY, p });
                }}
              >
                <div className="row-body">
                  <div className="row-title">
                    <span className="row-name">{p.name}</span>
                    <span className="tag tag-soft">{p.category || "未分类"}</span>
                    {p.status === "new" && <span className="tag tag-new">新</span>}
                    {p.status === "missing" && <span className="tag tag-warn">找不到目录</span>}
                    {p.generatedReadme && <span className="tag tag-gen">README 由工作台生成</span>}
                    {p.humanEdited && <span className="tag">已手改</span>}
                  </div>
                  <div className="row-summary">
                    {p.summary || <span className="muted">还没有摘要</span>}
                  </div>
                  <div className="row-tags">
                    {p.tech.slice(0, 2).map((t) => (
                      <span className="tag" key={t}>
                        {t}
                      </span>
                    ))}
                    {p.tags.slice(0, 3).map((t) => (
                      <span className="tag tag-soft" key={t}>
                        #{t}
                      </span>
                    ))}
                    <span className="row-path">{p.path}</span>
                  </div>
                </div>
                <div className="row-side">
                  <span className="row-date">{fmtDate(p.lastModified)}</span>
                  <div className="row-actions">
                    <button
                      className="icon-btn"
                      title="打开目录"
                      onClick={() => run(async () => api.openPath(p.path))}
                    >
                      <svg viewBox="0 0 20 20" width="15" height="15">
                        <path
                          d="M2.5 6.2c0-.8.6-1.4 1.4-1.4h3.3l1.5 1.7h7.4c.8 0 1.4.6 1.4 1.4v7.2c0 .8-.6 1.4-1.4 1.4H3.9c-.8 0-1.4-.6-1.4-1.4V6.2z"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="1.4"
                          strokeLinejoin="round"
                        />
                      </svg>
                    </button>
                    <button
                      className="icon-btn"
                      title="用 VSCode 打开"
                      onClick={() => run(async () => api.openVscode(p.path))}
                    >
                      <svg viewBox="0 0 20 20" width="15" height="15">
                        <path
                          d="M6.6 5.4L12 10l-5.4 4.6M13.4 14.6H16"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="1.5"
                          strokeLinecap="round"
                          strokeLinejoin="round"
                        />
                      </svg>
                    </button>
                    <button
                      className="icon-btn"
                      title="在此开终端"
                      onClick={() => run(async () => api.openTerminal(p.path))}
                    >
                      <svg viewBox="0 0 20 20" width="15" height="15">
                        <rect
                          x="2.6"
                          y="4"
                          width="14.8"
                          height="12"
                          rx="2.2"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="1.4"
                        />
                        <path
                          d="M6 8.2l2.2 1.9L6 12M10.4 12h3.2"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="1.4"
                          strokeLinecap="round"
                        />
                      </svg>
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          items={[
            { label: "打开目录", onClick: () => run(async () => api.openPath(menu.p.path)) },
            {
              label: "编辑摘要 / 分类",
              onClick: () => {
                setEditing(menu.p);
                setEditSummary(menu.p.summary);
                setEditCat(menu.p.category);
              },
            },
            {
              label: menu.p.hasReadme ? "已有 README（打开看看）" : "生成 README",
              onClick: () =>
                run(async () => {
                  if (menu.p.hasReadme) {
                    await api.openPath(`${menu.p.path}\\README.md`);
                  } else {
                    const r = await api.generateReadmes([menu.p.id]);
                    await refresh();
                    toast(r.written ? "README 已生成" : r.errors[0] ?? "没有生成");
                  }
                }),
            },
            {
              label: "用 AI 重新整理这一条",
              onClick: () =>
                run(async () => {
                  await api.aiAnalyze({ ids: [menu.p.id] });
                  await refresh();
                  toast("这一条已重新整理");
                }),
            },
            {
              label: "从列表隐藏（不动文件）",
              danger: true,
              onClick: () =>
                run(async () => {
                  await api.updateProject(menu.p.id, { ignored: true });
                  await refresh();
                  toast(`已隐藏「${menu.p.name}」`);
                }),
            },
          ]}
        />
      )}

      {editing && (
        <Sheet title={`编辑「${editing.name}」`} onClose={() => setEditing(null)} wide>
          <label className="label">一句话说明</label>
          <textarea
            className="field field-area"
            value={editSummary}
            rows={3}
            onChange={(e) => setEditSummary(e.target.value)}
            placeholder="这个项目是做什么的、给谁用、现在什么状态"
          />
          <label className="label">分类</label>
          <div className="cat-pick">
            {snap.projectCategories.map((c) => (
              <button
                key={c}
                className={`chip ${c === editCat ? "active" : ""}`}
                onClick={() => setEditCat(c)}
              >
                {c}
              </button>
            ))}
            <button
              className={`chip ${editCat === "" ? "active" : ""}`}
              onClick={() => setEditCat("")}
            >
              未分类
            </button>
          </div>
          <div className="row-inline" style={{ marginTop: 8 }}>
            <input
              className="field"
              placeholder="新建分组名"
              value={newCat}
              onChange={(e) => setNewCat(e.target.value)}
            />
            <button
              className="btn"
              disabled={!newCat.trim()}
              onClick={() =>
                run(async () => {
                  const name = newCat.trim();
                  await api.addCategory("project", name);
                  await refresh();
                  setEditCat(name);
                  setNewCat("");
                })
              }
            >
              新建
            </button>
          </div>
          <div className="sheet-foot">
            <button className="btn" onClick={() => setEditing(null)}>
              取消
            </button>
            <button
              className="btn btn-primary"
              onClick={() =>
                run(async () => {
                  await api.updateProject(editing.id, {
                    summary: editSummary,
                    category: editCat,
                  });
                  await refresh();
                  setEditing(null);
                  toast("已保存（以后 AI 整理不会覆盖你改过的内容）");
                })
              }
            >
              保存
            </button>
          </div>
        </Sheet>
      )}
    </div>
  );
}
