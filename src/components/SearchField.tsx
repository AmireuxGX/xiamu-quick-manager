import type { RefObject } from "react";

interface Props {
  value: string;
  onChange: (v: string) => void;
  inputRef?: RefObject<HTMLInputElement | null>;
  placeholder?: string;
  onEnter?: () => void;
  large?: boolean;
}

export function SearchField({
  value,
  onChange,
  inputRef,
  placeholder = "搜索软件、项目、标签",
  onEnter,
  large,
}: Props) {
  return (
    <div className={`searchwrap ${large ? "searchwrap-lg" : ""}`}>
      <svg className="search-ico" viewBox="0 0 20 20" width="16" height="16" aria-hidden>
        <circle cx="8.6" cy="8.6" r="5.6" fill="none" stroke="currentColor" strokeWidth="1.7" />
        <path d="M13 13l4 4" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" />
      </svg>
      <input
        ref={inputRef}
        className="search-input"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && onEnter) onEnter();
          if (e.key === "Escape") {
            onChange("");
            (e.target as HTMLInputElement).blur();
          }
        }}
        placeholder={placeholder}
        spellCheck={false}
        autoComplete="off"
      />
      {value ? (
        <button className="search-clear" onClick={() => onChange("")} title="清除">
          <svg viewBox="0 0 12 12" width="12" height="12">
            <circle cx="6" cy="6" r="6" fill="currentColor" opacity="0.28" />
            <path
              d="M4 4l4 4M8 4l-4 4"
              stroke="#fff"
              strokeWidth="1.3"
              strokeLinecap="round"
            />
          </svg>
        </button>
      ) : (
        <kbd className="kbd">Ctrl K</kbd>
      )}
    </div>
  );
}
