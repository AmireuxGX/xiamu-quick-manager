use crate::util;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const NOISE_DIRS: [&str; 18] = [
    "node_modules",
    ".git",
    "__pycache__",
    "target",
    "dist",
    "build",
    ".venv",
    "venv",
    "env",
    ".next",
    ".cache",
    "_workbench",
    ".idea",
    ".vscode",
    ".pnpm-store",
    "release",
    "debug",
    ".turbo",
];

fn is_noise(name: &str) -> bool {
    NOISE_DIRS.iter().any(|n| n.eq_ignore_ascii_case(name))
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScannedApp {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub workdir: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Deserialize)]
struct ScanOut {
    #[serde(default)]
    items: Vec<ScannedApp>,
}

pub fn scan_apps(data_dir: &Path) -> Result<Vec<ScannedApp>, String> {
    let script = util::ensure_script(
        data_dir,
        "scan_apps.ps1",
        include_str!("../resources/scan_apps.ps1"),
    )?;
    let tmp_dir = data_dir.join("tmp");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let icons = data_dir.join("icons");
    std::fs::create_dir_all(&icons).map_err(|e| e.to_string())?;
    let out = tmp_dir.join("apps_scan.json");
    let _ = std::fs::remove_file(&out);

    util::run_ps(
        &script,
        &[
            out.to_string_lossy().to_string(),
            icons.to_string_lossy().to_string(),
        ],
    )?;

    let text = std::fs::read_to_string(&out).map_err(|e| format!("读取扫描结果失败: {e}"))?;
    if text.trim().is_empty() {
        return Ok(vec![]);
    }
    let parsed: ScanOut = serde_json::from_str(&text).map_err(|e| format!("解析扫描结果失败: {e}"))?;
    Ok(parsed.items)
}

#[derive(Clone, Debug, Default)]
pub struct ProjectFacts {
    pub name: String,
    pub path: String,
    pub tech: String,
    pub pkg_desc: String,
    pub readme_head: String,
    pub has_readme: bool,
    pub entry_count: u32,
    pub top_entries: Vec<String>,
    pub last_modified: i64,
    pub markers: Vec<String>,
}

fn read_limited(path: &Path, max_bytes: usize) -> String {
    use std::io::Read;
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };
    let mut buf = vec![0u8; max_bytes];
    let n = file.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    String::from_utf8_lossy(&buf).to_string()
}

fn find_readme(dir: &Path) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        if name == "readme.md" || name == "readme.markdown" || name == "readme.txt" || name == "readme" {
            return Some(e.path());
        }
    }
    None
}

