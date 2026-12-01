import { useMemo } from "react";
import type { Snapshot } from "../lib/types";
import { api } from "../lib/api";
import { usageWeight } from "../lib/search";
import { AppIcon } from "../components/AppIcon";

interface Props {
  snap: Snapshot;
  refresh: () => Promise<void>;
  toast: (text: string, kind?: "ok" | "err") => void;
  onOpenSuggestions: () => void;
  onOpenSettings: () => void;
  onOrganize: () => void;
  organizing: boolean;
  onLaunch: (id: string) => Promise<void>;
}

function timeAgo(ts: number): string {
  if (!ts) return "还没用过";
  const diff = Date.now() - ts;
  const min = Math.floor(diff / 60000);
  if (min < 1) return "刚刚";
  if (min < 60) return `${min} 分钟前`;
  const h = Math.floor(min / 60);
  if (h < 24) return `${h} 小时前`;
  const d = Math.floor(h / 24);
  if (d < 30) return `${d} 天前`;
  return `${Math.floor(d / 30)} 个月前`;
}

function greeting(): string {
  const h = new Date().getHours();
  if (h < 6) return "夜深了";
  if (h < 11) return "早上好";
  if (h < 14) return "中午好";
  if (h < 18) return "下午好";
  return "晚上好";
}

function dateText(): string {
  const d = new Date();
  const week = ["日", "一", "二", "三", "四", "五", "六"][d.getDay()];
  return `${d.getMonth() + 1} 月 ${d.getDate()} 日 · 星期${week}`;
}

