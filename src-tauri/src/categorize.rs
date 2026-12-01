use crate::scan::ProjectFacts;

fn hit(hay: &str, words: &[&str]) -> bool {
    words.iter().any(|w| hay.contains(w))
}

pub fn app_category(name: &str, path: &str) -> String {
    let h = format!("{} {}", name, path).to_lowercase();

    // 先处理几个容易误判的
    if hit(&h, &["网盘", "云盘", "netdisk", "clouddrive"]) {
        return "办公与效率".into();
    }
    if h.contains("输入法") {
        return "办公与效率".into();
    }
    if hit(&h, &["音乐", "music", "spotify", "酷狗", "kugou", "网易云", "bilibili", "哔哩"]) {
        return "影音娱乐".into();
    }
    if hit(&h, &["tavern", "酒馆", "sillytavern"]) {
        return "AI 与开发".into();
    }

    if hit(
        &h,
        &[
            "qq.exe", "wechat", "weixin", "微信", "企业微信", "dingtalk", "钉钉", "feishu", "飞书", "telegram", "discord", "kook", "腾讯会议", "wemeet", "zoom", "whatsapp", "旺旺", "陌陌", "yy语音", "歪歪", "微博", "脉脉",
        ],
    ) {
        return "通讯社交".into();
    }
    if hit(
        &h,
        &[
            "chrome", "edge", "firefox", "浏览器", "browser", "夸克", "quark", "360se", "opera",
            "brave", "vivaldi", "猎豹", "uc浏览器", "iexplore", "搜狗浏览器", "爱纯净",
            "上网入口", "导航",
        ],
    ) {
        return "浏览与网络".into();
    }
    if hit(
        &h,
        &[
            "vpn", "自由猫", "加速器", "accelerator", "frp", "花生壳", "向日葵", "远程", "teamviewer",
            "anydesk", "迅游", "uu加速", "clash", "v2ray", "proxy", "代理", "sakurafrp", "联机",
            "云电脑", "vvcloud", "顺网", "海马", "mstsc", "远程桌面", "rdp",
        ],
    ) {
        return "网络与代理".into();
    }
    if hit(
        &h,
        &[
            "password", "密码", "keepass", "bitwarden", "1password", "kaspersky", "卡巴斯基",
            "火绒", "defender", "杀毒", "加密", "360安全", "安全卫士",
        ],
    ) {
        return "安全与密码".into();
    }
    if hit(
        &h,
        &[
            "visual studio", "vscode", "code.exe", "cursor", "pycharm", "idea", "webstorm",
            "git", "github", "node", "python", "java", "jdk", "docker", "xshell", "putty",
            "mobaxterm", "windterm", "finalshell", "termius", "navicat", "dbeaver", "postman",
            "apifox", "zcode", "codex", "deepseek", "harness", "dsh", "workbuddy", "agent",
            "夏木", "夏目", "ollama", "lm studio", "comfyui", "stable diffusion", "blender",
            "unity", "godot", "sqlite", "claude", "chatgpt", "kimi", "trae", "warp",
            "terminal", "wt.exe", "powershell", "cmd.exe", "windows terminal", "sublime",
            "notepad++", "hbuilder", "chatbox", "nextchat", "豆包", "doubao", "千问", "qianwen",
            "codebuddy", "claw", "cc switch", "minimax", "wsl", "kits", "app cert", "verifier",
        ],
    ) {
        return "AI 与开发".into();
    }
    if hit(
        &h,
        &[
            "office", "word", "excel", "powerpoint", "ppt", "wps", "onenote", "notion", "obsidian",
            "typora", "marktext", "剪映", "capcut", "pdf", "acrobat", "foxit", "压缩", "7z",
            "winrar", "bandizip", "迅雷", "everything", "便签", "输入法", "sogou", "搜狗",
            "百度网盘", "baidunetdisk", "阿里云盘", "坚果云", "印象笔记", "xmind", "visio",
            "onedrive", "dropbox", "云盘", "网盘",
        ],
    ) {
        return "办公与效率".into();
    }
    if hit(
        &h,
        &[
            "音乐", "music", "网易云", "qqmusic", "spotify", "哔哩", "bilibili", "potplayer",
            "vlc", "播放器", "爱奇艺", "腾讯视频", "优酷", "obs", "录屏", "音频", "audacity",
            "foobar", "kmplayer", "mpc-hc", "抖音", "douyin", "premiere", "after effects",
            "audition", "酷狗", "kugou", "acg播放器",
        ],
    ) {
        return "影音娱乐".into();
    }
    if hit(
        &h,
        &[
            "steam", "wegame", "taptap", "epic", "游戏", "game", "启动器", "launcher", "inzoi",
            "minecraft", "我的世界", "原神", "幻兽帕鲁", "palworld", "factorio", "戴森球",
            "stardew", "星露谷", "模拟器", "emulator", "riot", "battle.net", "象棋", "xqwizard",
            "风灵", "fling", "trainer", "修改器", "start.exe", "mumu", "云游戏", "开局库",
        ],
    ) {
        return "游戏".into();
    }
    if hit(
        &h,
        &[
            "控制面板", "设置", "计算器", "记事本", "画图", "任务管理器", "磁盘", "图吧", "驱动",
            "nvidia", "logitech", "罗技", "reduct", "清理", "管家", "explorer", "cmd", "regedit",
            "设备管理器", "服务", "资源监视器", "截图", "snipaste", "pixpin", "quicklook",
            ".msc", "control.exe", "msconfig", "taskmgr", "cleanmgr", "perfmon", "eventvwr",
            "compmgmt", "printmanagement", "secpol", "dfrgui", "msinfo32", "charmap", "osk",
            "narrator", "magnify", "voiceaccess", "livecaptions", "psr", "recoverydrive",
            "iscsicpl", "odbcad32", "appverif", "vmware", "vmnetcfg", "vmplayer", "afterburner",
            "rtss", "rivatuner", "dlss", "flydigi", "飞智", "intel driver", "driver", "ext2",
            "sysdev", "administrative tools", "system information", "character map",
            "memory diagnostics", "recovery drive", "disk cleanup",
        ],
    ) {
        return "系统工具".into();
    }
    "其它".into()
}

