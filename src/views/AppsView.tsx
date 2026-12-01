import { useMemo, useState } from "react";
import type { AppItem, Snapshot } from "../lib/types";
import { api } from "../lib/api";
import { usageWeight } from "../lib/search";
import { AppIcon } from "../components/AppIcon";
import { ContextMenu } from "../components/ContextMenu";
import { Sheet } from "../components/Sheet";

interface Props {
  snap: Snapshot;
  refresh: () => Promise<void>;
  toast: (text: string, kind?: "ok" | "err") => void;
  scanning: boolean;
  setScanning: (v: boolean) => void;
  onOrganize: () => void;
}

function sortApps(list: AppItem[]): AppItem[] {
  return [...list].sort((a, b) => {
    if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
    if (b.launchCount !== a.launchCount) return b.launchCount - a.launchCount;
    return a.name.localeCompare(b.name, "zh-CN");
  });
}

export function AppsView({ snap, refresh, toast, scanning, setScanning, onOrganize }: Props) {
  const [filter, setFilter] = useState<string>("全部");
  const [menu, setMenu] = useState<{ x: number; y: number; app: AppItem } | null>(null);
  const [renaming, setRenaming] = useState<AppItem | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [catTarget, setCatTarget] = useState<AppItem | null>(null);
  const [adding, setAdding] = useState(false);
  const [addPath, setAddPath] = useState("");
  const [addName, setAddName] = useState("");

  const visible = useMemo(() => snap.apps.filter((a) => !a.hidden), [snap.apps]);
  const hiddenList = useMemo(() => snap.apps.filter((a) => a.hidden), [snap.apps]);

  const groups = useMemo(() => {
    const map = new Map<string, AppItem[]>();
    for (const c of snap.appCategories) map.set(c, []);
    for (const a of visible) {
      if (!map.has(a.category)) map.set(a.category, []);
      map.get(a.category)!.push(a);
    }
    return snap.appCategories
      .map((c) => ({ category: c, apps: sortApps(map.get(c) ?? []) }))
      .filter((g) => g.apps.length > 0);
  }, [visible, snap.appCategories]);

  const frequent = useMemo(() => {
    return [...visible]
      .map((a) => ({ a, w: usageWeight(a.launchCount, a.lastUsed) + (a.pinned ? 100 : 0) }))
      .filter((x) => x.w > 0)
      .sort((x, y) => y.w - x.w)
      .slice(0, 6)
      .map((x) => x.a);
  }, [visible]);

  const launch = async (app: AppItem) => {
    try {
      const r = await api.launch(app.id);
      if (r?.focusedExisting) {
        toast(`「${app.name}」已经在运行，已切到前台`);
      }
      setTimeout(() => {
        void refresh();
      }, 400);
    } catch (e) {
      toast(String(e), "err");
    }
  };

  const onScan = async () => {
    setScanning(true);
    try {
      const r = await api.scanApps();
      await refresh();
      toast(`扫描完成：新增 ${r.added} 个，更新 ${r.updated} 个，共 ${r.total} 个软件`);
    } catch (e) {
      toast(String(e), "err");
    } finally {
      setScanning(false);
    }
  };

  const card = (a: AppItem) => (
    <button
      key={a.id}
      className="card"
      onClick={() => void launch(a)}
      onContextMenu={(e) => {
        e.preventDefault();
        setMenu({ x: e.clientX, y: e.clientY, app: a });
      }}
      title={`${a.path}\n左键启动 · 右键更多`}
    >
      <AppIcon name={a.name} icon={a.icon} size={38} />
      <span className="card-text">
        <span className="card-name">
          {a.pinned ? <span className="pin-dot">•</span> : null}
          {a.name}
        </span>
        <span className="card-meta">
          {a.launchCount > 0 ? `${a.launchCount} 次` : "还没打开过"}
        </span>
      </span>
    </button>
  );

  const showAll = filter === "全部";

  return (
    <div className="view">
      <div className="toolbar">
        <div className="chips">
          <button
            className={`chip ${filter === "全部" ? "active" : ""}`}
            onClick={() => setFilter("全部")}
          >
            全部 <span className="chip-n">{visible.length}</span>
          </button>
          {groups.map((g) => (
            <button
              key={g.category}
              className={`chip ${filter === g.category ? "active" : ""}`}
              onClick={() => setFilter(g.category)}
            >
              {g.category} <span className="chip-n">{g.apps.length}</span>
            </button>
          ))}
          {hiddenList.length > 0 && (
            <button
              className={`chip ${filter === "__hidden__" ? "active" : ""}`}
              onClick={() => setFilter("__hidden__")}
            >
              已隐藏 <span className="chip-n">{hiddenList.length}</span>
            </button>
          )}
        </div>
        <div className="toolbar-actions">
          <button className="btn" onClick={onOrganize}>
            AI 整理
          </button>
          <button className="btn" onClick={() => setAdding(true)}>
            添加软件
          </button>
          <button className="btn" onClick={() => void onScan()} disabled={scanning}>
            {scanning ? "扫描中…" : "重新扫描"}
          </button>
        </div>
      </div>

      {filter === "__hidden__" ? (
        <div className="section">
          <div className="section-head">
            <h3>已隐藏的软件</h3>
          </div>
          <div className="grid">
            {hiddenList.map((a) => (
              <div className="card card-hidden" key={a.id}>
                <AppIcon name={a.name} icon={a.icon} size={38} />
                <span className="card-text">
                  <span className="card-name">{a.name}</span>
                  <span className="card-meta">{a.category}</span>
                </span>
                <button
                  className="mini-btn"
                  onClick={async () => {
                    await api.updateApp(a.id, { hidden: false });
                    await refresh();
                    toast(`已恢复「${a.name}」`);
                  }}
                >
                  恢复
                </button>
              </div>
            ))}
          </div>
        </div>
      ) : (
        <>
          {showAll && frequent.length > 0 && (
            <section className="section">
              <div className="section-head">
                <h3>常用</h3>
                <span className="section-desc">按打开次数和时间自动排序</span>
              </div>
              <div className="grid grid-freq">
                {frequent.map(card)}
              </div>
            </section>
          )}
          {showAll && frequent.length === 0 && (
            <div className="hint-card">
              暂无使用记录
            </div>
          )}

          {(showAll ? groups : groups.filter((g) => g.category === filter)).map((g) => (
            <section className="section" key={g.category}>
              <div className="section-head">
                <h3>{g.category}</h3>
                <span className="section-desc">{g.apps.length} 个</span>
              </div>
              <div className="grid">{g.apps.map(card)}</div>
            </section>
          ))}
        </>
      )}

      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          items={[
            { label: "启动", onClick: () => void launch(menu.app) },
            {
              label: menu.app.pinned ? "取消置顶" : "置顶",
              onClick: async () => {
                await api.updateApp(menu.app.id, { pinned: !menu.app.pinned });
                await refresh();
              },
            },
            {
              label: "改分类",
              onClick: () => setCatTarget(menu.app),
            },
            {
              label: "重命名",
              onClick: () => {
                setRenaming(menu.app);
                setRenameValue(menu.app.name);
              },
            },
            {
              label: "在文件夹中显示",
              onClick: async () => {
                try {
                  await api.reveal(menu.app.path);
                } catch (e) {
                  toast(String(e), "err");
                }
              },
            },
            {
              label: "隐藏",
              onClick: async () => {
                await api.updateApp(menu.app.id, { hidden: true });
                await refresh();
                toast(`已隐藏「${menu.app.name}」，可在「已隐藏」里恢复`);
              },
            },
            {
              label: "从列表移除",
              danger: true,
              onClick: async () => {
                await api.removeApp(menu.app.id);
                await refresh();
                toast(`已移除「${menu.app.name}」（只是从列表删掉，文件没动）`);
              },
            },
          ]}
        />
      )}

      {renaming && (
        <Sheet title="重命名" onClose={() => setRenaming(null)}>
          <input
            className="field"
            value={renameValue}
            autoFocus
            onChange={(e) => setRenameValue(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                void (async () => {
                  await api.updateApp(renaming.id, { name: renameValue });
                  await refresh();
                  setRenaming(null);
                })();
              }
            }}
          />
          <div className="sheet-foot">
            <button className="btn" onClick={() => setRenaming(null)}>
              取消
            </button>
            <button
              className="btn btn-primary"
              onClick={async () => {
                await api.updateApp(renaming.id, { name: renameValue });
                await refresh();
                setRenaming(null);
              }}
            >
              保存
            </button>
          </div>
        </Sheet>
      )}

      {catTarget && (
        <Sheet title={`把「${catTarget.name}」归到`} onClose={() => setCatTarget(null)}>
          <div className="cat-pick">
            {snap.appCategories.map((c) => (
              <button
                key={c}
                className={`chip ${c === catTarget.category ? "active" : ""}`}
                onClick={async () => {
                  await api.updateApp(catTarget.id, { category: c });
                  await refresh();
                  setCatTarget(null);
                  toast(`已归到「${c}」`);
                }}
              >
                {c}
              </button>
            ))}
          </div>
        </Sheet>
      )}

      {adding && (
        <Sheet title="添加软件" onClose={() => setAdding(false)} wide>
          <label className="label">程序路径</label>
          <div className="row-inline">
            <input
              className="field"
              value={addPath}
              placeholder="选择或粘贴 exe 路径"
              onChange={(e) => setAddPath(e.target.value)}
            />
            <button
              className="btn"
              onClick={async () => {
                const p = await api.pickFile(addPath);
                if (p) setAddPath(p);
              }}
            >
              选择…
            </button>
          </div>
          <label className="label">显示名称</label>
          <input
            className="field"
            value={addName}
            onChange={(e) => setAddName(e.target.value)}
          />
          <div className="sheet-foot">
            <button className="btn" onClick={() => setAdding(false)}>
              取消
            </button>
            <button
              className="btn btn-primary"
              onClick={async () => {
                try {
                  await api.addApp(addPath.trim(), addName.trim() || undefined);
                  await refresh();
                  setAdding(false);
                  setAddPath("");
                  setAddName("");
                  toast("已加入工作台");
                } catch (e) {
                  toast(String(e), "err");
                }
              }}
            >
              加入
            </button>
          </div>
        </Sheet>
      )}
    </div>
  );
}
