import { api } from "../lib/api";

export function TitleBar({ hotkey }: { hotkey?: string }) {
  return (
    <div className="titlebar" data-tauri-drag-region>
      <div className="tb-left" data-tauri-drag-region>
        <span className="tb-mark" />
        <span className="tb-title">夏木快捷管理器</span>
      </div>
      <div className="tb-actions">
        <button className="dot-btn" title="最小化" onClick={() => api.minimize()}>
          <svg viewBox="0 0 10 10" width="10" height="10">
            <path d="M2 5h6" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
          </svg>
        </button>
        <button
          className="dot-btn dot-close"
          title={`隐藏到托盘${hotkey ? `（${hotkey} 呼出）` : ""}`}
          onClick={() => api.hide()}
        >
          <svg viewBox="0 0 10 10" width="10" height="10">
            <path
              d="M2.6 2.6l4.8 4.8M7.4 2.6l-4.8 4.8"
              stroke="currentColor"
              strokeWidth="1.4"
              strokeLinecap="round"
            />
          </svg>
        </button>
      </div>
    </div>
  );
}