export function OverviewView({
  snap,
  refresh,
  toast,
  onOpenSuggestions,
  onOpenSettings,
  onOrganize,
  organizing,
  onLaunch,
}: Props) {
  const visible = snap.apps.filter((a) => !a.hidden);
  const uncategorized = visible.filter((a) => a.category === "其它");
  const pending = snap.suggestions;
  const hasKey = snap.settings.apiKey.trim().length > 0;

  const recommend = useMemo(() => {
    return [...visible]
      .map((a) => ({ a, w: usageWeight(a.launchCount, a.lastUsed) + (a.pinned ? 100 : 0) }))
      .filter((x) => x.w > 0)
      .sort((x, y) => y.w - x.w)
      .slice(0, 6)
      .map((x) => x.a);
  }, [visible]);

  const recent = useMemo(() => {
    return visible
      .filter((a) => a.lastUsed > 0)
      .sort((x, y) => y.lastUsed - x.lastUsed)
      .slice(0, 6);
  }, [visible]);

  const newProjects = snap.projects.filter((p) => !p.ignored && (p.status === "new" || !p.summary));
  const recentProjects = useMemo(
    () =>
      snap.projects
        .filter((p) => !p.ignored && p.status !== "missing")
        .sort((a, b) => b.lastModified - a.lastModified)
        .slice(0, 4),
    [snap.projects]
  );

  const agentState = (() => {
    if (pending.length > 0) {
      return {
        title: `管家有 ${pending.length} 条建议等你确认`,
        desc: pending[0].kind.startsWith("new_")
          ? `想给「${pending[0].targetName}」新建分组「${pending[0].suggested}」`
          : `建议把「${pending[0].targetName}」归到「${pending[0].suggested}」`,
        action: "查看建议",
        onClick: onOpenSuggestions,
        tone: "busy" as const,
      };
    }
    if (!hasKey) {
      return {
        title: "管家还没接通 DeepSeek",
        desc: "填写 API Key 后可自动整理",
        action: "去设置",
        onClick: onOpenSettings,
        tone: "idle" as const,
      };
    }
    if (uncategorized.length > 0) {
      return {
        title: `${uncategorized.length} 个软件还没归类`,
        desc: "根据软件信息给出分组建议",
        action: organizing ? "整理中…" : "让管家整理",
        onClick: onOrganize,
        tone: "todo" as const,
      };
    }
    return {
      title: "一切都整齐",
      desc: "没有待确认的建议",
      action: "再检查一遍",
      onClick: () => toast("暂时没有需要处理的项"),
      tone: "done" as const,
    };
  })();

  return (
    <div className="view overview">
      <div className="hero">
        <div>
          <h2 className="hero-title">{greeting()}</h2>
          <p className="hero-sub">{dateText()}</p>
        </div>
        <div className="hero-stats">
          <div className="stat">
            <span className="stat-n">{visible.length}</span>
            <span className="stat-l">软件</span>
          </div>
          <div className="stat-sep" />
          <div className="stat">
            <span className="stat-n">{snap.projects.length}</span>
            <span className="stat-l">项目</span>
          </div>
          <div className="stat-sep" />
          <div className="stat">
            <span className={`stat-n ${pending.length ? "warn" : ""}`}>{pending.length}</span>
            <span className="stat-l">管家建议</span>
          </div>
        </div>
      </div>

      <section className={`agent-card tone-${agentState.tone}`}>
        <div className="agent-avatar">
          <svg viewBox="0 0 28 28" width="22" height="22">
            <path
              d="M14 3.6l2.2 4.7 5.1.7-3.7 3.6.9 5.1-4.5-2.4-4.5 2.4.9-5.1L6.7 9l5.1-.7L14 3.6z"
              fill="currentColor"
              opacity="0.92"
            />
            <circle cx="21.5" cy="21.5" r="3.2" fill="currentColor" opacity="0.55" />
          </svg>
        </div>
        <div className="agent-text">
          <div className="agent-title">{agentState.title}</div>
          <div className="agent-desc">{agentState.desc}</div>
        </div>
        <button
          className="agent-btn"
          onClick={agentState.onClick}
          disabled={organizing}
        >
          {agentState.action}
        </button>
      </section>

      <section className="section">
        <div className="section-head">
          <h3>推荐软件</h3>
          <span className="section-desc">
            {recommend.length ? "按你打开的频率排" : "打开几次软件后，这里会自动排出来"}
          </span>
        </div>
        {recommend.length === 0 ? (
          <div className="hint-card">暂无使用记录</div>
        ) : (
          <div className="grid grid-freq">
            {recommend.map((a) => (
              <button
                key={a.id}
                className="card"
                onClick={async () => {
                  await onLaunch(a.id);
                  setTimeout(() => void refresh(), 500);
                }}
              >
                <AppIcon name={a.name} icon={a.icon} size={38} />
                <span className="card-text">
                  <span className="card-name">{a.name}</span>
                  <span className="card-meta">{a.launchCount} 次 · {a.category}</span>
                </span>
              </button>
            ))}
          </div>
        )}
      </section>

      <div className="two-col">
        <section className="section">
          <div className="section-head">
            <h3>最近打开</h3>
          </div>
          {recent.length === 0 ? (
            <div className="hint-card">还没有记录</div>
          ) : (
            <div className="mini-list">
              {recent.map((a) => (
                <button
                  key={a.id}
                  className="mini-row"
                  onClick={async () => {
                    await onLaunch(a.id);
                    setTimeout(() => void refresh(), 500);
                  }}
                >
                  <AppIcon name={a.name} icon={a.icon} size={26} />
                  <span className="mini-name">{a.name}</span>
                  <span className="mini-time">{timeAgo(a.lastUsed)}</span>
                </button>
              ))}
            </div>
          )}
        </section>

        <section className="section">
          <div className="section-head">
            <h3>项目</h3>
            <span className="section-desc">{newProjects.length} 个待整理</span>
          </div>
          <div className="mini-list">
            {recentProjects.map((p) => (
              <button
                key={p.id}
                className="mini-row"
                onClick={() => void api.openPath(p.path)}
                title={p.path}
              >
                <span className="mini-folder">
                  <svg viewBox="0 0 20 20" width="15" height="15">
                    <path
                      d="M2.6 6.3c0-.8.6-1.4 1.4-1.4h3.2l1.5 1.7h7.3c.8 0 1.4.6 1.4 1.4v7c0 .8-.6 1.4-1.4 1.4H4c-.8 0-1.4-.6-1.4-1.4V6.3z"
                      fill="currentColor"
                    />
                  </svg>
                </span>
                <span className="mini-name">{p.name}</span>
                <span className="mini-time">{p.summary ? p.category : "待整理"}</span>
              </button>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
