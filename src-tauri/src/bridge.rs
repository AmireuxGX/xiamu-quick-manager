use crate::db::*;
use crate::scan;
use crate::{ai, upsert_project_from_path, AppState};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// AI 桥接：轮询 data/ai-inbox/*.json，处理完写到 data/ai-outbox/<id>.json
pub fn start(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(800));
        if let Err(e) = drain(&app) {
            eprintln!("[ai-bridge] {e}");
        }
    });
}

fn drain(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let inbox = state.data_dir.join("ai-inbox");
    std::fs::create_dir_all(&inbox).ok();
    let entries = match std::fs::read_dir(&inbox) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map(|x| x != "json").unwrap_or(true) {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let cmd: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => {
                let _ = std::fs::remove_file(&path);
                continue;
            }
        };
        let id = cmd.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let op = cmd.get("op").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let payload = cmd.get("payload").cloned().unwrap_or(Value::Null);

        let result = handle(app, &op, &payload);
        let out = match result {
            Ok(data) => json!({ "ok": true, "id": id, "op": op, "data": data }),
            Err(e) => json!({ "ok": false, "id": id, "op": op, "error": e }),
        };
        let outbox = state.data_dir.join("ai-outbox");
        std::fs::create_dir_all(&outbox).ok();
        let out_path = outbox.join(format!("{id}.json"));
        let _ = std::fs::write(&out_path, serde_json::to_string_pretty(&out).unwrap_or_default());
        let _ = std::fs::remove_file(&path);
        let _ = app.emit("db-changed", json!({ "by": "ai" }));
    }
    Ok(())
}

