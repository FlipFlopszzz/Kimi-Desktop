# Kimi Desktop

一个基于 [Tauri](https://tauri.app/) 的 Kimi 桌面端应用，将 [Kimi](https://kimi.moonshot.cn/) 的 Web 界面封装为原生桌面应用，提供更沉浸的使用体验。

> **免责声明**：本项目为社区开源项目，与 Moonshot AI（月之暗面）及其产品 Kimi 无任何官方关联。Kimi 商标及品牌资产归 Moonshot AI 所有。

## 特性

- 🖥️ **原生桌面体验** — 基于 Tauri 构建，体积小巧 (~8MB)，资源占用低
- 🌙 **深色主题** — 启动加载页及窗口背景采用深色设计，减少视觉闪烁
- 🚀 **自动服务管理** — 应用启动时自动在后台拉起 `kimi web` 服务，退出时自动清理
- 🔗 **端口复用** — 若系统中已运行 `kimi web`，将直接复用现有服务，避免重复启动
- 🪟 **无终端弹窗** — Windows 下静默启动后端服务，不弹出额外命令行窗口

## 截图

![Kimi Desktop Screenshot](screenshots/screenshot.png)

## 安装

### 前提条件

需要先安装 [Kimi CLI](https://platform.moonshot.cn/docs/chat-cli/chat-cli-quickstart) 并确保 `kimi` 命令可在终端中直接调用：

```bash
kimi --version
```

### 下载安装包

从 [Releases](../../releases) 页面下载对应平台的安装包：

- **Windows**: `.msi` 或 `.exe` (NSIS)
- **macOS**: 待支持
- **Linux**: 待支持

### 从源码构建

```bash
# 1. 克隆仓库
git clone https://github.com/your-username/kimi-desktop.git
cd kimi-desktop

# 2. 安装前端依赖
npm install

# 3. 构建生产版本
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`。

## 开发

```bash
# 启动开发模式（支持热重载）
npm run tauri dev
```

## 项目结构

```
kimi-desktop/
├── src/                  # 前端代码（加载页）
│   └── main.js
├── src-tauri/            # Tauri / Rust 后端
│   ├── src/
│   │   └── main.rs       # 服务启动与管理逻辑
│   ├── icons/            # 应用图标
│   └── tauri.conf.json   # Tauri 配置
├── index.html            # 前端入口
└── package.json
```

## 技术栈

- **前端**: HTML / CSS / JavaScript + Vite
- **后端**: Rust + Tauri v2
- **嵌入式服务**: Kimi CLI (`kimi web`)

## 免责声明

本项目为个人/社区开源作品，旨在提升 Kimi CLI 的使用体验：

- 不隶属于 [Moonshot AI](https://www.moonshot.cn/) 或 [Kimi](https://kimi.moonshot.cn/)。
- 不对 Kimi 服务的可用性、稳定性或数据安全负责。
- 使用 Kimi 服务须遵守 Moonshot AI 的相关条款。

## License

[MIT](LICENSE)