pub fn project_category(f: &ProjectFacts) -> String {
    let h = format!(
        "{} {} {}",
        f.name.to_lowercase(),
        f.tech.to_lowercase(),
        f.pkg_desc.to_lowercase()
    );
    let n = f.name.to_lowercase();

    if n.starts_with("dsh-")
        || n.starts_with("dsh_")
        || (n.contains("dsh") && hit(&h, &["plugin", "routing", "skin", "injector", "web"]))
    {
        return "DSH 插件".into();
    }
    if hit(&n, &["tavern", "酒馆", "角色卡", "card", "世界书", "lorebook", "st-"]) {
        return "酒馆与角色卡".into();
    }
    if hit(&n, &["象棋", "棋", "chess", "gobang", "五子棋", "军棋"]) {
        return "棋类 AI".into();
    }
    if hit(
        &h,
        &["godot", "unity", "mod", "环世界", "帕鲁", "palworld", "游戏", "game", "treemod"],
    ) {
        return "游戏与 Mod".into();
    }
    if hit(
        &n,
        &["分镜", "视频", "素材", "剪辑", "音频", "img", "icon", "frame", "storyboard"],
    ) {
        return "视频与素材".into();
    }
    if hit(
        &n,
        &["vpn", "lan", "内网", "穿透", "frp", "ssh", "proxy", "代理", "联机", "net", "传输", "communication"],
    ) {
        return "网络与穿透".into();
    }
    if hit(
        &n,
        &["桌面", "启动器", "launcher", "desktop", "web-ui", "web-window", "agentui", "shell"],
    ) {
        return "桌面与启动器".into();
    }
    if hit(
        &h,
        &[
            "ai", "agent", "deepseek", "gpt", "llm", "chat", "鹈鹕", "蓬莱", "openclaw", "夏木",
            "mcp", "prompt", "rag", "bot", "智能",
        ],
    ) {
        return "AI 与 Agent".into();
    }
    if hit(
        &n,
        &["文档", "阅读", "md格式", "word", "搜索", "笔记", "知识", "教程", "report", "报告"],
    ) {
        return "文档与知识".into();
    }
    if hit(
        &n,
        &["测试", "test", "临时", "新建", "demo", "废土生成", "probe", "实验", "__pycache__"],
    ) {
        return "实验与临时".into();
    }
    "实验与临时".into()
}
