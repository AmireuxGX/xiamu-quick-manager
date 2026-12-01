import { pinyin } from "pinyin-pro";

const cacheInitials = new Map<string, string>();
const cacheFull = new Map<string, string>();

/** 中文/英文混合文本的拼音首字母，如「夸克浏览器」→ kklq */
export function toInitials(text: string): string {
  if (!text) return "";
  const hit = cacheInitials.get(text);
  if (hit !== undefined) return hit;
  let out = "";
  try {
    const arr = pinyin(text, { pattern: "first", toneType: "none", type: "array" }) as string[];
    out = arr.join("").toLowerCase().replace(/[^a-z0-9]/g, "");
  } catch {
    out = text.toLowerCase().replace(/[^a-z0-9]/g, "");
  }
  cacheInitials.set(text, out);
  return out;
}

/** 全拼，如「夸克浏览器」→ kuakeliulanqi */
export function toFullPinyin(text: string): string {
  if (!text) return "";
  const hit = cacheFull.get(text);
  if (hit !== undefined) return hit;
  let out = "";
  try {
    out = pinyin(text, { toneType: "none" })
      .toLowerCase()
      .replace(/\s+/g, "")
      .replace(/[^a-z0-9]/g, "");
  } catch {
    out = text.toLowerCase().replace(/[^a-z0-9]/g, "");
  }
  cacheFull.set(text, out);
  return out;
}

/** 首字母子序列匹配：如输入 kk 能命中 klq */
export function subsequence(haystack: string, needle: string): boolean {
  if (!needle) return true;
  let i = 0;
  for (const ch of haystack) {
    if (ch === needle[i]) i += 1;
    if (i >= needle.length) return true;
  }
  return false;
}