fn detect_tech(dir: &Path) -> (String, Vec<String>, String) {
    let mut markers: Vec<String> = vec![];
    let mut desc = String::new();

    if dir.join("src-tauri").join("Cargo.toml").exists() {
        markers.push("src-tauri".into());
        markers.push("Rust".into());
        let cargo = read_limited(&dir.join("src-tauri").join("Cargo.toml"), 4096);
        for line in cargo.lines() {
            let l = line.trim();
            if l.starts_with("description") {
                if let Some(v) = l.split('=').nth(1) {
                    desc = v.trim().trim_matches('"').to_string();
                }
            }
        }
        return ("Tauri 桌面应用".into(), markers, desc);
    }
    if dir.join("Cargo.toml").exists() {
        markers.push("Rust".into());
        return ("Rust 项目".into(), markers, desc);
    }
    if dir.join("project.godot").exists() {
        markers.push("Godot".into());
        return ("Godot 游戏".into(), markers, desc);
    }
    if dir.join("pubspec.yaml").exists() {
        markers.push("Flutter".into());
        return ("Flutter 应用".into(), markers, desc);
    }
    if let Some(pkg_path) = {
        let p = dir.join("package.json");
        if p.exists() {
            Some(p)
        } else {
            None
        }
    } {
        markers.push("Node".into());
        let text = read_limited(&pkg_path, 60_000);
        let mut kind = "Node 脚本".to_string();
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(d) = v.get("description").and_then(|x| x.as_str()) {
                desc = d.to_string();
            }
            let mut deps = String::new();
            for key in ["dependencies", "devDependencies"] {
                if let Some(obj) = v.get(key).and_then(|x| x.as_object()) {
                    for k in obj.keys() {
                        deps.push_str(k);
                        deps.push(' ');
                    }
                }
            }
            let dl = deps.to_lowercase();
            kind = if dl.contains("electron") {
                "Electron 桌面应用".into()
            } else if dl.contains("next") {
                "Next.js 网站".into()
            } else if dl.contains("vue") {
                "Vue 前端".into()
            } else if dl.contains("react") {
                "React 前端".into()
            } else if dl.contains("vite") {
                "Vite 前端".into()
            } else if dl.contains("express") || dl.contains("fastify") || dl.contains("koa") {
                "Node 服务端".into()
            } else {
                "Node 脚本".into()
            };
        }
        if !dir.join("src").exists() && dir.join("index.html").exists() {
            kind = format!("{kind} · 静态页");
        }
        return (kind, markers, desc);
    }
    if dir.join("requirements.txt").exists()
        || dir.join("pyproject.toml").exists()
        || dir.join("main.py").exists()
        || dir.join("run.py").exists()
    {
        markers.push("Python".into());
        return ("Python 项目".into(), markers, desc);
    }
    if std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten().any(|e| {
                e.path()
                    .extension()
                    .map(|x| x.eq_ignore_ascii_case("sln") || x.eq_ignore_ascii_case("csproj"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
    {
        markers.push("C#".into());
        return ("C# 项目".into(), markers, desc);
    }
    if dir.join("index.html").exists() {
        markers.push("HTML".into());
        return ("静态网页".into(), markers, desc);
    }
    if dir.join("manifest.json").exists() {
        markers.push("扩展".into());
        return ("浏览器扩展 / 配置包".into(), markers, desc);
    }
    ("资料 / 杂项".into(), markers, desc)
}

pub fn scan_projects(root: &Path) -> Result<Vec<ProjectFacts>, String> {
    if !root.exists() {
        return Err(format!("目录不存在: {}", root.display()));
    }
    let rd = std::fs::read_dir(root).map_err(|e| format!("读取目录失败: {e}"))?;
    let mut out: Vec<ProjectFacts> = vec![];

    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || is_noise(&name) {
            continue;
        }

        out.push(build_facts(&path, &name));
    }

    out.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));
    Ok(out)
}

/// 单个目录的项目事实（供 AI 桥接按需登记用）
pub fn facts_for(path: &Path) -> Option<ProjectFacts> {
    if !path.is_dir() {
        return None;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    if name.starts_with('.') || is_noise(&name) {
        return None;
    }
    Some(build_facts(path, &name))
}

fn build_facts(path: &Path, name: &str) -> ProjectFacts {
    let mut entry_count = 0u32;
    let mut top: Vec<String> = vec![];
    let mut last = util::mtime_ms(path);

    if let Ok(sub) = std::fs::read_dir(path) {
        let mut items: Vec<(String, bool)> = vec![];
        for s in sub.flatten() {
            let n = s.file_name().to_string_lossy().to_string();
            if is_noise(&n) || n.starts_with('.') {
                continue;
            }
            let is_dir = s.path().is_dir();
            items.push((n, is_dir));
            let m = util::mtime_ms(&s.path());
            if m > last {
                last = m;
            }
        }
        entry_count = items.len() as u32;
        items.sort_by(|a, b| a.0.cmp(&b.0));
        for (n, is_dir) in items.into_iter().take(18) {
            top.push(if is_dir { format!("{n}/") } else { n });
        }
    }

    let (tech, markers, pkg_desc) = detect_tech(path);
    let readme = find_readme(path);
    let (has_readme, readme_head) = match &readme {
        Some(p) => (
            true,
            util::truncate_chars(&util::sanitize_line(&read_limited(p, 2400)), 420),
        ),
        None => (false, String::new()),
    };

    ProjectFacts {
        name: name.to_string(),
        path: path.to_string_lossy().to_string(),
        tech,
        pkg_desc: util::truncate_chars(&util::sanitize_line(&pkg_desc), 160),
        readme_head,
        has_readme,
        entry_count,
        top_entries: top,
        last_modified: last,
        markers,
    }
}

#[derive(Clone, Debug, Default)]
pub struct DeepFacts {
    pub tree: String,
    pub stats: String,
    pub git_remote: String,
    pub samples: Vec<(String, String)>,
}

const CODE_NAMES: [&str; 18] = [
    "main.py",
    "app.py",
    "run.py",
    "index.js",
    "main.js",
    "server.js",
    "app.js",
    "index.ts",
    "main.ts",
    "app.tsx",
    "App.tsx",
    "main.tsx",
    "main.rs",
    "lib.rs",
    "Program.cs",
    "main.go",
    "project.godot",
    "index.html",
];

fn is_code_ext(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "py" | "js" | "jsx" | "ts" | "tsx" | "rs" | "go" | "cs" | "java" | "kt" | "c" | "cpp"
            | "h" | "gd" | "lua" | "rb" | "php" | "vue" | "svelte" | "html" | "css" | "sh"
    )
}

