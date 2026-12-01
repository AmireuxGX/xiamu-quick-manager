import { useEffect } from "react";
import enMap from "./en-map.json";

export type Lang = "zh-CN" | "en-US";

const dict = enMap as Record<string, string>;
const CJK = /[\u4e00-\u9fff]/;

const ATTRS = ["placeholder", "title", "aria-label", "alt"];

/** 动态文案（含数字/名字）用模式翻译，顺序从具体到宽泛 */
const patterns: Array<[RegExp, string]> = [
  [/^已收录 (\d+) 个软件$/, "Indexed $1 apps"],
  [/^扫描完成：新增 (\d+) 个，共 (\d+) 个$/, "Scan done: $1 new, $2 total"],
  [/^扫描完成：新增 (\d+) 个，共 (\d+) 个，(\d+) 个目录不在了$/, "Scan done: $1 new, $2 total, $3 missing"],
  [/^发现 (\d+) 个新项目，已放进「待整理」$/, "Found $1 new projects, added to To review"],
  [/^管家给了 (\d+) 条建议（(\d+) 个软件 · (\d+) tokens）$/, "Butler suggested $1 items ($2 apps · $3 tokens)"],
  [/^管家看完 (\d+) 个软件，没有要改的$/, "Checked $1 apps, nothing to change"],
  [/^AI 分析完成：(\d+) 个项目，消耗 (\d+) tokens$/, "Analyzed $1 projects · $2 tokens"],
  [/^已更新 (\d+) 个项目，另有 (\d+) 条分组结构建议（(\d+) tokens）$/, "Updated $1 projects, plus $2 group suggestions ($3 tokens)"],
  [/^README 已生成 (\d+) 个，跳过 (\d+) 个已有$/, "README written: $1, skipped: $2"],
  [/^已应用 (\d+) 条归类建议$/, "Applied $1 suggestions"],
  [/^已为 (\d+) 个项目生成 README，跳过 (\d+) 个已有$/, "Generated README for $1 projects, skipped $2"],
  [/^「(.+)」已经在运行，已切到前台$/, "\u201c$1\u201d is already running, brought to front"],
  [/^已加入软件：「(.+)」$/, "Added app: $1"],
  [/^已登记项目：「(.+)」$/, "Added project: $1"],
  [/^已归到「(.+)」$/, "Moved to \u201c$1\u201d"],
  [/^已隐藏「(.+)」，可在「已隐藏」里恢复$/, "Hid \u201c$1\u201d, restore it from Hidden"],
  [/^已恢复「(.+)」$/, "Restored \u201c$1\u201d"],
  [/^已移除「(.+)」（只是从列表删掉，文件没动）$/, "Removed \u201c$1\u201d from the list (files untouched)"],
  [/^已删除「(.+)」，(\d+) 个软件移到「其它」$/, "Deleted \u201c$1\u201d, moved $2 apps to Other"],
  [/^已删除「(.+)」，(\d+) 个项目移到「实验与临时」$/, "Deleted \u201c$1\u201d, moved $2 projects to Sandbox"],
  [/^拿到 (\d+) 个模型$/, "Fetched $1 models"],
  [/^已清除 (\d+) 个由工作台生成的 README$/, "Cleared $1 generated README files"],
  [/^AI 整理中 (\d+)\/(\d+)$/, "Analyzing $1/$2"],
  [/^(\d+) 个软件 · (\d+) 个项目$/, "$1 apps · $2 projects"],
  [/^(\d+) 个软件 · (\d+) 个项目 · (\d+) 条管家建议$/, "$1 apps · $2 projects · $3 suggestions"],
  [/^(\d+) 个软件 · (\d+) 个项目 · (\d+) 条待确认$/, "$1 apps · $2 projects · $3 pending"],
  [/^(\d+) 个项目 · (\d+) 个已有说明$/, "$1 projects · $2 documented"],
  [/^(\d+) 个项目 · (\d+) 个已有说明 · 缺 (\d+)$/, "$1 projects · $2 documented · $3 missing"],
  [/^(\d+) 个待整理$/, "$1 to organize"],
  [/^(\d+) 个软件 · 常用的自动往前排$/, "$1 apps · most used first"],
  [/^补\/刷新 README \((\d+)\)$/, "README ($1)"],
  [/^AI 整理 \((\d+)\)$/, "Organize ($1)"],
  [/^补\/刷新 README$/, "README"],
  [/^AI 整理$/, "Organize"],
  [/^AI 整理中…$/, "Organizing…"],
  [/^为缺失项目生成，工作台生成过的会更新（共 (\d+) 个）$/, "Create missing READMEs and refresh generated ones ($1 total)"],
  [/^v(.+) · 数据保存在本地$/, "v$1 · local storage"],
  [/^(\d+) 月 (\d+) 日 · 星期一$/, "$1/$2 · Monday"],
  [/^(\d+) 月 (\d+) 日 · 星期二$/, "$1/$2 · Tuesday"],
  [/^(\d+) 月 (\d+) 日 · 星期三$/, "$1/$2 · Wednesday"],
  [/^(\d+) 月 (\d+) 日 · 星期四$/, "$1/$2 · Thursday"],
  [/^(\d+) 月 (\d+) 日 · 星期五$/, "$1/$2 · Friday"],
  [/^(\d+) 月 (\d+) 日 · 星期六$/, "$1/$2 · Saturday"],
  [/^(\d+) 月 (\d+) 日 · 星期日$/, "$1/$2 · Sunday"],
  [/^(\d+) 个软件$/, "$1 apps"],
  [/^(\d+) 个项目$/, "$1 projects"],
  [/^(\d+) 个$/, "$1"],
  [/^(\d+) 次$/, "$1 times"],
  [/^(\d+) 次 AI 调用 · 最近一次 还没有调用过$/, "$1 AI calls · last never"],
  [/^(\d+) 次 AI 调用 · 最近一次 (.+)$/, "$1 AI calls · last $2"],
  [/^(.+) · 已用 (\d+) 次$/, "$1 · used $2 times"],
];