fn handle(app: &AppHandle, op: &str, payload: &Value) -> Result<Value, String> {
    let state = app.state::<AppState>();

    match op {
        "status" => {
            let db = state.db.lock().unwrap();
            Ok(json!({
                "apps": db.apps.len(),
                "projects": db.projects.len(),
                "projectsWithoutReadme": db.projects.iter().filter(|p| !p.ignored && (!p.has_readme || p.generated_readme)).count(),
                "projectsWithoutAi": db.projects.iter().filter(|p| p.ai_at == 0 && !p.ignored).count(),
                "root": db.settings.root,
                "dataDir": state.data_dir.to_string_lossy(),
                "aiReady": !db.settings.api_key.trim().is_empty(),
            }))
        }
        "scan_apps" => {
            let r = crate::scan_apps_sync(app)?;
            Ok(json!({ "added": r.added, "updated": r.updated, "total": r.total }))
        }
        "scan_projects" => {
            let r = crate::scan_projects_sync(app)?;
            Ok(json!({
                "added": r.added,
                "updated": r.updated,
                "missing": r.missing,
                "total": r.total,
                "newProjects": r.new_projects.iter().map(|p| json!({
                    "id": p.id, "name": p.name, "path": p.path,
                    "category": p.category, "tech": p.tech,
                })).collect::<Vec<_>>(),
            }))
        }
        "analyze_projects" => {
            let r = crate::ai_analyze_sync(
                app,
                crate::AnalyzeRequest {
                    ids: vec![],
                    categories: vec![],
                    only_pending: true,
                    restructure: false,
                },
            )?;
            Ok(json!({
                "updated": r.updated,
                "tokens": r.tokens,
                "remaining": r.remaining,
                "errors": r.errors,
                "message": "项目摘要已更新",
            }))
        }
        "generate_readmes" => {
            let r = crate::generate_readmes_sync(app, vec![])?;
            Ok(json!({
                "written": r.written,
                "skipped": r.skipped,
                "errors": r.errors,
            }))
        }
        "organize_apps" => {
            let r = crate::organize_apps_sync(
                app,
                crate::OrganizeRequest {
                    ids: vec![],
                    categories: vec![],
                    only_uncategorized: true,
                    restructure: false,
                },
            )?;
            Ok(json!({
                "analyzed": r.analyzed,
                "suggestions": r.suggestions,
                "categorySuggestions": r.category_suggestions,
                "tokens": r.tokens,
                "message": "管家建议已生成，可在界面里确认",
            }))
        }
        "add_project" => add_project(app, payload),
        "add_app" => add_app(app, payload),
        "list_projects" => {
            let db = state.db.lock().unwrap();
            Ok(json!({
                "projects": db.projects.iter().filter(|p| !p.ignored).map(|p| json!({
                    "id": p.id, "name": p.name, "path": p.path, "category": p.category,
                    "summary": p.summary, "tech": p.tech, "tags": p.tags,
                    "hasReadme": p.has_readme, "status": p.status,
                    "lastModified": p.last_modified,
                })).collect::<Vec<_>>(),
            }))
        }
        "list_apps" => {
            let db = state.db.lock().unwrap();
            Ok(json!({
                "apps": db.apps.iter().filter(|a| !a.hidden).map(|a| json!({
                    "id": a.id, "name": a.name, "path": a.path,
                    "category": a.category, "launchCount": a.launch_count,
                })).collect::<Vec<_>>(),
            }))
        }
        "set_project" => {
            let id = payload.get("id").and_then(|v| v.as_str()).ok_or("缺少 id")?;
            {
                let mut db = state.db.lock().unwrap();
                let p = db
                    .projects
                    .iter_mut()
                    .find(|p| p.id == id)
                    .ok_or_else(|| format!("找不到项目 {id}"))?;
                if let Some(s) = payload.get("summary").and_then(|v| v.as_str()) {
                    p.summary = s.to_string();
                    p.human_edited = true;
                }
                if let Some(c) = payload.get("category").and_then(|v| v.as_str()) {
                    p.category = c.to_string();
                    p.human_edited = true;
                }
                if let Some(t) = payload.get("tags").and_then(|v| v.as_array()) {
                    p.tags = t
                        .iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .take(4)
                        .collect();
                    p.human_edited = true;
                }
                if payload.get("hasReadme").is_some() {
                    p.has_readme = true;
                }
                if p.status == "new" && !p.summary.is_empty() {
                    p.status = "active".into();
                }
            }
            state.persist()?;
            Ok(json!({ "ok": true }))
        }
        "ignore_project" => {
            let id = payload.get("id").and_then(|v| v.as_str()).ok_or("缺少 id")?;
            {
                let mut db = state.db.lock().unwrap();
                if let Some(p) = db.projects.iter_mut().find(|p| p.id == id) {
                    p.ignored = true;
                }
            }
            state.persist()?;
            Ok(json!({ "ok": true }))
        }
        "open_path" => {
            let p = payload.get("path").and_then(|v| v.as_str()).ok_or("缺少 path")?;
            crate::util::open_target(p)?;
            Ok(json!({ "ok": true }))
        }
        other => Err(format!(
            "未知操作：{other}。可用：status / scan_apps / scan_projects / add_project / add_app / list_projects / list_apps / set_project / ignore_project / open_path"
        )),
    }
}

