import type { Tab } from "../lib/types";

const ITEMS: { key: Tab; label: string; icon: string }[] = [
  { key: "overview", label: "总览", icon: "" },
  { key: "apps", label: "软件", icon: "" },
  { key: "projects", label: "项目", icon: "" },
  { key: "settings", label: "设置", icon: "" },
];

export function Segmented({
  value,
  onChange,
}: {
  value: Tab;
  onChange: (t: Tab) => void;
}) {
  const idx = Math.max(
    0,
    ITEMS.findIndex((i) => i.key === value)
  );
  return (
    <div className="segmented" role="tablist">
      <div
        className="seg-thumb"
        style={{ transform: `translateX(${idx * 100}%)` }}
        aria-hidden
      />
      {ITEMS.map((i) => (
        <button
          key={i.key}
          role="tab"
          aria-selected={value === i.key}
          className={`seg-item ${value === i.key ? "active" : ""}`}
          onClick={() => onChange(i.key)}
        >
          {i.label}
        </button>
      ))}
    </div>
  );
}