function applyPatterns(text: string): string | null {
  for (const [re, rep] of patterns) {
    if (re.test(text)) return text.replace(re, rep);
  }
  return null;
}

export function translate(text: string): string {
  if (!text || !CJK.test(text)) return text;
  const exact = dict[text];
  if (exact) return exact;
  const patterned = applyPatterns(text);
  if (patterned) return patterned;
  return text;
}

/** 叶子元素（只有文本、没有子元素）：整段翻译，能处理 JSX 里被拆成多个文本节点的动态串 */
function translateLeaf(el: Element): void {
  if (el.children.length > 0) return;
  const raw = el.textContent ?? "";
  const text = raw.trim();
  if (!text || !CJK.test(text)) return;
  const out = translate(text);
  if (out !== text) el.textContent = out;
}

function translateTextNode(node: Text): void {
  const raw = node.nodeValue ?? "";
  const trimmed = raw.trim();
  if (!trimmed || !CJK.test(trimmed)) return;
  const out = translate(trimmed);
  if (out !== trimmed) {
    node.nodeValue = raw.replace(trimmed, out);
  }
}

function translateElementAttrs(el: Element): void {
  for (const attr of ATTRS) {
    const v = el.getAttribute(attr);
    if (v && CJK.test(v)) {
      const out = translate(v.trim());
      if (out !== v.trim()) el.setAttribute(attr, out);
    }
  }
}

function walk(root: Node): void {
  if (root.nodeType === Node.TEXT_NODE) {
    translateTextNode(root as Text);
    return;
  }
  if (root.nodeType !== Node.ELEMENT_NODE && root.nodeType !== Node.DOCUMENT_FRAGMENT_NODE) {
    return;
  }
  if (root.nodeType === Node.ELEMENT_NODE) {
    translateElementAttrs(root as Element);
    translateLeaf(root as Element);
  }
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  let n: Node | null = walker.currentNode;
  while ((n = walker.nextNode())) {
    if (n.nodeType === Node.TEXT_NODE) translateTextNode(n as Text);
    else {
      translateElementAttrs(n as Element);
      translateLeaf(n as Element);
    }
  }
}

/** 英文模式下把 DOM 里的中文就地替换，React 重渲染后自动补翻 */
export function useAutoTranslate(lang: Lang | undefined): void {
  useEffect(() => {
    if (lang !== "en-US" || typeof document === "undefined") return;

    let scheduled = false;
    const run = () => {
      scheduled = false;
      observer.disconnect();
      try {
        walk(document.body);
      } finally {
        observer.observe(document.body, {
          childList: true,
          subtree: true,
          characterData: true,
          attributes: true,
          attributeFilter: ATTRS,
        });
      }
    };

    const observer = new MutationObserver(() => {
      if (scheduled) return;
      scheduled = true;
      requestAnimationFrame(run);
    });

    observer.observe(document.body, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: ATTRS,
    });
    requestAnimationFrame(run);

    return () => observer.disconnect();
  }, [lang]);
}
