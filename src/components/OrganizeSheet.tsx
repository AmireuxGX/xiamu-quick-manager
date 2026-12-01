import { useMemo, useState } from "react";
import type { Snapshot } from "../lib/types";
import { Sheet } from "../components/Sheet";

export interface OrganizeStart {
  mode: "uncategorized" | "picked" | "all";
  categories: string[];
  restructure: boolean;
}

interface Props {
  snap: Snapshot;
  onClose: () => void;
  onStart: (req: OrganizeStart) => Promise<void>;
  organizing: boolean;
}

export function OrganizeSheet({ snap, onClose, onStart, organizing }: Props) {
  const visible = snap.apps.filter((a) => !a.hidden);
  const uncategorized = visible.filter((a) => a.category === "其它").length;
  const counts = useMemo(() => {
    const m = new Map<string, number>();
    for (const a of visible) m.set(a.category, (m.get(a.category) ?? 0) + 1);
    return m;
  }, [visible]);

  const [mode, setMode] = useState<"uncategorized" | "picked" | "all">(
    uncategorized > 0 ? "uncategorized" : "all"
  );
  const [picked, setPicked] = useState<string[]>([]);
  const [restructure, setRestructure] = useState(false);

  const toggle = (c: string) =>
    setPicked((prev) => (prev.includes(c) ? prev.filter((x) => x !== c) : [...prev, c]));

  const pickedCount = picked.reduce((n, c) => n + (counts.get(c) ?? 0), 0);
  const total = visible.length;

  const start = async () => {
    if (mode === "picked" && picked.length === 0) return;
    await onStart({
      mode,
      categories: mode === "picked" ? picked : [],
      restructure,
    });
  };

  const canStart = !organizing && (mode !== "picked" || picked.length > 0);

  return (
    <Sheet title="AI 整理" onClose={onClose} wide>
      <div className="org-hint">结合软件信息判断，没把握时联网核对；结果需确认。</div>

      <div className="org-section-title">整理范围</div>
      <button
        className={`org-row ${mode === "uncategorized" ? "active" : ""}`}
        onClick={() => setMode("uncategorized")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">只看未分类</span>
          <span className="org-desc">{uncategorized} 个软件还在「其它」里</span>
        </span>
      </button>

      <button
        className={`org-row ${mode === "picked" ? "active" : ""}`}
        onClick={() => setMode("picked")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">指定分类重新判断</span>
          <span className="org-desc">
            比如觉得「影音娱乐」归得不对，勾上它就重排这一类，可以多选
          </span>
        </span>
      </button>

      {mode === "picked" && (
        <div className="org-pick">
          <div className="cat-pick">
            {snap.appCategories.map((c) => (
              <button
                key={c}
                className={`chip ${picked.includes(c) ? "active" : ""}`}
                onClick={() => toggle(c)}
              >
                {c} <span className="chip-n">{counts.get(c) ?? 0}</span>
              </button>
            ))}
          </div>
          <div className="org-pick-note">
            {picked.length ? `将重排 ${picked.length} 个分类、共 ${pickedCount} 个软件` : "至少勾一个分类"}
          </div>
        </div>
      )}

      <button
        className={`org-row ${mode === "all" ? "active" : ""}`}
        onClick={() => setMode("all")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">全部软件重新分类</span>
          <span className="org-desc">{total} 个软件全部重新判断，消耗较多 token</span>
        </span>
      </button>

      <div className="org-section-title">附带动作</div>
      <label className="org-row org-toggle">
        <span className="org-text">
          <span className="org-name">同时体检分组结构</span>
          <span className="org-desc">
            让 AI 检查重复分组、名字不合适的、空分组、缺的常用分组；合并/改名/删除/新建都要你点确认
          </span>
        </span>
        <span className="switch">
          <input
            type="checkbox"
            checked={restructure}
            onChange={(e) => setRestructure(e.target.checked)}
          />
          <span className="switch-track" />
        </span>
      </label>

      <div className="sheet-foot">
        <button className="btn" onClick={onClose}>
          取消
        </button>
        <button className="btn btn-primary" disabled={!canStart} onClick={() => void start()}>
          {organizing ? "整理中…" : "开始整理"}
        </button>
      </div>
    </Sheet>
  );
}
