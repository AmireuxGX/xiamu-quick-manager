import type { AppItem, ProjectItem } from "./types";
import { subsequence, toFullPinyin, toInitials } from "./pinyin";

export interface SearchHit {
  kind: "app" | "project";
  id: string;
  name: string;
  sub: string;
  score: number;
  /** 命中原因：名字以外的匹配来源 */
  why?: string;
  app?: AppItem;
  project?: ProjectItem;
}

/** 用频率权重：次数 × 时间衰减（半衰期 14 天） */
export function usageWeight(count: number, lastUsed: number): number {
  if (!count) return 0;
  const days = lastUsed ? (Date.now() - lastUsed) / 86400000 : 365;
  const decay = Math.pow(0.5, Math.max(0, days) / 14);
  return count * (0.35 + 0.65 * decay);
}

interface Scored {
  score: number;
  why?: string;
}

/** 名字 / 路径的基础分（支持全拼与首字母） */
function scoreBase(name: string, path: string, q: string): Scored {
  const nl = name.toLowerCase();
  const initials = toInitials(name);
  const full = toFullPinyin(name);
  const pl = path.toLowerCase();

  if (nl.startsWith(q)) return { score: 1000 };
  if (initials.startsWith(q)) return { score: 940 };
  if (full.startsWith(q)) return { score: 900 };
  if (nl.includes(q)) return { score: 820 };
  if (initials.includes(q)) return { score: 760 };
  if (full.includes(q)) return { score: 700 };
  if (pl.includes(q)) return { score: 520 };
  if (q.length >= 4 && subsequence(initials, q)) return { score: 300 };
  return { score: 0 };
}

function scoreProject(p: ProjectItem, q: string): Scored {
  const base = scoreBase(p.name, p.path, q);
  if (base.score >= 700) return base;

  // 标签（AI 生成的短标签，通常最能概括用途）
  for (const tag of p.tags) {
    const t = tag.toLowerCase();
    if (t.includes(q)) return { score: 780, why: `#${tag}` };
  }

  // 一句话介绍
  if (p.summary && p.summary.toLowerCase().includes(q)) {
    return { score: base.score > 0 ? Math.max(base.score, 660) : 660, why: "介绍" };
  }

  // 技术栈
  const tech = p.tech.join(" ").toLowerCase();
  if (tech && tech.includes(q)) {
    return { score: base.score > 0 ? Math.max(base.score, 450) : 450, why: "技术栈" };
  }

  // 分类
  if (p.category.toLowerCase().includes(q)) {
    return { score: base.score > 0 ? Math.max(base.score, 400) : 400, why: "分类" };
  }

  return base;
}

function scoreApp(a: AppItem, q: string): Scored {
  const base = scoreBase(a.name, a.path, q);
  if (base.score > 0) return base;
  if (a.category.toLowerCase().includes(q)) return { score: 400, why: "分类" };
  return base;
}

export function searchAll(
  apps: AppItem[],
  projects: ProjectItem[],
  rawQuery: string
): SearchHit[] {
  const q = rawQuery.trim().toLowerCase().replace(/\s+/g, "");
  if (!q) return [];
  const hits: SearchHit[] = [];

  for (const a of apps) {
    if (a.hidden) continue;
    const r = scoreApp(a, q);
    if (!r.score) continue;
    let s = r.score + Math.min(usageWeight(a.launchCount, a.lastUsed), 60);
    if (a.pinned) s += 120;
    hits.push({
      kind: "app",
      id: a.id,
      name: a.name,
      sub: a.category + (a.launchCount ? ` · 已用 ${a.launchCount} 次` : ""),
      score: s,
      why: r.why,
      app: a,
    });
  }

  for (const p of projects) {
    if (p.ignored) continue;
    const r = scoreProject(p, q);
    if (!r.score) continue;
    hits.push({
      kind: "project",
      id: p.id,
      name: p.name,
      sub: p.summary || p.category,
      score: r.score + 30,
      why: r.why,
      project: p,
    });
  }

  hits.sort((x, y) => y.score - x.score || x.name.localeCompare(y.name, "zh-CN"));
  return hits;
}