fn collect_tree(dir: &Path, prefix: &str, depth: u32, max_depth: u32, out: &mut Vec<String>) {
    if depth > max_depth || out.len() > 60 {
        return;
    }
    let mut items: Vec<(String, bool)> = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || is_noise(&name) {
                continue;
            }
            items.push((name, e.path().is_dir()));
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, is_dir) in items {
        if out.len() > 60 {
            return;
        }
        if is_dir {
            let child = dir.join(&name);
            let count = std::fs::read_dir(&child)
                .map(|rd| rd.flatten().count())
                .unwrap_or(0);
            out.push(format!("{prefix}{name}/ ({count})"));
            collect_tree(&child, &format!("{prefix}  "), depth + 1, max_depth, out);
        } else {
            out.push(format!("{prefix}{name}"));
        }
    }
}

fn collect_stats(dir: &Path, depth: u32, counts: &mut std::collections::HashMap<String, usize>) {
    if depth > 3 {
        return;
    }
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let p = e.path();
            if p.is_dir() {
                if !is_noise(&name) {
                    collect_stats(&p, depth + 1, counts);
                }
            } else if let Some(ext) = p.extension() {
                let ext = ext.to_string_lossy().to_lowercase();
                if ext.len() <= 5 && !ext.is_empty() {
                    *counts.entry(ext).or_insert(0) += 1;
                }
            }
        }
    }
}

fn read_head(path: &Path, max_chars: usize) -> Option<String> {
    use std::io::Read;
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > 400_000 {
        return None;
    }
    let mut f = std::fs::File::open(path).ok()?;
    let mut buf = vec![0u8; 8192];
    let n = f.read(&mut buf).ok()?;
    buf.truncate(n);
    if buf.iter().take(400).any(|b| *b == 0) {
        return None; // 二进制
    }
    let text = String::from_utf8_lossy(&buf);
    let mut cleaned: Vec<String> = vec![];
    for line in text.lines() {
        if line.len() > 220 {
            continue;
        }
        cleaned.push(line.trim_end().to_string());
        if cleaned.len() >= 40 {
            break;
        }
    }
    let joined = cleaned.join("
");
    Some(util::truncate_chars(&joined, max_chars))
}

/// 深度线索：两层目录树、扩展名统计、git 远程、几段关键代码
pub fn deep_facts(dir: &Path) -> DeepFacts {
    let mut out = DeepFacts::default();

    let mut tree: Vec<String> = vec![];
    collect_tree(dir, "", 0, 2, &mut tree);
    out.tree = tree.join("
");

    let mut counts = std::collections::HashMap::new();
    collect_stats(dir, 0, &mut counts);
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    out.stats = list
        .iter()
        .take(8)
        .map(|(k, v)| format!("{k}x{v}"))
        .collect::<Vec<_>>()
        .join(" ");

    let git_config = dir.join(".git").join("config");
    if let Ok(text) = std::fs::read_to_string(git_config) {
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with("url = ") {
                out.git_remote = util::truncate_chars(l.trim_start_matches("url = ").trim(), 120);
                break;
            }
        }
    }

    // 先找入口文件，再补一个最大的源码文件
    let mut picked: Vec<PathBuf> = vec![];
    for depth_dir in [dir.to_path_buf(), dir.join("src"), dir.join("app")] {
        for name in CODE_NAMES {
            let p = depth_dir.join(name);
            if p.is_file() && !picked.contains(&p) {
                picked.push(p);
            }
        }
    }
    if picked.len() < 2 {
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut cands: Vec<(u64, PathBuf)> = vec![];
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().to_string();
                if p.is_file() && is_code_ext(&name) {
                    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    if size > 300 && size < 200_000 && !picked.contains(&p) {
                        cands.push((size, p));
                    }
                }
            }
            cands.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, p) in cands.into_iter().take(2) {
                picked.push(p);
            }
        }
    }

    for p in picked.into_iter().take(3) {
        if let Some(text) = read_head(&p, 900) {
            let rel = p
                .strip_prefix(dir)
                .map(|r| r.to_string_lossy().to_string())
                .unwrap_or_else(|_| p.to_string_lossy().to_string());
            out.samples.push((rel, text));
        }
    }

    out
}
