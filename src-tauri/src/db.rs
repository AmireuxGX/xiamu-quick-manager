use serde::{Deserialize, Serialize};
use std::path::Path;

pub const APP_CATEGORIES: [&str; 10] = [
    "通讯社交",
    "浏览与网络",
    "网络与代理",
    "AI 与开发",
    "安全与密码",
    "办公与效率",
    "影音娱乐",
    "游戏",
    "系统工具",
    "其它",
];

pub const PROJECT_CATEGORIES: [&str; 10] = [
    "AI 与 Agent",
    "酒馆与角色卡",
    "游戏与 Mod",
    "棋类 AI",
    "网络与穿透",
    "桌面与启动器",
    "视频与素材",
    "DSH 插件",
    "文档与知识",
    "实验与临时",
];

pub const APP_FALLBACK: &str = "其它";
pub const PROJECT_FALLBACK: &str = "实验与临时";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub workdir: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub launch_count: u32,
    #[serde(default)]
    pub last_used: i64,
    #[serde(default)]
    pub history: Vec<i64>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub added_at: i64,
    #[serde(default)]
    pub custom_category: bool,
    /// 运行时填充：data:image/png;base64,... 不落盘
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

fn default_category() -> String {
    APP_FALLBACK.to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default = "default_project_category")]
    pub category: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub tech: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub has_readme: bool,
    #[serde(default)]
    pub generated_readme: bool,
    /// 生成 README 时用的摘要，用于判断「摘要变了、README 该刷新了」
    #[serde(default)]
    pub readme_summary: String,
    /// active | new | missing
    #[serde(default = "active_status")]
    pub status: String,
    #[serde(default)]
    pub last_modified: i64,
    #[serde(default)]
    pub entry_count: u32,
    #[serde(default)]
    pub ai_at: i64,
    #[serde(default)]
    pub human_edited: bool,
    #[serde(default)]
    pub ignored: bool,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub seen_at: i64,
}

fn default_project_category() -> String {
    PROJECT_FALLBACK.to_string()
}
fn active_status() -> String {
    "active".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Categories {
    pub app: Vec<String>,
    pub project: Vec<String>,
}

impl Default for Categories {
    fn default() -> Self {
        Categories {
            app: APP_CATEGORIES.iter().map(|s| s.to_string()).collect(),
            project: PROJECT_CATEGORIES.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// 管家的待确认建议
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub id: String,
    /// app_category | new_app_category | project_category | new_project_category
    pub kind: String,
    pub target_id: String,
    pub target_name: String,
    #[serde(default)]
    pub current: String,
    pub suggested: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub created_at: i64,
    /// pending | applied | dismissed
    #[serde(default = "pending_status")]
    pub status: String,
}

fn pending_status() -> String {
    "pending".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    #[serde(default)]
    pub total_tokens: u64,
    #[serde(default)]
    pub calls: u64,
    #[serde(default)]
    pub app_tokens: u64,
    #[serde(default)]
    pub project_tokens: u64,
    #[serde(default)]
    pub category_tokens: u64,
    #[serde(default)]
    pub test_tokens: u64,
    #[serde(default)]
    pub last_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub root: String,
    pub auto_ai: bool,
    pub hotkey: String,
    pub hide_on_launch: bool,
    pub theme: String,
    pub reduce_motion: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "auto_lang")]
    pub language: String,
    #[serde(default)]
    pub onboarded: bool,
}

fn auto_lang() -> String {
    "auto".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            api_key: String::new(),
            base_url: "https://api.deepseek.com".to_string(),
            model: "deepseek-chat".to_string(),
            root: String::new(),
            auto_ai: true,
            hotkey: "Alt+Q".to_string(),
            hide_on_launch: true,
            theme: "light".to_string(),
            reduce_motion: false,
            start_minimized: false,
            language: "auto".to_string(),
            onboarded: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Db {
    #[serde(default)]
    pub apps: Vec<AppEntry>,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub categories: Categories,
    #[serde(default)]
    pub suggestions: Vec<Suggestion>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub usage: Usage,
}

impl Db {
    pub fn load(path: &Path) -> Db {
        let mut db = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str::<Db>(&text).unwrap_or_default(),
            Err(_) => Db::default(),
        };
        if db.categories.app.is_empty() {
            db.categories.app = APP_CATEGORIES.iter().map(|s| s.to_string()).collect();
        }
        if db.categories.project.is_empty() {
            db.categories.project = PROJECT_CATEGORIES.iter().map(|s| s.to_string()).collect();
        }
        db
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn find_app(&self, id: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|a| a.id == id)
    }

    pub fn has_app_category(&self, name: &str) -> bool {
        self.categories.app.iter().any(|c| c == name)
    }

    pub fn has_project_category(&self, name: &str) -> bool {
        self.categories.project.iter().any(|c| c == name)
    }

    pub fn pending_suggestions(&self) -> Vec<Suggestion> {
        self.suggestions
            .iter()
            .filter(|s| s.status == "pending")
            .cloned()
            .collect()
    }
}
