import { useMemo, useState } from "react";
import type { Snapshot } from "../lib/types";
import { Sheet } from "../components/Sheet";

export interface ProjectOrganizeStart {
  mode: "pending" | "picked" | "all";
  categories: string[];
  restructure: boolean;
}

interface Props {
  snap: Snapshot;
  onClose: () => void;
  onStart: (req: ProjectOrganizeStart) => Promise<void>;
  organizing: boolean;
}

export function ProjectsOrganizeSheet({ snap, onClose, onStart, organizing }: Props) {
  const projects = snap.projects.filter((p) => !p.ignored && p.status !== "missing");
  const pending = projects.filter((p) => p.status === "new" || !p.summary).length;
  const counts = useMemo(() => {
    const m = new Map<string, number>();
    for (const p of projects) m.set(p.category, (m.get(p.category) ?? 0) + 1);
    return m;
  }, [projects]);

  const [mode, setMode] = useState<"pending" | "picked" | "all">(
    pending > 0 ? "pending" : "all"
  );
  const [picked, setPicked] = useState<string[]>([]);
  const [restructure, setRestructure] = useState(false);

  const toggle = (c: string) =>
    setPicked((prev) => (prev.includes(c) ? prev.filter((x) => x !== c) : [...prev, c]));

  const pickedCount = picked.reduce((n, c) => n + (counts.get(c) ?? 0), 0);

  const start = async () => {
    if (mode === "picked" && picked.length === 0) return;
    await onStart({ mode, categories: mode === "picked" ? picked : [], restructure });
  };

  const canStart = !organizing && (mode !== "picked" || picked.length > 0);

  return (
    <Sheet title="AI 整理项目" onClose={onClose} wide>
      <div className="org-hint">读取目录结构、git 信息和关键代码片段。</div>

      <div className="org-section-title">整理范围</div>
      <button
        className={`org-row ${mode === "pending" ? "active" : ""}`}
        onClick={() => setMode("pending")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">只处理待整理</span>
          <span className="org-desc">{pending} 个项目还没有摘要或标着「新」</span>
        </span>
      </button>

      <button
        className={`org-row ${mode === "picked" ? "active" : ""}`}
        onClick={() => setMode("picked")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">指定分类重新分析</span>
          <span className="org-desc">觉得哪一类分错了就勾上，可多选</span>
        </span>
      </button>

      {mode === "picked" && (
        <div className="org-pick">
          <div className="cat-pick">
            {snap.projectCategories.map((c) => (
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
            {picked.length
              ? `将重排 ${picked.length} 个分类、共 ${pickedCount} 个项目`
              : "至少勾一个分类"}
          </div>
        </div>
      )}

      <button
        className={`org-row ${mode === "all" ? "active" : ""}`}
        onClick={() => setMode("all")}
      >
        <span className="org-radio" />
        <span className="org-text">
          <span className="org-name">全部项目重新分析</span>
          <span className="org-desc">{projects.length} 个项目全部重新判断，消耗较多 token</span>
        </span>
      </button>

      <div className="org-section-title">附带动作</div>
      <label className="org-row org-toggle">
        <span className="org-text">
          <span className="org-name">同时体检项目分组</span>
          <span className="org-desc">
            让 AI 检查重复的项目分组、名字不合适的、空分组、缺的常用分组；合并/改名/删除/新建都要你点确认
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
          {organizing ? "分析中…" : "开始分析"}
        </button>
      </div>
    </Sheet>
  );
}
