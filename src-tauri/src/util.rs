use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
mod shell {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut isize,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> *mut isize;
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// 等价于在资源管理器里「打开」：exe 带参数、url、协议、文档都走这里
    pub fn execute(file: &str, params: &str, dir: &str) -> Result<(), String> {
        if file.trim().is_empty() {
            return Err("路径为空".into());
        }
        let f = wide(file);
        let p = wide(params);
        let d = wide(dir);
        let op = wide("open");
        let dir_ptr = if dir.trim().is_empty() {
            std::ptr::null()
        } else {
            d.as_ptr()
        };
        let r = unsafe {
            ShellExecuteW(
                null_mut(),
                op.as_ptr(),
                f.as_ptr(),
                p.as_ptr(),
                dir_ptr,
                1,
            )
        };
        let code = r as isize;
        if code <= 32 {
            return Err(format!("启动失败（ShellExecute 返回 {code}）：{file}"));
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod focus {
    use std::ptr;

    type Hwnd = *mut core::ffi::c_void;
    type Handle = *mut core::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
        fn IsWindowVisible(h: Hwnd) -> i32;
        fn GetWindowTextLengthW(h: Hwnd) -> i32;
        fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
        fn SetForegroundWindow(h: Hwnd) -> i32;
        fn BringWindowToTop(h: Hwnd) -> i32;
        fn GetForegroundWindow() -> Hwnd;
        fn AttachThreadInput(a: u32, b: u32, attach: i32) -> i32;
        fn GetCurrentThreadId() -> u32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn CloseHandle(h: Handle) -> i32;
        fn QueryFullProcessImageNameW(h: Handle, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
        fn K32EnumProcesses(ids: *mut u32, cb: u32, needed: *mut u32) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SW_RESTORE: i32 = 9;

    struct Ctx {
        pids: Vec<u32>,
        windows: Vec<Hwnd>,
    }

    extern "system" fn enum_cb(h: Hwnd, lparam: isize) -> i32 {
        unsafe {
            let ctx = &mut *(lparam as *mut Ctx);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(h, &mut pid);
            if ctx.pids.contains(&pid)
                && IsWindowVisible(h) != 0
                && GetWindowTextLengthW(h) > 0
            {
                ctx.windows.push(h);
            }
            1
        }
    }

    /// 找到同一个 exe 已经在运行的窗口，把它提到前台
    pub fn find_and_focus(exe_path: &str) -> bool {
        unsafe {
            if exe_path.is_empty() {
                return false;
            }
            let target = exe_path.to_lowercase();

            let mut ids = vec![0u32; 2048];
            let mut needed: u32 = 0;
            let ok = K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut needed);
            if ok == 0 {
                return false;
            }
            let count = (needed as usize / 4).min(ids.len());

            let mut pids: Vec<u32> = vec![];
            for &pid in &ids[..count] {
                if pid == 0 {
                    continue;
                }
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h.is_null() {
                    continue;
                }
                let mut buf = vec![0u16; 1024];
                let mut size: u32 = buf.len() as u32;
                let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size);
                CloseHandle(h);
                if ok == 0 || size == 0 {
                    continue;
                }
                let p = String::from_utf16_lossy(&buf[..size as usize]).to_lowercase();
                if p == target {
                    pids.push(pid);
                }
            }
            if pids.is_empty() {
                return false;
            }

            let mut ctx = Ctx {
                pids,
                windows: vec![],
            };
            EnumWindows(enum_cb, &mut ctx as *mut Ctx as isize);
            let Some(&hwnd) = ctx.windows.first() else {
                return false;
            };

            ShowWindow(hwnd, SW_RESTORE);
            BringWindowToTop(hwnd);
            if SetForegroundWindow(hwnd) != 0 {
                return true;
            }

            let fg = GetForegroundWindow();
            let fg_thread = GetWindowThreadProcessId(fg, ptr::null_mut());
            let cur = GetCurrentThreadId();
            AttachThreadInput(cur, fg_thread, 1);
            let r = SetForegroundWindow(hwnd);
            AttachThreadInput(cur, fg_thread, 0);
            r != 0
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod focus {
    pub fn find_and_focus(_p: &str) -> bool {
        false
    }
}

/// 软件已经在跑就把它窗口提到前台，返回是否命中
pub fn focus_existing(path: &str) -> bool {
    let lower = path.to_lowercase();
    if lower.starts_with("http") || lower.contains("://") || lower.ends_with(".lnk") {
        return false;
    }
    focus::find_and_focus(path)
}

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "夏木快捷管理器";

fn run_reg(args: &[&str]) -> Option<std::process::Output> {
    let mut cmd = Command::new("reg.exe");
    cmd.args(args);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.output().ok()
}

/// 是否已设置开机自启
pub fn autostart_enabled() -> bool {
    match run_reg(&["query", RUN_KEY, "/v", RUN_NAME]) {
        Some(o) => o.status.success(),
        None => false,
    }
}

/// 设置 / 取消开机自启
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.display());
        let out = run_reg(&[
            "add", RUN_KEY, "/v", RUN_NAME, "/t", "REG_SZ", "/d", &val, "/f",
        ])
        .ok_or_else(|| "无法调用 reg.exe".to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
    } else {
        let _ = run_reg(&["delete", RUN_KEY, "/v", RUN_NAME, "/f"]);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
mod lang {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }

    pub fn system_language() -> String {
        let id = unsafe { GetUserDefaultUILanguage() } as u32;
        // 主语言 ID 低 10 位：0x04 = 中文
        if (id & 0x3ff) == 0x04 {
            "zh-CN".to_string()
        } else {
            "en-US".to_string()
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod lang {
    pub fn system_language() -> String {
        "en-US".to_string()
    }
}

/// 设置里选 auto 时跟随系统
pub fn effective_language(setting: &str) -> String {
    let s = setting.trim();
    if s.is_empty() || s == "auto" {
        lang::system_language()
    } else {
        s.to_string()
    }
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn mtime_ms(p: &Path) -> i64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn fnv64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

pub fn id_for(key: &str) -> String {
    format!("{:016x}", fnv64(&key.to_lowercase()))
}

pub fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            T[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn png_data_uri(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    Some(format!("data:image/png;base64,{}", b64(&bytes)))
}

pub fn run_ps(script: &Path, args: &[String]) -> Result<(), String> {
    if !script.exists() {
        return Err(format!("脚本缺失: {}", script.display()));
    }
    let mut cmd = Command::new("powershell.exe");
    cmd.arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(script);
    for a in args {
        cmd.arg(a);
    }
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output().map_err(|e| format!("启动 PowerShell 失败: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let so = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "PowerShell 执行失败: {} {}",
            err.trim(),
            so.trim()
        ));
    }
    Ok(())
}

pub fn run_ps_sta(script: &Path, args: &[String]) -> Result<(), String> {
    if !script.exists() {
        return Err(format!("脚本缺失: {}", script.display()));
    }
    let mut cmd = Command::new("powershell.exe");
    cmd.arg("-NoProfile")
        .arg("-STA")
        .arg("-NonInteractive")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(script);
    for a in args {
        cmd.arg(a);
    }
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().map_err(|e| format!("启动 PowerShell 失败: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

/// 系统原生选择器：mode = folder | file；返回空串表示取消
pub fn pick_path(data_dir: &Path, mode: &str, initial: &str) -> Result<String, String> {
    let script = ensure_script(data_dir, "pick.ps1", include_str!("../resources/pick.ps1"))?;
    let tmp = data_dir.join("tmp");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let out = tmp.join(format!("pick_{}.txt", now_ms()));
    let _ = std::fs::remove_file(&out);
    run_ps_sta(
        &script,
        &[
            mode.to_string(),
            out.to_string_lossy().to_string(),
            initial.to_string(),
        ],
    )?;
    let picked = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_file(&out);
    Ok(picked.trim().to_string())
}

/// 拉取可用模型列表
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

pub fn list_models(
    data_dir: &Path,
    base_url: &str,
    api_key: &str,
) -> Result<Vec<ModelInfo>, String> {
    if api_key.trim().is_empty() {
        return Err("先填写 API Key".to_string());
    }
    let script = ensure_script(
        data_dir,
        "list_models.ps1",
        include_str!("../resources/list_models.ps1"),
    )?;
    let tmp = data_dir.join("tmp");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let stamp = now_ms();
    let req_file = tmp.join(format!("models_req_{stamp}.json"));
    let out_file = tmp.join(format!("models_out_{stamp}.json"));
    let _ = std::fs::remove_file(&out_file);
    let payload = serde_json::json!({ "baseUrl": base_url, "apiKey": api_key });
    std::fs::write(&req_file, payload.to_string()).map_err(|e| e.to_string())?;
    run_ps(
        &script,
        &[
            req_file.to_string_lossy().to_string(),
            out_file.to_string_lossy().to_string(),
        ],
    )?;
    let text = std::fs::read_to_string(&out_file).map_err(|e| format!("读取模型列表失败: {e}"))?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析模型列表失败: {e}"))?;
    if v.get("ok").and_then(|x| x.as_bool()) != Some(true) {
        return Err(v
            .get("error")
            .and_then(|x| x.as_str())
            .unwrap_or("拉取失败")
            .to_string());
    }
    let models: Vec<ModelInfo> = v
        .get("models")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|m| serde_json::from_value::<ModelInfo>(m.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    if models.is_empty() {
        return Err("接口没有返回模型".to_string());
    }
    Ok(models)
}

pub fn ensure_script(data_dir: &Path, name: &str, content: &str) -> Result<PathBuf, String> {
    let dir = data_dir.join("scripts");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(name);
    // Windows PowerShell 5.1 只有带 BOM 时才按 UTF-8 读脚本，否则中文规则会乱码
    let mut body: Vec<u8> = vec![0xEF, 0xBB, 0xBF];
    body.extend_from_slice(content.as_bytes());
    std::fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}

/// 打开目录 / 文件 / 网址（交给系统默认程序）
pub fn open_target(target: &str) -> Result<(), String> {
    let t = target.trim();
    if t.is_empty() {
        return Err("路径为空".into());
    }
    if !t.starts_with("http://") && !t.starts_with("https://") && !t.contains("://") {
        if !Path::new(t).exists() {
            return Err(format!("路径不存在：{t}"));
        }
    }
    shell::execute(t, "", "")
}

/// 启动一个软件（保留快捷方式里的参数，比如 Chrome 的 --app-id）
pub fn launch(path: &str, args: &str, workdir: &str) -> Result<(), String> {
    let p = path.trim();
    if p.is_empty() {
        return Err("路径为空".into());
    }
    if !p.contains("://") && !Path::new(p).exists() {
        return Err(format!("目标不存在：{p}"));
    }
    shell::execute(p, args.trim(), workdir.trim())
}

/// 在资源管理器中定位
pub fn reveal(path: &str) -> Result<(), String> {
    let pb = Path::new(path);
    if !pb.exists() {
        return Err(format!("路径不存在：{path}"));
    }
    let mut cmd = Command::new("explorer.exe");
    if pb.is_dir() {
        cmd.arg(path);
    } else {
        cmd.arg("/select,").arg(path);
    }
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// 在目录里开终端（优先 Windows Terminal，回退 cmd）
pub fn open_terminal(dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("目录不存在：{dir}"));
    }
    let mut wt = Command::new("wt.exe");
    wt.arg("-d").arg(dir);
    if wt.spawn().is_ok() {
        return Ok(());
    }
    let mut cmd = Command::new("cmd");
    cmd.arg("/C")
        .arg("start")
        .arg("")
        .arg("cmd")
        .arg("/K")
        .arg("cd /d")
        .arg(dir);
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// 用 VSCode 打开（找不到就回退资源管理器）
pub fn open_vscode(dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("目录不存在：{dir}"));
    }
    for c in ["code.cmd", "code.exe"] {
        let mut cmd = Command::new(c);
        cmd.arg(dir);
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if cmd.spawn().is_ok() {
            return Ok(());
        }
    }
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let guesses = [
        format!("{local}\\Programs\\Microsoft VS Code\\Code.exe"),
        "C:\\Program Files\\Microsoft VS Code\\Code.exe".to_string(),
    ];
    for g in guesses {
        if Path::new(&g).exists() {
            let mut cmd = Command::new(&g);
            cmd.arg(dir);
            if cmd.spawn().is_ok() {
                return Ok(());
            }
        }
    }
    reveal(dir)
}

pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    s.chars().take(max).collect::<String>() + "…"
}

pub fn sanitize_line(s: &str) -> String {
    s.replace(['\r', '\n', '\t'], " ").trim().to_string()
}