fn add_project(app: &AppHandle, payload: &Value) -> Result<Value, String> {
    let state = app.state::<AppState>();
    let raw = payload
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or("缺少 path")?;
    let mut path = PathBuf::from(raw.trim());
    if !path.is_absolute() {
        let root = { state.db.lock().unwrap().settings.root.clone() };
        path = Path::new(&root).join(path);
    }
    if !path.exists() {
        return Err(format!("目录不存在：{}", path.display()));
    }

    let category_override = payload.get("category").and_then(|v| v.as_str()).map(|s| s.to_string());
    let summary_override = payload.get("summary").and_then(|v| v.as_str()).map(|s| s.to_string());

    let mut proj = {
        let mut db = state.db.lock().unwrap();
        upsert_project_from_path(&mut db, &path)?
    };

    let settings = { state.db.lock().unwrap().settings.clone() };
    let mut ai_note = String::new();

    if summary_override.is_some() {
        let s = summary_override.unwrap();
        let mut db = state.db.lock().unwrap();
        if let Some(p) = db.projects.iter_mut().find(|p| p.id == proj.id) {
            p.summary = s.clone();
            p.human_edited = true;
            if p.status == "new" {
                p.status = "active".into();
            }
            proj.summary = s;
        }
    } else if !settings.api_key.trim().is_empty() {
        if let Some(facts) = scan::facts_for(&path) {
            let deep = scan::deep_facts(&path);
            let payload = vec![ai::project_payload(&proj, &facts, Some(&deep))];
            let cats = { state.db.lock().unwrap().categories.project.clone() };
            let lang = crate::util::effective_language(&settings.language);
            match ai::analyze_projects_payload(&state.data_dir, &settings, &cats, &payload, &lang) {
                Ok((items, tokens)) => {
                    ai_note = format!("AI 已生成摘要（{tokens} tokens）");
                    state.add_usage("project", tokens);
                    let mut db = state.db.lock().unwrap();
                    for it in items {
                        if let Some(p) = db.projects.iter_mut().find(|p| p.id == it.id) {
                            if !it.summary.trim().is_empty() {
                                p.summary = it.summary.trim().to_string();
                                proj.summary = p.summary.clone();
                            }
                            if cats.iter().any(|c| c == &it.category) {
                                p.category = it.category.clone();
                                proj.category = p.category.clone();
                            }
                            if !it.tags.is_empty() {
                                p.tags = it.tags.iter().take(3).cloned().collect();
                                proj.tags = p.tags.clone();
                            }
                            p.ai_at = crate::util::now_ms();
                            if p.status == "new" {
                                p.status = "active".into();
                                proj.status = "active".into();
                            }
                        }
                    }
                }
                Err(e) => ai_note = format!("AI 摘要失败：{e}"),
            }
        }
    }

    if let Some(c) = category_override {
        let mut db = state.db.lock().unwrap();
        if let Some(p) = db.projects.iter_mut().find(|p| p.id == proj.id) {
            p.category = c.clone();
            proj.category = c;
        }
    }

    state.persist()?;
    let _ = app.emit("db-changed", json!({ "by": "ai" }));

    Ok(json!({
        "id": proj.id,
        "name": proj.name,
        "path": proj.path,
        "category": proj.category,
        "summary": proj.summary,
        "tags": proj.tags,
        "hasReadme": proj.has_readme,
        "aiNote": ai_note,
        "message": if proj.has_readme { "项目已登记（已有 README，未改动）" } else { "项目已登记；可在界面里一键生成 README" },
    }))
}

fn add_app(app: &AppHandle, payload: &Value) -> Result<Value, String> {
    let state = app.state::<AppState>();
    let raw = payload
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or("缺少 path")?;
    let p = PathBuf::from(raw.trim());
    if !p.exists() {
        return Err(format!("路径不存在：{}", p.display()));
    }
    let name = payload
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            p.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "新软件".into())
        });
    let category = payload
        .get("category")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            crate::categorize::app_category(&name, &p.to_string_lossy())
        });
    let path_str = p.to_string_lossy().to_string();
    let id = crate::util::id_for(&path_str);

    {
        let mut db = state.db.lock().unwrap();
        if db.apps.iter().any(|a| a.id == id) {
            return Ok(json!({ "id": id, "alreadyExists": true, "message": "该软件已在列表中" }));
        }
        db.apps.push(AppEntry {
            id: id.clone(),
            name,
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
            category,
            pinned: false,
            hidden: false,
            launch_count: 0,
            last_used: 0,
            history: vec![],
            source: "ai".into(),
            added_at: crate::util::now_ms(),
            custom_category: false,
            icon: None,
        });
    }
    state.persist()?;
    let _ = app.emit("db-changed", json!({ "by": "ai" }));
    Ok(json!({ "id": id, "message": "软件已加入工作台" }))
}
