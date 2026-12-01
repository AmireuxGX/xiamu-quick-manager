import { useMemo, useState } from "react";
import type { ModelInfo, Settings, Snapshot } from "../lib/types";
import { api } from "../lib/api";

interface Props {
  snap: Snapshot;
  refresh: () => Promise<void>;
  toast: (text: string, kind?: "ok" | "err") => void;
  onReadme: () => void;
  readmeRunning: boolean;
}

function Row({
  label,
  desc,
  children,
}: {
  label: string;
  desc?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="srow">
      <div className="srow-text">
        <div className="srow-label">{label}</div>
        {desc && <div className="srow-desc">{desc}</div>}
      </div>
      <div className="srow-ctl">{children}</div>
    </div>
  );
}

export function SettingsView({ snap, refresh, toast, onReadme, readmeRunning }: Props) {
  const [form, setForm] = useState<Settings>(snap.settings);
  const [showKey, setShowKey] = useState(false);
  const [testing, setTesting] = useState(false);
  const [saving, setSaving] = useState(false);
  const [autoStart, setAutoStart] = useState(snap.autostart);
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [fetchingModels, setFetchingModels] = useState(false);
  const [customModel, setCustomModel] = useState(false);
  const [newAppCat, setNewAppCat] = useState("");
  const [newProjCat, setNewProjCat] = useState("");

  const patch = (p: Partial<Settings>) => setForm({ ...form, ...p });

  const fmtNum = (n: number) => (n || 0).toLocaleString("zh-CN");
  const fmtTime = (ts: number) =>
    ts ? new Date(ts).toLocaleString("zh-CN", { hour12: false }) : "还没有调用过";

  const saved = useMemo(
    () => JSON.stringify(form) === JSON.stringify(snap.settings),
    [form, snap.settings]
  );

  const save = async () => {
    setSaving(true);
    try {
      await api.saveSettings(form);
      await refresh();
      toast("设置已保存");
    } catch (e) {
      toast(String(e), "err");
    } finally {
      setSaving(false);
    }
  };

  const test = async () => {
    setTesting(true);
    try {
      await api.saveSettings(form);
      await refresh();
      const msg = await api.aiTest();
      await refresh();
      toast(`DeepSeek 通了：${msg}`);
    } catch (e) {
      toast(String(e), "err");
    } finally {
      setTesting(false);
    }
  };

  const cliExample = snap.bridge.cliCmd + " scan_projects";
  const addExample =
    snap.bridge.cliCmd + ' add_project "{"path":"E:\\\\code\\\\demo"}"';

  const copy = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      toast("已复制");
    } catch {
      toast("复制失败，请手动选中复制", "err");
    }
  };

  const noReadme = snap.projects.filter(
    (p) =>
      !p.ignored &&
      (!p.hasReadme || (p.generatedReadme && p.readmeSummary !== p.summary))
  ).length;

  return (
    <div className="view settings-view">
      <section className="sgroup">
        <div className="sgroup-title">DeepSeek AI</div>
        <div className="sgroup-body">
          <Row
            label="API Key"
            desc="仅保存在本地配置文件"
          >
            <div className="key-row">
              <input
                className="field field-sm"
                type={showKey ? "text" : "password"}
                value={form.apiKey}
                placeholder="sk-..."
                onChange={(e) => patch({ apiKey: e.target.value })}
                spellCheck={false}
              />
              <button className="btn btn-sm" onClick={() => setShowKey(!showKey)}>
                {showKey ? "隐藏" : "显示"}
              </button>
            </div>
          </Row>
          <Row label="接口地址" desc="兼容 OpenAI 接口">
            <input
              className="field field-sm"
              value={form.baseUrl}
              onChange={(e) => patch({ baseUrl: e.target.value })}
              spellCheck={false}
            />
          </Row>
          <Row label="模型" desc="从接口拉取，或手动输入">
            <div className="row-inline">
              {customModel || models.length === 0 ? (
                <input
                  className="field field-sm"
                  value={form.model}
                  placeholder="选择或输入模型名"
                  spellCheck={false}
                  onChange={(e) => patch({ model: e.target.value })}
                  onBlur={async () => {
                    if (form.model === snap.settings.model) return;
                    try {
                      await api.saveSettings(form);
                      await refresh();
                    } catch (err) {
                      toast(String(err), "err");
                    }
                  }}
                />
              ) : (
                <select
                  className="field field-sm"
                  value={form.model}
                  onChange={async (e) => {
                    if (e.target.value === "__custom__") {
                      setCustomModel(true);
                      return;
                    }
                    const model = e.target.value;
                    patch({ model });
                    try {
                      await api.saveSettings({ ...form, model });
                      await refresh();
                      toast("模型已保存");
                    } catch (err) {
                      toast(String(err), "err");
                    }
                  }}
                >
                  {form.model && !models.some((m) => m.id === form.model) && (
                    <option value={form.model}>{form.model}</option>
                  )}
                  {models.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name || m.id}
                    </option>
                  ))}
                  <option value="__custom__">自定义…</option>
                </select>
              )}
              {customModel && models.length > 0 && (
                <button className="btn btn-sm" onClick={() => setCustomModel(false)}>
                  列表
                </button>
              )}
              <button
                className="btn btn-sm"
                disabled={fetchingModels}
                onClick={async () => {
                  setFetchingModels(true);
                  try {
                    await api.saveSettings(form);
                    const list = await api.listModels();
                    setModels(list);
                    setCustomModel(false);
                    if (!list.some((m) => m.id === form.model)) {
                      const preferred =
                        list.find((m) => m.id.includes("flash")) ??
                        list.find((m) => m.id.includes("chat")) ??
                        list[0];
                      patch({ model: preferred.id });
                      await api.saveSettings({ ...form, model: preferred.id });
                    }
                    await refresh();
                    toast(`拿到 ${list.length} 个模型`);
                  } catch (e) {
                    toast(String(e), "err");
                  } finally {
                    setFetchingModels(false);
                  }
                }}
              >
                {fetchingModels ? "拉取中…" : "拉取"}
              </button>
            </div>
          </Row>

          <Row label="连接测试" desc="发送一次极短请求">
            <button className="btn" onClick={() => void test()} disabled={testing}>
              {testing ? "测试中…" : "测试连接"}
            </button>
          </Row>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">用量统计</div>
        <div className="sgroup-body">
          <Row
            label="累计消耗"
            desc={`${fmtNum(snap.usage.calls)} 次 AI 调用 · 最近一次 ${fmtTime(snap.usage.lastAt)}`}
          >
            <div className="usage-total">
              {fmtNum(snap.usage.totalTokens)}
              <span>tokens</span>
            </div>
          </Row>
          <div className="usage-grid">
            <div className="usage-item">
              <span>软件整理</span>
              <b>{fmtNum(snap.usage.appTokens)}</b>
            </div>
            <div className="usage-item">
              <span>项目分析</span>
              <b>{fmtNum(snap.usage.projectTokens)}</b>
            </div>
            <div className="usage-item">
              <span>分组体检</span>
              <b>{fmtNum(snap.usage.categoryTokens)}</b>
            </div>
            <div className="usage-item">
              <span>连接测试</span>
              <b>{fmtNum(snap.usage.testTokens)}</b>
            </div>
          </div>
          <Row label="重置统计" desc="仅清空计数">
            <button
              className="btn btn-danger"
              onClick={async () => {
                await api.resetUsage();
                await refresh();
                toast("用量统计已清零");
              }}
            >
              清零
            </button>
          </Row>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">项目目录</div>
        <div className="sgroup-body">
          <Row label="项目目录" desc="只扫描这一层的子文件夹">
            <div className="row-inline">
              <input
                className="field field-sm"
                value={form.root}
                placeholder="尚未选择"
                onChange={(e) => patch({ root: e.target.value })}
                spellCheck={false}
              />
              <button
                className="btn btn-sm"
                onClick={async () => {
                  const p = await api.pickFolder(form.root);
                  if (!p) return;
                  patch({ root: p });
                  await api.saveSettings({ ...form, root: p });
                  await refresh();
                  toast("已设置项目目录");
                }}
              >
                选择…
              </button>
            </div>
          </Row>
          <Row label="扫描项目" desc="新项目会在下次扫描时出现">
            <div className="row-inline">
              <button
                className="btn"
                onClick={async () => {
                  await api.saveSettings(form);
                  await refresh();
                  const r = await api.scanProjects();
                  await refresh();
                  toast(`扫描完成：新增 ${r.added} 个，共 ${r.total} 个`);
                }}
              >
                立即扫描
              </button>
              <button
                className="btn"
                onClick={async () => {
                  const p = await api.pickFolder(form.root);
                  if (!p) return;
                  try {
                    await api.addProject(p);
                    await refresh();
                    toast("已添加项目");
                  } catch (e) {
                    toast(String(e), "err");
                  }
                }}
              >
                添加单个项目…
              </button>
            </div>
          </Row>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">用起来顺手</div>
        <div className="sgroup-body">
          <Row label="界面语言" desc="切换后界面会重新加载">
            <select
              className="field field-xs"
              value={form.language}
              onChange={async (e) => {
                const language = e.target.value;
                patch({ language });
                await api.saveSettings({ ...form, language });
                window.location.reload();
              }}
            >
              <option value="auto">跟随系统</option>
              <option value="zh-CN">中文</option>
              <option value="en-US">English</option>
            </select>
          </Row>
          <Row label="开机自启" desc="登录后自动在托盘运行">
            <label className="switch">
              <input
                type="checkbox"
                checked={autoStart}
                onChange={async (e) => {
                  const next = e.target.checked;
                  try {
                    const ok = await api.setAutostart(next);
                    setAutoStart(ok);
                    toast(ok ? "已设置开机自启" : "已取消开机自启");
                  } catch (err) {
                    toast(String(err), "err");
                    setAutoStart(!next);
                  }
                }}
              />
              <span className="switch-track" />
            </label>
          </Row>
          <Row label="启动后收进托盘" desc="启动时不显示主窗口">
            <label className="switch">
              <input
                type="checkbox"
                checked={form.startMinimized}
                onChange={(e) => patch({ startMinimized: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </Row>
          <Row
            label="全局呼出热键"
            desc={snap.hotkeyOk ? "当前已生效" : "注册失败，可能被占用"}
          >
            <input
              className="field field-xs"
              value={form.hotkey}
              onChange={(e) => patch({ hotkey: e.target.value })}
              spellCheck={false}
            />
          </Row>
          <Row label="启动后自动收起窗口" desc="启动软件后自动隐藏">
            <label className="switch">
              <input
                type="checkbox"
                checked={form.hideOnLaunch}
                onChange={(e) => patch({ hideOnLaunch: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </Row>
          <Row label="管家自动接手" desc="扫描后自动检查未分类软件">
            <label className="switch">
              <input
                type="checkbox"
                checked={form.autoAi}
                onChange={(e) => patch({ autoAi: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </Row>
          <Row label="减少动画" desc="关闭界面动画">
            <label className="switch">
              <input
                type="checkbox"
                checked={form.reduceMotion}
                onChange={(e) => patch({ reduceMotion: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </Row>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">分组管理</div>
        <div className="sgroup-body">
          <div className="cat-manage">
            <div className="cat-manage-title">软件分组</div>
            <div className="cat-pick">
              {snap.appCategories.map((c) => (
                <span className={`cat-tag ${c === "其它" ? "fixed" : ""}`} key={c}>
                  {c}
                  {c !== "其它" && (
                    <button
                      title="删除分组，组内软件会移到其它"
                      onClick={async () => {
                        const n = await api.deleteCategory("app", c);
                        await refresh();
                        toast(`已删除「${c}」，${n} 个软件移到「其它」`);
                      }}
                    >
                      ×
                    </button>
                  )}
                </span>
              ))}
            </div>
            <div className="row-inline cat-add">
              <input
                className="field field-sm"
                placeholder="新分组名，例如 设计工具"
                value={newAppCat}
                onChange={(e) => setNewAppCat(e.target.value)}
                onKeyDown={async (e) => {
                  if (e.key === "Enter" && newAppCat.trim()) {
                    await api.addCategory("app", newAppCat.trim());
                    setNewAppCat("");
                    await refresh();
                  }
                }}
              />
              <button
                className="btn"
                onClick={async () => {
                  if (!newAppCat.trim()) return;
                  await api.addCategory("app", newAppCat.trim());
                  setNewAppCat("");
                  await refresh();
                  toast("分组已添加");
                }}
              >
                添加
              </button>
            </div>
          </div>

          <div className="cat-manage">
            <div className="cat-manage-title">项目分组</div>
            <div className="cat-pick">
              {snap.projectCategories.map((c) => (
                <span className={`cat-tag ${c === "实验与临时" ? "fixed" : ""}`} key={c}>
                  {c}
                  {c !== "实验与临时" && (
                    <button
                      title="删除分组，组内项目会移到实验与临时"
                      onClick={async () => {
                        const n = await api.deleteCategory("project", c);
                        await refresh();
                        toast(`已删除「${c}」，${n} 个项目移到「实验与临时」`);
                      }}
                    >
                      ×
                    </button>
                  )}
                </span>
              ))}
            </div>
            <div className="row-inline cat-add">
              <input
                className="field field-sm"
                placeholder="新分组名，例如 电商工具"
                value={newProjCat}
                onChange={(e) => setNewProjCat(e.target.value)}
              />
              <button
                className="btn"
                onClick={async () => {
                  if (!newProjCat.trim()) return;
                  await api.addCategory("project", newProjCat.trim());
                  setNewProjCat("");
                  await refresh();
                  toast("分组已添加");
                }}
              >
                添加
              </button>
            </div>
          </div>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">维护</div>
        <div className="sgroup-body">
          <Row label="补全缺失的 README" desc={`为缺失项目生成，工作台生成过的会更新（共 ${noReadme} 个）`}>
            <button className="btn" onClick={onReadme} disabled={readmeRunning}>
              {readmeRunning ? "生成中…" : "开始生成"}
            </button>
          </Row>
          <Row label="清除工作台生成的 README" desc="只删除工作台生成的 README">
            <button
              className="btn btn-danger"
              onClick={async () => {
                const n = await api.clearGeneratedReadmes();
                await refresh();
                toast(`已清除 ${n} 个由工作台生成的 README`);
              }}
            >
              清除
            </button>
          </Row>
          <Row label="数据目录" desc={snap.dataDir}>
            <div className="row-inline">
              <button className="btn" onClick={() => void api.openPath(snap.dataDir)}>
                打开
              </button>
              <button className="btn" onClick={() => void copy(snap.dataDir)}>
                复制路径
              </button>
            </div>
          </Row>
        </div>
      </section>

      <section className="sgroup">
        <div className="sgroup-title">命令行接口</div>
        <div className="sgroup-body">
          <div className="bridge-note">外部程序可通过命令登记项目、触发整理。</div>
          <Row label="命令行工具" desc="把路径发给 AI 即可">
            <button className="btn btn-sm" onClick={() => void copy(snap.bridge.cliCmd)}>
              复制路径
            </button>
          </Row>
          <div className="code-block">
            <div className="code-line"># 扫描新项目</div>
            <div className="code-line">{cliExample}</div>
            <div className="code-line"> </div>
            <div className="code-line"># 登记一个项目</div>
            <div className="code-line">{addExample}</div>
            <div className="code-line"> </div>
            <div className="code-line"># 查看状态</div>
            <div className="code-line">{snap.bridge.cliCmd} status</div>
          </div>
          <div className="bridge-status">
            <span className="dot-ok" /> 服务运行中
          </div>
        </div>
      </section>

      <div className="settings-foot">
        <span className="muted">v{snap.version} · 数据保存在本地</span>
        <div className="row-inline">
          <button className="btn" onClick={() => void api.hide()}>
            收进托盘
          </button>
          <button className="btn btn-danger" onClick={() => void api.quit()}>
            退出程序
          </button>
        </div>
      </div>

      {!saved && (
        <div className="save-bar">
          <span>有改动还没保存</span>
          <div className="row-inline">
            <button className="btn" onClick={() => setForm(snap.settings)}>
              放弃
            </button>
            <button className="btn btn-primary" onClick={() => void save()} disabled={saving}>
              {saving ? "保存中…" : "保存设置"}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
