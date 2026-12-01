# 夏木快捷管理器

[English](README.md) · **简体中文**

[![build](https://github.com/AmireuxGX/xiamu-quick-manager/actions/workflows/build.yml/badge.svg)](https://github.com/AmireuxGX/xiamu-quick-manager/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6.svg)](#系统要求)
[![Release](https://img.shields.io/badge/release-v0.2.0-0A84FF.svg)](../../releases)

一个 Windows 桌面启动台：把常用软件和项目收进一个窗口，按使用频率排序；可选的 AI 管家能认软件、读项目、写摘要。

![总览](docs/screenshot-overview-zh.png)

## 为什么做这个

快捷方式散在桌面、开始菜单和好几个文件夹里；项目文件夹光看名字根本分不清谁是谁。这个工具把两边都扫进来、分好组、按真实使用频率排序，并让 AI 读目录结构、看几段源码，把每个项目「到底是干什么的」写清楚。

## 功能

### 软件
- 扫描用户/全局开始菜单和桌面上的快捷方式，解析真实 exe 与启动参数，提取图标
- 记录启动次数，按 `次数 × 时间衰减` 排序，常用的自动往前排，旧计数不会霸榜
- 已在运行的软件再点一次，会把它的窗口提到前台，而不是重复启动
- 分组：通讯社交、浏览与网络、网络与代理、AI 与开发、安全与密码、办公与效率、影音娱乐、游戏、系统工具、其它，可增删改
- 拖一个 exe 进窗口即可添加；右键可启动、置顶、改分组、重命名、定位、隐藏、移除

### 搜索
- 支持名字、全拼、**拼音首字母**（`kk` → 夸克浏览器）、路径、项目标签、一句话介绍、技术栈、分类
- 结果会标出命中来源（`#标签`、介绍、技术栈、分类）
- 右键结果直接启动、打开目录、用 VS Code 打开或在终端打开

### 项目
- 选一个目录，自动识别每个子项目的类型（Tauri / Node / React / Python / Godot / C# / 静态站点 / 素材）
- 深度分析会把两层目录树、文件类型统计、git 远程地址、README 摘录和最多三段关键代码交给模型，所以摘要讲的是「项目做什么」，而不是「疑似 AI 项目」
- 给没有 README 的项目生成说明；**你手写的 README 一个字都不会动**

### AI 管家
- 对不认识的软件给出分组建议；没把握时会联网查官网，并在建议里标注「已联网核对」
- 也能体检分组结构（合并、改名、删除、新建）
- **所有改动都要你确认**：建议以卡片形式出现，可应用、改到其它分组或忽略；忽略过的不会再来烦你
- AI 生成的分类、摘要和 README 跟随界面语言：中文界面写中文，英文界面写英文

### 本地优先
- 所有数据都在 exe 同目录的 JSON 文件里（只读位置会自动退回 `%APPDATA%\XiamuQuick`）
- 联网只发生在你自己配置的 OpenAI 兼容接口上

## 安装

1. 到 [Releases](../../releases) 下载 `XiamuQuick-windows-x64.zip`，解压到任意目录
2. 双击 `XiamuQuick.exe`，免安装、不需要管理员权限
3. Windows 11 自带 WebView2；Windows 10 如果窗口空白，装一次 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)

首次启动是三步向导：选项目目录 → 填 DeepSeek Key（可跳过）→ 开始。界面语言跟随 Windows 显示语言，可在 **设置 → 界面语言** 切换。

![首次启动](docs/screenshot-wizard.png)

| 软件 | 设置 |
| --- | --- |
| ![软件](docs/screenshot-apps-zh.png) | ![设置](docs/screenshot-settings-zh.png) |

## 系统要求

- Windows 10/11 x64
- WebView2 运行时
- 开发需要：Node.js 20+、pnpm、Rust 1.77+、MSVC 生成工具

## 使用

- `Alt+Q` 呼出/收起窗口（被占用时自动退回 `Ctrl+Alt+Space`）
- `Ctrl+K` 聚焦搜索，`Ctrl+1…4` 切换页签
- 关闭窗口只是收进托盘
- 所有 AI 功能都可不用：不填 Key 也能正常扫描、分组、搜索、启动

## 隐私

- API Key 只存在本地数据文件里，只发给你配置的接口
- AI 请求包含：软件名与安装路径；项目目录树、文件类型统计、git 地址、README 摘录和最多三段短代码
- 不会上传完整文件、`.env`、密钥和证书

## 从源码构建

```powershell
pnpm install
node node_modules/vite/bin/vite.js build       # 前端 -> dist/
cd src-tauri
cargo build --release                          # -> target/release/xiamu_quick_manager.exe
cd ..
./scripts/package.ps1                          # 输出便携包到 dist-portable/
```

`install.ps1` 会把 exe 复制到 `%LOCALAPPDATA%\Programs\XiamuQuick` 并创建快捷方式，`-Target` 可改位置。

> pnpm 11 会拦截未批准的构建脚本，所以前端直接用 Vite 构建，不走 `pnpm run`。

## 目录结构

```
src/                 React 前端（页面、组件、i18n）
src-tauri/src/       Rust 后端（扫描、存储、AI、托盘、开机自启）
src-tauri/resources/ PowerShell 辅助脚本（扫快捷方式、调模型、文件选择器）
scripts/             打包脚本
```

## 路线图

见 [ROADMAP.md](ROADMAP.md)。欢迎提交 PR，动手前先看 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

[MIT](LICENSE)
