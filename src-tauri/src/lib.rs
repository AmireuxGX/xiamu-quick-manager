#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod ai;
mod bridge;
mod categorize;
mod db;
mod scan;
mod util;

use db::*;
use scan::{ProjectFacts, ScannedApp};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{Emitter, Manager, State};

pub struct AppState {
    pub data_dir: PathBuf,
    pub db: Mutex<Db>,
    pub hotkey_ok: AtomicBool,
}

impl AppState {
    pub(crate) fn persist(&self) -> Result<(), String> {
        let snapshot = { self.db.lock().unwrap().clone() };
        snapshot.save(&self.data_dir.join("db.json"))
    }
    pub(crate) fn add_usage(&self, kind: &str, tokens: u64) {
        if tokens == 0 {
            return;
        }
        {
            let mut db = self.db.lock().unwrap();
            db.usage.total_tokens += tokens;
            db.usage.calls += 1;
            db.usage.last_at = util::now_ms();
            match kind {
                "app" => db.usage.app_tokens += tokens,
                "project" => db.usage.project_tokens += tokens,
                "category" => db.usage.category_tokens += tokens,
                "test" => db.usage.test_tokens += tokens,
                _ => {}
            }
        }
        let _ = self.persist();
    }

    fn db_path(&self) -> PathBuf {
        self.data_dir.join("db.json")
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BridgeInfo {
    inbox: String,
    outbox: String,
    cli_cmd: String,
    cli_ps1: String,
    running: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    apps: Vec<AppEntry>,
    projects: Vec<Project>,
    settings: Settings,
    app_categories: Vec<String>,
    project_categories: Vec<String>,
    language: String,
    suggestions: Vec<Suggestion>,
    usage: Usage,
    autostart: bool,
    data_dir: String,
    hotkey_ok: bool,
    bridge: BridgeInfo,
    version: String,
}

fn icon_uri(data_dir: &Path, id: &str) -> Option<String> {
    util::png_data_uri(&data_dir.join("icons").join(format!("{id}.png")))
}

fn bridge_info(data_dir: &Path) -> BridgeInfo {
    let bin = data_dir.join("bin");
    BridgeInfo {
        inbox: data_dir.join("ai-inbox").to_string_lossy().to_string(),
        outbox: data_dir.join("ai-outbox").to_string_lossy().to_string(),
        cli_cmd: bin.join("xmctl.cmd").to_string_lossy().to_string(),
        cli_ps1: bin.join("xmctl.ps1").to_string_lossy().to_string(),
        running: true,
    }
}

fn init_tools(data_dir: &Path) -> Result<(), String> {
    let bin = data_dir.join("bin");
    std::fs::create_dir_all(bin.join("..")).ok();
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(data_dir.join("ai-inbox")).ok();
    std::fs::create_dir_all(data_dir.join("ai-outbox")).ok();
    std::fs::create_dir_all(data_dir.join("icons")).ok();
    let mut xmctl: Vec<u8> = vec![0xEF, 0xBB, 0xBF];
    xmctl.extend_from_slice(include_str!("../resources/xmctl.ps1").as_bytes());
    std::fs::write(bin.join("xmctl.ps1"), xmctl).map_err(|e| e.to_string())?;
    std::fs::write(
        bin.join("xmctl.cmd"),
        "@echo off\r\npowershell -NoProfile -ExecutionPolicy Bypass -File \"%~dp0xmctl.ps1\" %*\r\n",
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------- 数据合并 ----------

fn merge_scanned_apps(db: &mut Db, scanned: &[ScannedApp]) -> (usize, usize) {
    let mut added = 0usize;
    let mut updated = 0usize;
    let app_cats: Vec<String> = db.categories.app.clone();
    let known = |c: &str| app_cats.iter().any(|x| x == c);
    for s in scanned {
        if s.path.trim().is_empty() {
            continue;
        }
        let existing = db
            .apps
            .iter_mut()
            .find(|a| a.path.eq_ignore_ascii_case(&s.path));
        match existing {
            Some(a) => {
                a.name = s.name.clone();
                if !s.args.is_empty() {
                    a.args = s.args.clone();
                }
                if !s.workdir.is_empty() {
                    a.workdir = s.workdir.clone();
                }
                if !s.ext.is_empty() {
                    a.ext = s.ext.clone();
                }
                if !a.custom_category {
                    let c = categorize::app_category(&s.name, &s.path);
                    a.category = if known(&c) { c } else { APP_FALLBACK.to_string() };
                }
                updated += 1;
            }
            None => {
                let raw = categorize::app_category(&s.name, &s.path);
                let cat = if known(&raw) { raw } else { APP_FALLBACK.to_string() };
                db.apps.push(AppEntry {
                    id: util::id_for(&s.path),
                    name: s.name.clone(),
                    path: s.path.clone(),
                    args: s.args.clone(),
                    workdir: s.workdir.clone(),
                    ext: s.ext.clone(),
                    category: cat,
                    pinned: false,
                    hidden: false,
                    launch_count: 0,
                    last_used: 0,
                    history: vec![],
                    source: "scan".into(),
                    added_at: util::now_ms(),
                    custom_category: false,
                    icon: None,
                });
                added += 1;
            }
        }
    }

    // 扫描结果为准：清掉被过滤规则淘汰、或已卸载的扫描项（手工添加/置顶/用过的保留）
    if !scanned.is_empty() {
        let paths: Vec<String> = scanned.iter().map(|s| s.path.to_lowercase()).collect();
        db.apps.retain(|a| {
            a.source != "scan"
                || a.pinned
                || a.launch_count > 0
                || paths.contains(&a.path.to_lowercase())
        });
    }

    (added, updated)
}

fn merge_project_facts(
    db: &mut Db,
    facts: &[ProjectFacts],
    root: Option<&str>,
) -> (usize, usize, usize) {
    let mut added = 0usize;
    let mut updated = 0usize;
    let now = util::now_ms();
    let mut seen: Vec<String> = vec![];
    let proj_cats: Vec<String> = db.categories.project.clone();
    let known = |c: &str| proj_cats.iter().any(|x| x == c);

    for f in facts {
        seen.push(f.path.to_lowercase());
        let existing = db
            .projects
            .iter_mut()
            .find(|p| p.path.eq_ignore_ascii_case(&f.path));
        match existing {
            Some(p) => {
                p.last_modified = f.last_modified;
                p.entry_count = f.entry_count;
                p.has_readme = f.has_readme || p.generated_readme;
                if p.tech.is_empty() || !p.human_edited {
                    p.tech = vec![f.tech.clone()];
                }
                if p.category.is_empty() || (!p.human_edited && p.ai_at == 0) {
                    let rule = categorize::project_category(f);
                    p.category = if known(&rule) { rule } else { String::new() };
                }
                if p.status == "missing" {
                    p.status = "active".into();
                }
                updated += 1;
            }
            None => {
                db.projects.push(Project {
                    id: util::id_for(&f.path),
                    name: f.name.clone(),
                    path: f.path.clone(),
                    category: {
                        let rule = categorize::project_category(f);
                        if known(&rule) { rule } else { String::new() }
                    },
                    summary: String::new(),
                    tech: vec![f.tech.clone()],
                    tags: vec![],
                    has_readme: f.has_readme,
                    generated_readme: false,
                    readme_summary: String::new(),
                    status: "new".into(),
                    last_modified: f.last_modified,
                    entry_count: f.entry_count,
                    ai_at: 0,
                    human_edited: false,
                    ignored: false,
                    notes: String::new(),
                    seen_at: now,
                });
                added += 1;
            }
        }
    }

    let root_lower = root.map(|r| {
        r.trim_end_matches(std::path::is_separator)
            .to_lowercase()
    });
    let mut missing = 0usize;
    for p in db.projects.iter_mut() {
        if p.ignored {
            continue;
        }
        if let Some(r) = &root_lower {
            if !p.path.to_lowercase().starts_with(r) {
                continue;
            }
        }
        if !seen.contains(&p.path.to_lowercase()) && p.status != "missing" {
            p.status = "missing".into();
            missing += 1;
        }
    }
    (added, updated, missing)
}

pub(crate) fn upsert_project_from_path(db: &mut Db, path: &Path) -> Result<Project, String> {
    let facts = scan::facts_for(path).ok_or_else(|| format!("不是有效目录：{}", path.display()))?;
    merge_project_facts(db, std::slice::from_ref(&facts), None);
    db.projects
        .iter()
        .find(|p| p.path.eq_ignore_ascii_case(&facts.path))
        .cloned()
        .ok_or_else(|| "登记失败".to_string())
}

// ---------- 命令 ----------

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> Snapshot {
    let db = { state.db.lock().unwrap().clone() };
    let mut apps = db.apps.clone();
    for a in apps.iter_mut() {
        a.icon = icon_uri(&state.data_dir, &a.id);
    }
    apps.sort_by(|a, b| b.launch_count.cmp(&a.launch_count));
    Snapshot {
        apps,
        projects: db.projects.clone(),
        settings: db.settings.clone(),
        app_categories: db.categories.app.clone(),
        project_categories: db.categories.project.clone(),
        language: util::effective_language(&db.settings.language),
        suggestions: db.pending_suggestions(),
        usage: db.usage.clone(),
        autostart: util::autostart_enabled(),
        data_dir: state.data_dir.to_string_lossy().to_string(),
        hotkey_ok: state.hotkey_ok.load(Ordering::Relaxed),
        bridge: bridge_info(&state.data_dir),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanAppsResult {
    pub added: usize,
    pub updated: usize,
    pub total: usize,
}

#[tauri::command]
async fn scan_apps_cmd(app: tauri::AppHandle) -> Result<ScanAppsResult, String> {
    tauri::async_runtime::spawn_blocking(move || scan_apps_sync(&app))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn scan_apps_sync(app: &tauri::AppHandle) -> Result<ScanAppsResult, String> {
    let state = app.state::<AppState>();
    let scanned = scan::scan_apps(&state.data_dir)?;
    // 统一 id 方案：图标文件名用 Rust 端的 fnv，避免手动添加/扫描两条路径不一致
    let icons_dir = state.data_dir.join("icons");
    for item in &scanned {
        let want = util::id_for(&item.path);
        if want != item.id {
            let src = icons_dir.join(format!("{}.png", item.id));
            let dst = icons_dir.join(format!("{want}.png"));
            if src.exists() && !dst.exists() {
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }
    let (added, updated) = {
        let mut db = state.db.lock().unwrap();
        merge_scanned_apps(&mut db, &scanned)
    };
    state.persist()?;
    let total = { state.db.lock().unwrap().apps.len() };
    Ok(ScanAppsResult {
        added,
        updated,
        total,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanProjectsResult {
    pub added: usize,
    pub updated: usize,
    pub missing: usize,
    pub total: usize,
    pub new_projects: Vec<Project>,
}

#[tauri::command]
async fn scan_projects_cmd(app: tauri::AppHandle) -> Result<ScanProjectsResult, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || scan_projects_sync(&handle))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn scan_projects_sync(app: &tauri::AppHandle) -> Result<ScanProjectsResult, String> {
    let state = app.state::<AppState>();
    let root = { state.db.lock().unwrap().settings.root.clone() };
    if root.trim().is_empty() {
        return Err("还没有选择项目目录".to_string());
    }
    let facts = scan::scan_projects(Path::new(&root))?;
    let before: std::collections::HashSet<String> = {
        let db = state.db.lock().unwrap();
        db.projects
            .iter()
            .map(|p| p.path.to_lowercase())
            .collect()
    };
    let (added, updated, missing) = {
        let mut db = state.db.lock().unwrap();
        merge_project_facts(&mut db, &facts, Some(&root))
    };
    state.persist()?;
    let (total, new_projects) = {
        let db = state.db.lock().unwrap();
        (
            db.projects.len(),
            db.projects
                .iter()
                .filter(|p| !before.contains(&p.path.to_lowercase()))
                .cloned()
                .collect::<Vec<_>>(),
        )
    };
    Ok(ScanProjectsResult {
        added,
        updated,
        missing,
        total,
        new_projects,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchOutcome {
    focused_existing: bool,
}

#[tauri::command]
fn launch_app(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
) -> Result<LaunchOutcome, String> {
    let (path, args, workdir, hide) = {
        let mut db = state.db.lock().unwrap();
        let hide = db.settings.hide_on_launch;
        let a = db
            .apps
            .iter_mut()
            .find(|x| x.id == id)
            .ok_or_else(|| "找不到这个软件".to_string())?;
        a.launch_count += 1;
        a.last_used = util::now_ms();
        a.history.push(a.last_used);
        if a.history.len() > 400 {
            let drop_n = a.history.len() - 400;
            a.history.drain(0..drop_n);
        }
        (a.path.clone(), a.args.clone(), a.workdir.clone(), hide)
    };
    state.persist()?;
    // 已经在运行就直接把它的窗口提到前台，避免「点了没反应」
    let focused = if args.trim().is_empty() {
        util::focus_existing(&path)
    } else {
        false
    };
    if !focused {
        util::launch(&path, &args, &workdir)?;
    }
    if hide {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.hide();
        }
    }
    Ok(LaunchOutcome {
        focused_existing: focused,
    })
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    util::open_target(&path)
}

#[tauri::command]
fn open_terminal(path: String) -> Result<(), String> {
    util::open_terminal(&path)
}

#[tauri::command]
fn open_vscode(path: String) -> Result<(), String> {
    util::open_vscode(&path)
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    util::reveal(&path)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppPatch {
    name: Option<String>,
    category: Option<String>,
    pinned: Option<bool>,
    hidden: Option<bool>,
}

#[tauri::command]
fn update_app(state: State<AppState>, id: String, patch: AppPatch) -> Result<(), String> {
    {
        let mut db = state.db.lock().unwrap();
        let a = db
            .apps
            .iter_mut()
            .find(|x| x.id == id)
            .ok_or_else(|| "找不到这个软件".to_string())?;
        if let Some(n) = patch.name {
            if !n.trim().is_empty() {
                a.name = n.trim().to_string();
            }
        }
        if let Some(c) = patch.category {
            a.category = c;
            a.custom_category = true;
        }
        if let Some(p) = patch.pinned {
            a.pinned = p;
        }
        if let Some(h) = patch.hidden {
            a.hidden = h;
        }
    }
    state.persist()
}

#[tauri::command]
fn remove_app(state: State<AppState>, id: String) -> Result<(), String> {
    {
        let mut db = state.db.lock().unwrap();
        db.apps.retain(|a| a.id != id);
    }
    state.persist()
}

#[tauri::command]
fn add_app(
    state: State<AppState>,
    path: String,
    name: Option<String>,
    category: Option<String>,
) -> Result<AppEntry, String> {
    let p = PathBuf::from(path.trim());
    if !p.exists() {
        return Err(format!("路径不存在：{}", p.display()));
    }
    let display = name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| {
            p.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "新软件".to_string())
        });
    let path_str = p.to_string_lossy().to_string();
    let id = util::id_for(&path_str);
    let entry = {
        let mut db = state.db.lock().unwrap();
        if let Some(a) = db.apps.iter().find(|a| a.id == id || a.path.eq_ignore_ascii_case(&path_str)) {
            return Ok(a.clone());
        }
        let cat = category.unwrap_or_else(|| categorize::app_category(&display, &path_str));
        let e = AppEntry {
            id: id.clone(),
            name: display,
            path: path_str,
            args: String::new(),
            workdir: p
                .parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_default(),
            ext: p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default(),
            category: cat,
            pinned: false,
            hidden: false,
            launch_count: 0,
            last_used: 0,
            history: vec![],
            source: "manual".into(),
            added_at: util::now_ms(),
            custom_category: false,
            icon: None,
        };
        db.apps.push(e.clone());
        e
    };
    state.persist()?;
    let mut e = entry;
    e.icon = icon_uri(&state.data_dir, &e.id);
    Ok(e)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectPatch {
    category: Option<String>,
    summary: Option<String>,
    tags: Option<Vec<String>>,
    ignored: Option<bool>,
    notes: Option<String>,
}

#[tauri::command]
fn update_project(state: State<AppState>, id: String, patch: ProjectPatch) -> Result<(), String> {
    {
        let mut db = state.db.lock().unwrap();
        let p = db
            .projects
            .iter_mut()
            .find(|x| x.id == id)
            .ok_or_else(|| "找不到这个项目".to_string())?;
        if let Some(c) = patch.category {
            p.category = c;
            p.human_edited = true;
        }
        if let Some(s) = patch.summary {
            p.summary = s;
            p.human_edited = true;
        }
        if let Some(t) = patch.tags {
            p.tags = t;
            p.human_edited = true;
        }
        if let Some(i) = patch.ignored {
            p.ignored = i;
            if !i && p.status == "missing" {
                p.status = "active".into();
            }
        }
        if let Some(n) = patch.notes {
            p.notes = n;
        }
        if p.status == "new" && !p.summary.is_empty() {
            p.status = "active".into();
        }
    }
    state.persist()
}

#[tauri::command]
fn add_project(
    state: State<AppState>,
    path: String,
    category: Option<String>,
    summary: Option<String>,
) -> Result<Project, String> {
    let p = PathBuf::from(path.trim());
    let proj = {
        let mut db = state.db.lock().unwrap();
        let mut proj = upsert_project_from_path(&mut db, &p)?;
        if let Some(c) = category {
            if let Some(x) = db.projects.iter_mut().find(|x| x.id == proj.id) {
                x.category = c;
                x.human_edited = true;
                proj.category = x.category.clone();
            }
        }
        if let Some(s) = summary {
            if let Some(x) = db.projects.iter_mut().find(|x| x.id == proj.id) {
                x.summary = s;
                x.human_edited = true;
                if x.status == "new" {
                    x.status = "active".into();
                }
                proj.summary = x.summary.clone();
            }
        }
        proj
    };
    state.persist()?;
    Ok(proj)
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, state: State<AppState>, settings: Settings) -> Result<(), String> {
    let old_hotkey = { state.db.lock().unwrap().settings.hotkey.clone() };
    let old_language = { state.db.lock().unwrap().settings.language.clone() };
    {
        let mut db = state.db.lock().unwrap();
        db.settings = settings.clone();
    }
    state.persist()?;
    if old_hotkey != settings.hotkey {
        use tauri_plugin_global_shortcut::GlobalShortcutExt;
        let gs = app.global_shortcut();
        let _ = gs.unregister(old_hotkey.as_str());
        let ok = gs.register(settings.hotkey.as_str()).is_ok();
        state.hotkey_ok.store(ok, Ordering::Relaxed);
    }
    if old_language != settings.language {
        refresh_tray(&app);
    }
    Ok(())
}

#[tauri::command]
async fn ai_test(app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let settings = { state.db.lock().unwrap().settings.clone() };
        let (msg, tokens) = ai::test_connection(&state.data_dir, &settings)?;
        state.add_usage("test", tokens);
        Ok::<String, String>(msg)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AiRunResult {
    pub updated: usize,
    pub category_suggestions: usize,
    pub tokens: u64,
    pub errors: Vec<String>,
    pub remaining: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AnalyzeRequest {
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub only_pending: bool,
    #[serde(default)]
    pub restructure: bool,
}

#[tauri::command]
async fn ai_analyze(
    app: tauri::AppHandle,
    ids: Vec<String>,
    categories: Vec<String>,
    only_pending: bool,
    restructure: bool,
) -> Result<AiRunResult, String> {
    let handle = app.clone();
    let req = AnalyzeRequest {
        ids,
        categories,
        only_pending,
        restructure,
    };
    tauri::async_runtime::spawn_blocking(move || ai_analyze_sync(&handle, req))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn ai_analyze_sync(
    app: &tauri::AppHandle,
    req: AnalyzeRequest,
) -> Result<AiRunResult, String> {
    let state = app.state::<AppState>();
    let (settings, root, proj_cats, pending) = {
        let db = state.db.lock().unwrap();
        let mut pending: Vec<Project> = db
            .projects
            .iter()
            .filter(|p| !p.ignored && p.status != "missing")
            .cloned()
            .collect();
        if !req.ids.is_empty() {
            pending.retain(|p| req.ids.contains(&p.id));
        } else if !req.categories.is_empty() {
            pending.retain(|p| req.categories.iter().any(|c| c == &p.category));
        } else if req.only_pending {
            pending.retain(|p| p.status == "new" || p.summary.is_empty());
        }
        (
            db.settings.clone(),
            db.settings.root.clone(),
            db.categories.project.clone(),
            pending,
        )
    };

    let mut total_tokens = 0u64;
    let mut cat_tokens = 0u64;
    let mut updated = 0usize;
    let mut errors: Vec<String> = vec![];
    let mut cat_ops = 0usize;

    if !pending.is_empty() {
        let facts = scan::scan_projects(Path::new(&root))?;
        let mut fact_map: std::collections::HashMap<String, ProjectFacts> =
            std::collections::HashMap::new();
        for f in facts {
            fact_map.insert(f.path.to_lowercase(), f);
        }

        let total = pending.len();
        let chunk_size = 5;
        let mut done = 0usize;

        for (idx, chunk) in pending.chunks(chunk_size).enumerate() {
            let mut payload: Vec<serde_json::Value> = vec![];
            for p in chunk {
                let fallback = ProjectFacts {
                    name: p.name.clone(),
                    path: p.path.clone(),
                    tech: p.tech.join(" / "),
                    ..Default::default()
                };
                let facts_ref = fact_map
                    .get(&p.path.to_lowercase())
                    .cloned()
                    .unwrap_or(fallback);
                let deep = scan::deep_facts(Path::new(&p.path));
                payload.push(ai::project_payload(p, &facts_ref, Some(&deep)));
            }

            let lang = util::effective_language(&settings.language);
            match ai::analyze_projects_payload(&state.data_dir, &settings, &proj_cats, &payload, &lang) {
                Ok((items, tokens)) => {
                    total_tokens += tokens;
                    let mut db = state.db.lock().unwrap();
                    // 新用户没有项目分类：由 AI 在第一次整理时按实际项目归纳并自动建组
                    let mut allowed = proj_cats.clone();
                    let max_new = if proj_cats.is_empty() { 12 } else { 2 };
                    let mut new_cats = 0;
                    for it in &items {
                        let c = it.category.trim().to_string();
                        if !c.is_empty() && !allowed.contains(&c) && new_cats < max_new {
                            allowed.push(c.clone());
                            db.categories.project.push(c);
                            new_cats += 1;
                        }
                    }
                    for it in items {
                        if let Some(p) = db.projects.iter_mut().find(|p| p.id == it.id) {
                            if !it.category.is_empty()
                                && allowed.contains(&it.category)
                                && !p.human_edited
                            {
                                p.category = it.category;
                            }
                            if !it.summary.trim().is_empty() && !p.human_edited {
                                p.summary = it.summary.trim().to_string();
                            }
                            if !it.tags.is_empty() && !p.human_edited {
                                p.tags = it.tags.iter().take(3).cloned().collect();
                            }
                            p.ai_at = util::now_ms();
                            if p.status == "new" && !p.summary.is_empty() {
                                p.status = "active".into();
                            }
                            updated += 1;
                        }
                    }
                }
                Err(e) => errors.push(format!("第 {} 批：{}", idx + 1, e)),
            }

            done += chunk.len();
            let _ = app.emit(
                "ai-progress",
                json!({ "done": done, "total": total, "tokens": total_tokens }),
            );
            let _ = state.persist();
            let _ = app.emit("db-changed", json!({ "by": "ai" }));
        }
    }

    // 可选：项目分组结构体检
    if req.restructure {
        let (stats, dismissed_ids, dismissed_cat, existing_pending) = {
            let db = state.db.lock().unwrap();
            let stats: Vec<(String, usize, Vec<String>)> = db
                .categories
                .project
                .iter()
                .map(|c| {
                    let list: Vec<&Project> = db
                        .projects
                        .iter()
                        .filter(|p| &p.category == c && !p.ignored)
                        .collect();
                    (
                        c.clone(),
                        list.len(),
                        list.iter().take(5).map(|p| p.name.clone()).collect(),
                    )
                })
                .collect();
            let dismissed_ids: Vec<String> = db
                .suggestions
                .iter()
                .filter(|s| s.status == "dismissed")
                .map(|s| s.id.clone())
                .collect();
            let dismissed_cat: Vec<(String, String)> = db
                .suggestions
                .iter()
                .filter(|s| s.status == "dismissed" && s.kind.starts_with("projcat_"))
                .map(|s| (s.kind.clone(), s.current.clone()))
                .collect();
            let existing: Vec<String> = db
                .suggestions
                .iter()
                .filter(|s| s.status == "pending")
                .map(|s| s.id.clone())
                .collect();
            (stats, dismissed_ids, dismissed_cat, existing)
        };

        if let Ok((ops, tokens)) =
            ai::analyze_project_categories(&state.data_dir, &settings, &stats, &util::effective_language(&settings.language))
        {
            cat_tokens += tokens;
            let mut made: Vec<Suggestion> = vec![];
            for op in ops {
                let kind = op.op.trim().to_lowercase();
                if !["merge", "rename", "delete", "create"].contains(&kind.as_str()) {
                    continue;
                }
                let from = op.from.trim().to_string();
                let to = op.to.trim().to_string();
                if kind == "create" {
                    if to.is_empty() || proj_cats.iter().any(|c| c == &to) {
                        continue;
                    }
                } else {
                    if from.is_empty() || !proj_cats.iter().any(|c| c == &from) {
                        continue;
                    }
                    if kind == "merge" && (to.is_empty() || !proj_cats.iter().any(|c| c == &to)) {
                        continue;
                    }
                    if kind == "rename" && to.is_empty() {
                        continue;
                    }
                }
                let sid = util::id_for(&format!("projcat-{}-{}-{}", kind, from, to));
                let op_kind = format!("projcat_{}", kind);
                if existing_pending.contains(&sid) || dismissed_ids.contains(&sid) {
                    continue;
                }
                if dismissed_cat
                    .iter()
                    .any(|(k, name)| k == &op_kind && name == &from)
                {
                    continue;
                }
                made.push(Suggestion {
                    id: sid,
                    kind: op_kind,
                    target_id: String::new(),
                    target_name: if kind == "create" { to.clone() } else { from.clone() },
                    current: from,
                    suggested: to,
                    reason: util::truncate_chars(op.reason.trim(), 40),
                    created_at: util::now_ms(),
                    status: "pending".to_string(),
                });
                cat_ops += 1;
            }
            if !made.is_empty() {
                let mut db = state.db.lock().unwrap();
                db.suggestions.extend(made);
                if db.suggestions.len() > 300 {
                    let excess = db.suggestions.len() - 300;
                    db.suggestions.drain(0..excess);
                }
            }
            let _ = state.persist();
            let _ = app.emit("suggestions-changed", json!({}));
        }
    }

    let remaining = {
        let db = state.db.lock().unwrap();
        db.projects
            .iter()
            .filter(|p| !p.ignored && p.status != "missing" && p.ai_at == 0)
            .count()
    };

    state.add_usage("project", total_tokens);
    state.add_usage("category", cat_tokens);

    Ok(AiRunResult {
        updated,
        category_suggestions: cat_ops,
        tokens: total_tokens + cat_tokens,
        errors,
        remaining,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReadmeResult {
    pub written: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[tauri::command]
async fn generate_readmes(app: tauri::AppHandle, ids: Vec<String>) -> Result<ReadmeResult, String> {
    tauri::async_runtime::spawn_blocking(move || generate_readmes_sync(&app, ids))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn generate_readmes_sync(
    app: &tauri::AppHandle,
    ids: Vec<String>,
) -> Result<ReadmeResult, String> {
    let state = app.state::<AppState>();
    let targets: Vec<Project> = {
        let db = state.db.lock().unwrap();
        db.projects
            .iter()
            .filter(|p| {
                !p.ignored
                    && (!p.has_readme || (p.generated_readme && p.readme_summary != p.summary))
            })
            .filter(|p| p.status != "missing")
            .filter(|p| ids.is_empty() || ids.contains(&p.id))
            .cloned()
            .collect()
    };
    let lang = {
        let db = state.db.lock().unwrap();
        util::effective_language(&db.settings.language)
    };
    let mut written = 0usize;
    let mut skipped = 0usize;
    let mut errors = vec![];
    for p in targets {
        match ai::write_readme(&p, &lang) {
            Ok(()) => {
                written += 1;
                let mut db = state.db.lock().unwrap();
                if let Some(x) = db.projects.iter_mut().find(|x| x.id == p.id) {
                    x.generated_readme = true;
                    x.has_readme = true;
                    x.readme_summary = p.summary.clone();
                }
            }
            Err(e) => {
                if e.contains("已有 README") {
                    skipped += 1;
                } else {
                    errors.push(format!("{}：{}", p.name, e));
                }
            }
        }
    }
    let _ = state.persist();
    let _ = app.emit("db-changed", json!({ "by": "readme" }));
    Ok(ReadmeResult {
        written,
        skipped,
        errors,
    })
}

#[tauri::command]
fn clear_generated_readmes(state: State<AppState>) -> Result<usize, String> {
    let projects: Vec<Project> = {
        let db = state.db.lock().unwrap();
        db.projects.iter().filter(|p| p.generated_readme).cloned().collect()
    };
    let mut removed = 0usize;
    for p in projects {
        if ai::remove_generated_readme(&p).unwrap_or(false) {
            removed += 1;
        }
        let mut db = state.db.lock().unwrap();
        if let Some(x) = db.projects.iter_mut().find(|x| x.id == p.id) {
            x.generated_readme = false;
            x.has_readme = false;
        }
    }
    state.persist()?;
    Ok(removed)
}

#[tauri::command]
fn add_category(state: State<AppState>, kind: String, name: String) -> Result<(), String> {
    let n = name.trim().to_string();
    if n.is_empty() {
        return Err("分组名不能为空".to_string());
    }
    {
        let mut db = state.db.lock().unwrap();
        let is_project = kind == "project";
        let fallback = if is_project { "" } else { APP_FALLBACK };
        let list = if is_project {
            &mut db.categories.project
        } else {
            &mut db.categories.app
        };
        if list.iter().any(|c| c == &n) {
            return Ok(());
        }
        match list.iter().position(|c| c == fallback) {
            Some(pos) => list.insert(pos, n),
            None => list.push(n),
        }
    }
    state.persist()
}

#[tauri::command]
fn delete_category(state: State<AppState>, kind: String, name: String) -> Result<usize, String> {
    if name == APP_FALLBACK || name == PROJECT_FALLBACK {
        return Err("默认分组不能删除".to_string());
    }
    let mut moved = 0usize;
    {
        let mut db = state.db.lock().unwrap();
        if kind == "project" {
            db.categories.project.retain(|c| c != &name);
            for p in db.projects.iter_mut() {
                if p.category == name {
                    p.category = String::new();
                    moved += 1;
                }
            }
        } else {
            db.categories.app.retain(|c| c != &name);
            for a in db.apps.iter_mut() {
                if a.category == name {
                    a.category = APP_FALLBACK.to_string();
                    moved += 1;
                }
            }
        }
    }
    state.persist()?;
    Ok(moved)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OrganizeResult {
    pub suggestions: usize,
    pub category_suggestions: usize,
    pub tokens: u64,
    pub analyzed: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OrganizeRequest {
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub only_uncategorized: bool,
    #[serde(default)]
    pub restructure: bool,
}

#[tauri::command]
async fn ai_organize_apps(
    app: tauri::AppHandle,
    ids: Vec<String>,
    categories: Vec<String>,
    only_uncategorized: bool,
    restructure: bool,
) -> Result<OrganizeResult, String> {
    let handle = app.clone();
    let req = OrganizeRequest {
        ids,
        categories,
        only_uncategorized,
        restructure,
    };
    tauri::async_runtime::spawn_blocking(move || organize_apps_sync(&handle, req))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn organize_apps_sync(
    app: &tauri::AppHandle,
    req: OrganizeRequest,
) -> Result<OrganizeResult, String> {
    let state = app.state::<AppState>();
    let (settings, categories, targets) = {
        let db = state.db.lock().unwrap();
        let mut targets: Vec<AppEntry> = db
            .apps
            .iter()
            .filter(|a| !a.hidden)
            .cloned()
            .collect();
        if !req.ids.is_empty() {
            targets.retain(|a| req.ids.contains(&a.id));
        } else if !req.categories.is_empty() {
            targets.retain(|a| req.categories.iter().any(|c| c == &a.category));
        } else if req.only_uncategorized {
            targets.retain(|a| a.category == APP_FALLBACK);
        }
        (db.settings.clone(), db.categories.app.clone(), targets)
    };
    if targets.is_empty() && !req.restructure {
        return Ok(OrganizeResult {
            suggestions: 0,
            category_suggestions: 0,
            tokens: 0,
            analyzed: 0,
        });
    }

    let mut tokens_total = 0u64;
    let mut cat_tokens = 0u64;
    let mut made: Vec<Suggestion> = vec![];
    // 用户忽略过的建议（按确定性 id 判断）不再重复打扰
    let dismissed_ids: Vec<String> = {
        let db = state.db.lock().unwrap();
        db.suggestions
            .iter()
            .filter(|s| s.status == "dismissed")
            .map(|s| s.id.clone())
            .collect()
    };
    // 分组结构类建议：同一分组同一种操作，被忽略过就不再提（名字变了也不再提）
    let dismissed_cat: Vec<(String, String)> = {
        let db = state.db.lock().unwrap();
        db.suggestions
            .iter()
            .filter(|s| s.status == "dismissed" && s.kind.starts_with("category_"))
            .map(|s| (s.kind.clone(), s.current.clone()))
            .collect()
    };
    let chunk = 12;

    for group in targets.chunks(chunk) {
        // 第一步：本地线索（版本信息、发布者、卸载项），成本几乎为零
        let base: Vec<(String, String, String)> = group
            .iter()
            .map(|a| (a.id.clone(), a.name.clone(), a.path.clone()))
            .collect();
        let metas = ai::lookup_meta(&state.data_dir, &base, false).unwrap_or_default();
        let payload: Vec<serde_json::Value> = group
            .iter()
            .map(|a| ai::app_payload(a, metas.iter().find(|m| m.id == a.id)))
            .collect();

        let (items, tokens) = ai::analyze_apps(&state.data_dir, &settings, &categories, &payload)?;
        tokens_total += tokens;
        let mut final_items = items;

        // 第二步：还是判成「其它」的，说明不确定 —— 联网搜官网介绍再问一次
        let unsure_ids: Vec<String> = final_items
            .iter()
            .filter(|i| i.category.trim() == APP_FALLBACK)
            .map(|i| i.id.clone())
            .collect();
        let mut checked: Vec<String> = vec![];
        if !unsure_ids.is_empty() {
            let unsure: Vec<&AppEntry> = group
                .iter()
                .filter(|a| unsure_ids.contains(&a.id))
                .take(6)
                .collect();
            if !unsure.is_empty() {
                let ui: Vec<(String, String, String)> = unsure
                    .iter()
                    .map(|a| (a.id.clone(), a.name.clone(), a.path.clone()))
                    .collect();
                if let Ok(web_metas) = ai::lookup_meta(&state.data_dir, &ui, true) {
                    let payload2: Vec<serde_json::Value> = unsure
                        .iter()
                        .map(|a| ai::app_payload(a, web_metas.iter().find(|m| m.id == a.id)))
                        .collect();
                    if let Ok((items2, t2)) = ai::analyze_apps(
                        &state.data_dir,
                        &settings,
                        &categories,
                        &payload2,
                    ) {
                        tokens_total += t2;
                        for it in items2 {
                            if let Some(existing) = final_items.iter_mut().find(|x| x.id == it.id) {
                                *existing = it;
                            } else {
                                final_items.push(it);
                            }
                        }
                        for a in &unsure {
                            checked.push(a.id.clone());
                        }
                    }
                }
            }
        }

        for it in final_items {
            let sug = it.category.trim().to_string();
            if sug.is_empty() {
                continue;
            }
            let name = group
                .iter()
                .find(|a| a.id == it.id)
                .map(|a| a.name.clone())
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            let current = group
                .iter()
                .find(|a| a.id == it.id)
                .map(|a| a.category.clone())
                .unwrap_or_default();
            if current == sug {
                continue;
            }
            let sid = util::id_for(&format!("{}-{}", it.id, sug));
            if dismissed_ids.contains(&sid) {
                continue;
            }
            let exists = categories.iter().any(|c| c == &sug);
            let mut reason = util::truncate_chars(it.reason.trim(), 40);
            if checked.contains(&it.id) {
                reason = if reason.is_empty() {
                    "已联网核对".to_string()
                } else {
                    format!("{reason}（已联网核对）")
                };
            }
            made.push(Suggestion {
                id: sid,
                kind: if exists {
                    "app_category".to_string()
                } else {
                    "new_app_category".to_string()
                },
                target_id: it.id.clone(),
                target_name: name,
                current,
                suggested: sug,
                reason,
                created_at: util::now_ms(),
                status: "pending".to_string(),
            });
        }
    }

    // 可选：连分组结构一起体检（合并同义分组 / 改名 / 删除空组 / 新建）
    let mut cat_ops = 0usize;
    if req.restructure {
        let stats: Vec<(String, usize, Vec<String>)> = {
            let db = state.db.lock().unwrap();
            db.categories
                .app
                .iter()
                .map(|c| {
                    let apps: Vec<AppEntry> = db
                        .apps
                        .iter()
                        .filter(|a| &a.category == c && !a.hidden)
                        .cloned()
                        .collect();
                    (
                        c.clone(),
                        apps.len(),
                        apps.iter().take(5).map(|a| a.name.clone()).collect(),
                    )
                })
                .collect()
        };
        let existing_pending: Vec<String> = {
            let db = state.db.lock().unwrap();
            db.suggestions
                .iter()
                .filter(|st| st.status == "pending")
                .map(|st| st.id.clone())
                .collect()
        };
        if let Ok((ops, t)) = ai::analyze_categories(&state.data_dir, &settings, &stats) {
            cat_tokens += t;
            for op in ops {
                let kind = op.op.trim().to_lowercase();
                if !["merge", "rename", "delete", "create"].contains(&kind.as_str()) {
                    continue;
                }
                let from = op.from.trim().to_string();
                let to = op.to.trim().to_string();
                if kind == "create" {
                    if to.is_empty() || categories.iter().any(|c| c == &to) {
                        continue;
                    }
                } else {
                    if from.is_empty() || !categories.iter().any(|c| c == &from) {
                        continue;
                    }
                    if kind == "merge"
                        && (to.is_empty() || !categories.iter().any(|c| c == &to))
                    {
                        continue;
                    }
                    if kind == "rename" && to.is_empty() {
                        continue;
                    }
                    if kind == "delete" && from == APP_FALLBACK {
                        continue;
                    }
                }
                let sid = util::id_for(&format!("cat-{}-{}-{}", kind, from, to));
                let op_kind = format!("category_{}", kind);
                if existing_pending.contains(&sid) || dismissed_ids.contains(&sid) {
                    continue;
                }
                if dismissed_cat
                    .iter()
                    .any(|(k, from_name)| k == &op_kind && from_name == &from)
                {
                    continue;
                }
                made.push(Suggestion {
                    id: sid,
                    kind: format!("category_{}", kind),
                    target_id: String::new(),
                    target_name: if kind == "create" { to.clone() } else { from.clone() },
                    current: from,
                    suggested: to,
                    reason: util::truncate_chars(op.reason.trim(), 40),
                    created_at: util::now_ms(),
                    status: "pending".to_string(),
                });
                cat_ops += 1;
            }
        }
    }

    let count = made.len();
    {
        let mut db = state.db.lock().unwrap();
        let target_ids: Vec<String> = made.iter().map(|s| s.target_id.clone()).collect();
        db.suggestions
            .retain(|s| !(s.status == "pending" && target_ids.contains(&s.target_id)));
        db.suggestions.extend(made);
        if db.suggestions.len() > 300 {
            let excess = db.suggestions.len() - 300;
            db.suggestions.drain(0..excess);
        }
    }
    state.persist()?;
    let _ = app.emit("suggestions-changed", json!({}));

    state.add_usage("app", tokens_total);
    state.add_usage("category", cat_tokens);

    Ok(OrganizeResult {
        suggestions: count.saturating_sub(cat_ops),
        category_suggestions: cat_ops,
        tokens: tokens_total + cat_tokens,
        analyzed: targets.len(),
    })
}

#[tauri::command]
fn resolve_suggestion(
    state: State<AppState>,
    id: String,
    action: String,
) -> Result<(), String> {
    {
        let mut db = state.db.lock().unwrap();
        let sug = db
            .suggestions
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| "找不到这条建议".to_string())?;

        match action.as_str() {
            "dismiss" => {
                if let Some(s) = db.suggestions.iter_mut().find(|s| s.id == id) {
                    s.status = "dismissed".to_string();
                }
            }
            "apply" | "create" => {
                if !db.categories.app.iter().any(|c| c == &sug.suggested) {
                    let pos = db
                        .categories
                        .app
                        .iter()
                        .position(|c| c == APP_FALLBACK)
                        .unwrap_or(db.categories.app.len());
                    db.categories.app.insert(pos, sug.suggested.clone());
                }
                if let Some(a) = db.apps.iter_mut().find(|a| a.id == sug.target_id) {
                    a.category = sug.suggested.clone();
                    a.custom_category = true;
                }
                if let Some(s) = db.suggestions.iter_mut().find(|s| s.id == id) {
                    s.status = "applied".to_string();
                }
            }
            "other" => {
                if let Some(a) = db.apps.iter_mut().find(|a| a.id == sug.target_id) {
                    a.category = APP_FALLBACK.to_string();
                    a.custom_category = true;
                }
                if let Some(s) = db.suggestions.iter_mut().find(|s| s.id == id) {
                    s.status = "dismissed".to_string();
                }
            }
            other => return Err(format!("未知操作：{other}")),
        }
    }
    state.persist()
}

#[tauri::command]
fn apply_category_op(state: State<AppState>, id: String) -> Result<(), String> {
    let mut db = state.db.lock().unwrap();
    let sug = db
        .suggestions
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .ok_or_else(|| "找不到这条建议".to_string())?;

    let is_proj = sug.kind.starts_with("projcat_");
    let op = if is_proj {
        sug.kind.trim_start_matches("projcat_").to_string()
    } else {
        sug.kind.trim_start_matches("category_").to_string()
    };
    let from = sug.current.trim().to_string();
    let to = sug.suggested.trim().to_string();
    let fallback = if is_proj { "" } else { APP_FALLBACK };

    if op.is_empty() {
        return Err("这不是分组结构建议".to_string());
    }

    match op.as_str() {
        "merge" => {
            if to.is_empty() {
                return Err("目标分组为空".to_string());
            }
            if from == to {
                return Err("不能合并到自己".to_string());
            }
            if is_proj {
                if !db.categories.project.iter().any(|c| c == &to) {
                    return Err("目标分组不存在".to_string());
                }
                for p in db.projects.iter_mut() {
                    if p.category == from {
                        p.category = to.clone();
                    }
                }
                db.categories.project.retain(|c| c != &from);
            } else {
                if !db.categories.app.iter().any(|c| c == &to) {
                    return Err("目标分组不存在".to_string());
                }
                for a in db.apps.iter_mut() {
                    if a.category == from {
                        a.category = to.clone();
                    }
                }
                db.categories.app.retain(|c| c != &from);
            }
            let prefix = if is_proj { "projcat_" } else { "category_" };
            for st in db.suggestions.iter_mut() {
                if st.kind.starts_with(prefix) && st.current == from && st.status == "pending" {
                    st.status = "dismissed".to_string();
                }
            }
        }
        "rename" => {
            if to.is_empty() {
                return Err("新名字不能为空".to_string());
            }
            if to == APP_FALLBACK || to == PROJECT_FALLBACK {
                return Err("不能改成默认分组名".to_string());
            }
            if is_proj {
                for c in db.categories.project.iter_mut() {
                    if c == &from {
                        *c = to.clone();
                    }
                }
                for p in db.projects.iter_mut() {
                    if p.category == from {
                        p.category = to.clone();
                    }
                }
            } else {
                for c in db.categories.app.iter_mut() {
                    if c == &from {
                        *c = to.clone();
                    }
                }
                for a in db.apps.iter_mut() {
                    if a.category == from {
                        a.category = to.clone();
                    }
                }
            }
        }
        "delete" => {
            if from == fallback {
                return Err("默认分组不能删除".to_string());
            }
            if is_proj {
                for p in db.projects.iter_mut() {
                    if p.category == from {
                        p.category = fallback.to_string();
                    }
                }
                db.categories.project.retain(|c| c != &from);
            } else {
                for a in db.apps.iter_mut() {
                    if a.category == from {
                        a.category = fallback.to_string();
                    }
                }
                db.categories.app.retain(|c| c != &from);
            }
        }
        "create" => {
            if to.is_empty() {
                return Err("分组名不能为空".to_string());
            }
            if is_proj {
                if !db.categories.project.iter().any(|c| c == &to) {
                    let pos = db
                        .categories
                        .project
                        .iter()
                        .position(|c| c == PROJECT_FALLBACK)
                        .unwrap_or(db.categories.project.len());
                    db.categories.project.insert(pos, to);
                }
            } else if !db.categories.app.iter().any(|c| c == &to) {
                let pos = db
                    .categories
                    .app
                    .iter()
                    .position(|c| c == APP_FALLBACK)
                    .unwrap_or(db.categories.app.len());
                db.categories.app.insert(pos, to);
            }
        }
        _ => return Err("未知操作".to_string()),
    }

    if let Some(st) = db.suggestions.iter_mut().find(|st| st.id == id) {
        st.status = "applied".to_string();
    }
    drop(db);
    state.persist()
}

#[tauri::command]
fn resolve_suggestion_custom(
    state: State<AppState>,
    id: String,
    category: String,
) -> Result<(), String> {
    let cat = category.trim().to_string();
    if cat.is_empty() {
        return Err("分类名不能为空".to_string());
    }
    {
        let mut db = state.db.lock().unwrap();
        if !db.categories.app.iter().any(|c| c == &cat) {
            let pos = db
                .categories
                .app
                .iter()
                .position(|c| c == APP_FALLBACK)
                .unwrap_or(db.categories.app.len());
            db.categories.app.insert(pos, cat.clone());
        }
        let target_id = db
            .suggestions
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.target_id.clone());
        if let Some(tid) = target_id {
            if let Some(a) = db.apps.iter_mut().find(|a| a.id == tid) {
                a.category = cat.clone();
                a.custom_category = true;
            }
        }
        if let Some(s) = db.suggestions.iter_mut().find(|s| s.id == id) {
            s.suggested = cat;
            s.status = "applied".to_string();
        }
    }
    state.persist()
}

#[tauri::command]
fn pick_folder(state: State<AppState>, initial: Option<String>) -> Result<String, String> {
    util::pick_path(
        &state.data_dir,
        "folder",
        initial.as_deref().unwrap_or(""),
    )
}

#[tauri::command]
fn pick_file(state: State<AppState>, initial: Option<String>) -> Result<String, String> {
    util::pick_path(&state.data_dir, "file", initial.as_deref().unwrap_or(""))
}

#[tauri::command]
async fn list_models_cmd(app: tauri::AppHandle) -> Result<Vec<util::ModelInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let (base, key) = {
            let db = state.db.lock().unwrap();
            (db.settings.base_url.clone(), db.settings.api_key.clone())
        };
        util::list_models(&state.data_dir, &base, &key)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_autostart() -> bool {
    util::autostart_enabled()
}

#[tauri::command]
fn set_autostart_cmd(enabled: bool) -> Result<bool, String> {
    util::set_autostart(enabled)?;
    Ok(util::autostart_enabled())
}

#[tauri::command]
fn reset_usage(state: State<AppState>) -> Result<(), String> {
    {
        let mut db = state.db.lock().unwrap();
        db.usage = Usage::default();
    }
    state.persist()
}

#[tauri::command]
fn window_minimize(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.minimize();
    }
}

#[tauri::command]
fn window_hide(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[tauri::command]
fn window_show(app: tauri::AppHandle) {
    show_main(&app);
}

#[tauri::command]
fn app_quit(app: tauri::AppHandle) {
    app.exit(0);
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn toggle_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let visible = w.is_visible().unwrap_or(false);
        let focused = w.is_focused().unwrap_or(false);
        if visible && focused {
            let _ = w.hide();
        } else {
            let _ = w.show();
            let _ = w.unminimize();
            let _ = w.set_focus();
        }
    }
}

fn tray_labels(lang: &str) -> [&'static str; 3] {
    if lang == "en-US" {
        ["Open", "Rescan apps", "Quit"]
    } else {
        ["打开工作台", "重新扫描软件", "退出"]
    }
}

fn current_language(app: &tauri::AppHandle) -> String {
    let setting = {
        app.state::<AppState>()
            .db
            .lock()
            .unwrap()
            .settings
            .language
            .clone()
    };
    util::effective_language(&setting)
}

fn tray_menu(
    app: &tauri::AppHandle,
    lang: &str,
) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem};
    let [open, scan, quit] = tray_labels(lang);
    let open_i = MenuItem::with_id(app, "open", open, true, None::<&str>)?;
    let scan_i = MenuItem::with_id(app, "scan", scan, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&open_i, &scan_i, &quit_i])
}

/// 语言切换后重建托盘菜单
fn refresh_tray(app: &tauri::AppHandle) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let lang = current_language(app);
        if let Ok(menu) = tray_menu(app, &lang) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn setup_tray(app: &mut tauri::App) -> tauri::Result<()> {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let handle = app.handle();
    let lang = current_language(handle);
    let menu = tray_menu(handle, &lang)?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip("夏木快捷管理器")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "scan" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    let _ = scan_apps_sync(&handle);
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

fn dir_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-probe");
    match std::fs::write(&probe, b"1") {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn resolve_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("XQM_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    let mut candidates: Vec<PathBuf> = vec![];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("data"));
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("XiamuQuick"));
    }
    for c in &candidates {
        if dir_writable(c) {
            return c.clone();
        }
    }
    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("data"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 某些宿主/调试环境会带 ELECTRON_RUN_AS_NODE=1，子进程（Electron 应用）会以 Node 模式
    // 启动后立刻静默退出。这里在创建任何子进程之前把它摘掉。
    std::env::remove_var("ELECTRON_RUN_AS_NODE");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_main(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        toggle_main(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = resolve_data_dir();
            std::fs::create_dir_all(&data_dir)?;
            let db = Db::load(&data_dir.join("db.json"));
            let state = AppState {
                data_dir: data_dir.clone(),
                db: Mutex::new(db),
                hotkey_ok: AtomicBool::new(false),
            };
            app.manage(state);
            init_tools(&data_dir).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;
                let saved = {
                    app.state::<AppState>()
                        .db
                        .lock()
                        .unwrap()
                        .settings
                        .hotkey
                        .clone()
                };
                let candidates = [saved.clone(), "Ctrl+Alt+Space".into(), "Ctrl+Shift+Q".into()];
                let mut used = String::new();
                for c in candidates {
                    if app.global_shortcut().register(c.as_str()).is_ok() {
                        used = c;
                        break;
                    }
                }
                let ok = !used.is_empty();
                app.state::<AppState>().hotkey_ok.store(ok, Ordering::Relaxed);
                if ok && used != saved {
                    {
                        let state = app.state::<AppState>();
                        state.db.lock().unwrap().settings.hotkey = used.clone();
                    }
                    let _ = app.state::<AppState>().persist();
                }
            }

            setup_tray(app)?;
            if app
                .state::<AppState>()
                .db
                .lock()
                .unwrap()
                .settings
                .start_minimized
            {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            bridge::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            scan_apps_cmd,
            scan_projects_cmd,
            launch_app,
            open_path,
            open_terminal,
            open_vscode,
            reveal_path,
            update_app,
            remove_app,
            add_app,
            update_project,
            add_project,
            save_settings,
            ai_test,
            ai_analyze,
            generate_readmes,
            clear_generated_readmes,
            pick_folder,
            pick_file,
            list_models_cmd,
            get_autostart,
            set_autostart_cmd,
            reset_usage,
            add_category,
            delete_category,
            ai_organize_apps,
            resolve_suggestion,
            resolve_suggestion_custom,
            apply_category_op,
            window_minimize,
            window_hide,
            window_show,
            app_quit
        ])
        .run(tauri::generate_context!())
        .expect("启动失败");
}
