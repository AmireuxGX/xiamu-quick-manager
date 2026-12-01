import { useState } from "react";
import type { ModelInfo, Settings, Snapshot } from "../lib/types";
import { api } from "../lib/api";

interface Props {
  snap: Snapshot;
  onDone: () => Promise<void>;
}

export function Wizard({ snap, onDone }: Props) {
  const [step, setStep] = useState(0);
  const [root, setRoot] = useState(snap.settings.root);
  const [apiKey, setApiKey] = useState(snap.settings.apiKey);
  const [baseUrl, setBaseUrl] = useState(snap.settings.baseUrl);
  const [model, setModel] = useState(snap.settings.model);
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [customModel, setCustomModel] = useState(false);
  const [modelHint, setModelHint] = useState("");
  const [fetching, setFetching] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const finish = async (skip = false) => {
    setBusy(true);
    try {
      const next: Settings = {
        ...snap.settings,
        root: skip ? snap.settings.root : root,
        apiKey: skip ? snap.settings.apiKey : apiKey,
        baseUrl: skip ? snap.settings.baseUrl : baseUrl,
        model: skip ? snap.settings.model : model,
        onboarded: true,
      };
      await api.saveSettings(next);
      await onDone();
    } catch (e) {
      setError(String(e));
      setBusy(false);
    }
  };

  return (
    <div className="wizard-backdrop">
      <div className="wizard">
        <div className="wizard-head">
          <span className="wizard-dots">
            {[0, 1, 2].map((i) => (
              <span key={i} className={`wizard-dot ${i <= step ? "on" : ""}`} />
            ))}
          </span>
          <button className="wizard-skip" onClick={() => void finish(true)} disabled={busy}>
            跳过
          </button>
        </div>

        {step === 0 && (
          <div className="wizard-body">
            <h2 className="wizard-title">欢迎使用夏木快捷管理器</h2>
            <p className="wizard-text">
              把常用软件和项目收进一个窗口，按使用频率排序；AI 负责认软件、读项目、写摘要。
            </p>
          </div>
        )}

        {step === 1 && (
          <div className="wizard-body">
            <h2 className="wizard-title">选择项目目录</h2>
            <p className="wizard-text">只扫描这一层的子文件夹。可以留空，之后再设置。</p>
            <div className="row-inline">
              <input
                className="field"
                value={root}
                placeholder="尚未选择"
                onChange={(e) => setRoot(e.target.value)}
              />
              <button
                className="btn"
                onClick={async () => {
                  const p = await api.pickFolder(root);
                  if (p) setRoot(p);
                }}
              >
                选择…
              </button>
            </div>
          </div>
        )}

        {step === 2 && (
          <div className="wizard-body">
            <h2 className="wizard-title">接入 DeepSeek</h2>
            <p className="wizard-text">
              密钥只保存在本机。没有也可以先跳过，软件和项目管理照样能用。
            </p>
            <input
              className="field"
              type="password"
              value={apiKey}
              placeholder="sk-..."
              onChange={(e) => setApiKey(e.target.value)}
            />
            <div className="row-inline" style={{ marginTop: 8 }}>
              <input
                className="field"
                value={baseUrl}
                placeholder="https://api.deepseek.com"
                onChange={(e) => setBaseUrl(e.target.value)}
              />
            </div>
            <div className="row-inline" style={{ marginTop: 8 }}>
              {models.length > 0 && !customModel ? (
                <select
                  className="field"
                  value={model}
                  onChange={(e) => {
                    if (e.target.value === "__custom__") {
                      setCustomModel(true);
                      return;
                    }
                    setModel(e.target.value);
                  }}
                >
                  {model && !models.some((m) => m.id === model) && (
                    <option value={model}>{model}</option>
                  )}
                  {models.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name || m.id}
                    </option>
                  ))}
                  <option value="__custom__">自定义…</option>
                </select>
              ) : (
                <input
                  className="field"
                  value={model}
                  placeholder="模型"
                  onChange={(e) => setModel(e.target.value)}
                />
              )}
              <button
                className="btn"
                disabled={fetching}
                onClick={async () => {
                  setFetching(true);
                  setError("");
                  setModelHint("");
                  try {
                    await api.saveSettings({ ...snap.settings, baseUrl, apiKey });
                    const list = await api.listModels();
                    setModels(list);
                    setModelHint(`已获取 ${list.length} 个模型`);
                    if (list.length > 0 && !list.some((m) => m.id === model)) {
                      setModel(list[0].id);
                    }
                  } catch (e) {
                    setError(String(e));
                  } finally {
                    setFetching(false);
                  }
                }}
              >
                {fetching ? "拉取中…" : "拉取模型"}
              </button>
            </div>
            {modelHint && <div className="wizard-hint">{modelHint}</div>}
            {error && <div className="wizard-error">{error}</div>}
          </div>
        )}

        <div className="wizard-foot">
          {step > 0 && (
            <button className="btn" onClick={() => setStep(step - 1)} disabled={busy}>
              上一步
            </button>
          )}
          <span style={{ flex: 1 }} />
          {step < 2 ? (
            <button className="btn btn-primary" onClick={() => setStep(step + 1)}>
              下一步
            </button>
          ) : (
            <button className="btn btn-primary" onClick={() => void finish(false)} disabled={busy}>
              {busy ? "保存中…" : "开始使用"}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
