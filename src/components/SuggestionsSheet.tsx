import { useState } from "react";
import type { AppItem, Suggestion } from "../lib/types";
import { Sheet } from "../components/Sheet";
import { AppIcon } from "../components/AppIcon";

interface Props {
  suggestions: Suggestion[];
  apps: AppItem[];
  categories: string[];
  onClose: () => void;
  onResolve: (id: string, action: "apply" | "create" | "other" | "dismiss") => Promise<void>;
  onResolveCustom: (id: string, category: string) => Promise<void>;
  onApplyCategory: (id: string) => Promise<void>;
  onApplyAll: () => Promise<void>;
  organizing: boolean;
  onOrganize: () => void;
}

export function SuggestionsSheet({
  suggestions,
  apps,
  categories,
  onClose,
  onResolve,
  onResolveCustom,
  onApplyCategory,
  onApplyAll,
  organizing,
  onOrganize,
}: Props) {
  const [busyId, setBusyId] = useState<string | null>(null);
  const [busyAll, setBusyAll] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [customName, setCustomName] = useState("");

  const run = async (id: string, action: "apply" | "create" | "other" | "dismiss") => {
    setBusyId(id);
    try {
      await onResolve(id, action);
    } finally {
      setBusyId(null);
    }
  };

  const runCustom = async (id: string, category: string) => {
    if (!category.trim()) return;
    setBusyId(id);
    try {
      await onResolveCustom(id, category.trim());
      setEditingId(null);
      setCustomName("");
    } finally {
      setBusyId(null);
    }
  };

  const isCatOp = (k: string) => k.startsWith("category_") || k.startsWith("projcat_");
  const catOps = suggestions.filter((s) => isCatOp(s.kind));
  const newOnes = suggestions.filter((s) => s.kind.startsWith("new_"));
  const plain = suggestions.filter(
    (s) => !s.kind.startsWith("new_") && !isCatOp(s.kind)
  );

  const catLabel = (s: Suggestion): { title: string; tone: string } => {
    const k = s.kind.replace(/^projcat_/, "").replace(/^category_/, "");
    switch (k) {
      case "merge":
        return { title: `「${s.current}」合并到「${s.suggested}」`, tone: "merge" };
      case "rename":
        return { title: `「${s.current}」改名为「${s.suggested}」`, tone: "rename" };
      case "delete":
        return { title: `删除分组「${s.current}」`, tone: "delete" };
      default:
        return { title: `新建分组「${s.suggested}」`, tone: "create" };
    }
  };

  const iconOf = (id: string) => {
    const a = apps.find((x) => x.id === id);
    return a ? { name: a.name, icon: a.icon } : { name: "?", icon: null };
  };

  const picker = (s: Suggestion) => (
    <div className="sug-picker">
      <div className="sug-picker-title">改到哪个分组？</div>
      <div className="cat-pick">
        {categories.map((c) => (
          <button
            key={c}
            className={`chip ${c === s.suggested ? "active" : ""}`}
            disabled={busyId === s.id}
            onClick={() => void runCustom(s.id, c)}
          >
            {c}
          </button>
        ))}
      </div>
      <div className="row-inline" style={{ marginTop: 6 }}>
        <input
          className="field field-sm"
          placeholder="或者新建一个分组名"
          value={customName}
          onChange={(e) => setCustomName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") void runCustom(s.id, customName);
          }}
        />
        <button
          className="btn btn-sm"
          disabled={busyId === s.id || !customName.trim()}
          onClick={() => void runCustom(s.id, customName)}
        >
          新建并归入
        </button>
        <button className="btn btn-sm" onClick={() => setEditingId(null)}>
          收起
        </button>
      </div>
    </div>
  );

  const rowActions = (s: Suggestion) => (
    <div className="sug-actions">
      <button
        className={`icon-btn ${editingId === s.id ? "on" : ""}`}
        title="改到其它分组"
        disabled={busyId === s.id}
        onClick={() => {
          setEditingId(editingId === s.id ? null : s.id);
          setCustomName("");
        }}
      >
        <svg viewBox="0 0 16 16" width="13" height="13">
          <path
            d="M3 8h10M9.6 4.6L13 8l-3.4 3.4"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </button>
    </div>
  );

  return (
    <Sheet
      title={`管家建议${suggestions.length ? ` · ${suggestions.length}` : ""}`}
      onClose={onClose}
      wide
    >
      {suggestions.length === 0 ? (
        <div className="empty" style={{ padding: "28px 0" }}>
          <div className="empty-title">没有待处理的事</div>
          <div className="empty-desc">
            {organizing ? "正在检查…" : "没有待确认的建议"}
          </div>
          <button className="btn btn-primary" onClick={onOrganize} disabled={organizing}>
            {organizing ? "检查中…" : "重新检查"}
          </button>
        </div>
      ) : (
        <>
          {catOps.length > 0 && (
            <div className="sug-group-title">分组结构建议（要你确认才动）</div>
          )}
          {catOps.map((s) => {
            const lb = catLabel(s);
            return (
              <div className="sug-item" key={s.id}>
                <div className="sug-row">
                  <span className={`cat-op-icon ${lb.tone}`}>
                    {lb.tone === "merge"
                      ? "合"
                      : lb.tone === "rename"
                        ? "名"
                        : lb.tone === "delete"
                          ? "删"
                          : "新"}
                  </span>
                  <div className="sug-text">
                    <div className="sug-title">{lb.title}</div>
                    <div className="sug-sub">{s.reason || "AI 认为这样更清楚"}</div>
                  </div>
                  <div className="sug-actions">
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={busyId === s.id}
                      onClick={async () => {
                        setBusyId(s.id);
                        try {
                          await onApplyCategory(s.id);
                        } finally {
                          setBusyId(null);
                        }
                      }}
                    >
                      应用
                    </button>
                    <button
                      className="icon-btn"
                      title="忽略"
                      onClick={() => void run(s.id, "dismiss")}
                    >
                      <svg viewBox="0 0 12 12" width="12" height="12">
                        <path
                          d="M3 3l6 6M9 3l-6 6"
                          stroke="currentColor"
                          strokeWidth="1.5"
                          strokeLinecap="round"
                        />
                      </svg>
                    </button>
                  </div>
                </div>
              </div>
            );
          })}

          {newOnes.length > 0 && <div className="sug-group-title">想新建分组（需要你点头）</div>}
          {newOnes.map((s) => (
            <div className="sug-item" key={s.id}>
              <div className="sug-row">
                <AppIcon name={iconOf(s.targetId).name} icon={iconOf(s.targetId).icon} size={30} />
                <div className="sug-text">
                  <div className="sug-title">
                    {s.targetName}
                    <span className="arrow">→</span>
                    <span className="sug-new">新建「{s.suggested}」</span>
                  </div>
                  <div className="sug-sub">{s.reason || "现有分组都不太合适"}</div>
                </div>
                <div className="sug-actions">
                  <button
                    className="btn btn-sm"
                    disabled={busyId === s.id}
                    onClick={() => void run(s.id, "create")}
                  >
                    新建并归入
                  </button>
                  <button
                    className="btn btn-sm"
                    disabled={busyId === s.id}
                    onClick={() => void run(s.id, "other")}
                  >
                    归到其它
                  </button>
                  {rowActions(s)}
                  <button
                    className="icon-btn"
                    title="忽略"
                    onClick={() => void run(s.id, "dismiss")}
                  >
                    <svg viewBox="0 0 12 12" width="12" height="12">
                      <path
                        d="M3 3l6 6M9 3l-6 6"
                        stroke="currentColor"
                        strokeWidth="1.5"
                        strokeLinecap="round"
                      />
                    </svg>
                  </button>
                </div>
              </div>
              {editingId === s.id && picker(s)}
            </div>
          ))}

          {plain.length > 0 && (
            <div className="sug-group-title">
              归类建议
              <button
                className="btn btn-sm"
                disabled={busyAll}
                onClick={async () => {
                  setBusyAll(true);
                  try {
                    await onApplyAll();
                  } finally {
                    setBusyAll(false);
                  }
                }}
              >
                全部应用
              </button>
            </div>
          )}
          {plain.map((s) => (
            <div className="sug-item" key={s.id}>
              <div className="sug-row">
                <AppIcon name={iconOf(s.targetId).name} icon={iconOf(s.targetId).icon} size={30} />
                <div className="sug-text">
                  <div className="sug-title">
                    {s.targetName}
                    <span className="arrow">→</span>
                    <span className="sug-cat">{s.suggested}</span>
                  </div>
                  <div className="sug-sub">
                    {s.current ? `现在在「${s.current}」` : ""}
                    {s.current && s.reason ? " · " : ""}
                    {s.reason}
                  </div>
                </div>
                <div className="sug-actions">
                  <button
                    className="btn btn-sm btn-primary"
                    disabled={busyId === s.id}
                    onClick={() => void run(s.id, "apply")}
                  >
                    应用
                  </button>
                  {rowActions(s)}
                  <button
                    className="icon-btn"
                    title="忽略"
                    onClick={() => void run(s.id, "dismiss")}
                  >
                    <svg viewBox="0 0 12 12" width="12" height="12">
                      <path
                        d="M3 3l6 6M9 3l-6 6"
                        stroke="currentColor"
                        strokeWidth="1.5"
                        strokeLinecap="round"
                      />
                    </svg>
                  </button>
                </div>
              </div>
              {editingId === s.id && picker(s)}
            </div>
          ))}
        </>
      )}
    </Sheet>
  );
}
