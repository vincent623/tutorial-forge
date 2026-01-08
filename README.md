# TutorialForge

一个基于截图的教程生成器桌面应用程序，使用 Tauri 2.0 构建。捕获截图、整理步骤、生成 AI 描述，并导出为 Markdown 或 HTML。

![TutorialForge](https://via.placeholder.com/1200x600/1a1a2e/ffffff?text=TutorialForge)

## 功能特性

- **截图捕获** - 通过快捷键 (Cmd+Shift+S) 手动捕获或点击/按键时自动捕获
- **步骤管理** - 整理教程步骤，支持拖拽排序
- **AI 描述** - 使用 Ollama（本地）、OpenAI、硅基流动或自定义 API 生成步骤描述
- **多种导出** - 导出为 Markdown、HTML 或嵌入图片的独立 HTML 文件
- **项目保存/加载** - 将教程保存和加载为 JSON 文件

## 快速开始

### 前置条件

- [Bun](https://bun.sh/) - 前端包管理
- [Rust](https://rustup.rs/) - 后端开发
- [Tauri 2.0](https://tauri.app/) - 桌面框架

### 安装

```bash
# 安装依赖
bun install

# 安装 Rust 依赖
cargo fetch
```

### 开发

```bash
# 前端开发服务器
bun run dev

# Tauri 开发窗口（另一个终端）
cargo tauri dev
```

### 构建

```bash
# 构建前端
bun run build

# 构建 Tauri 应用
cargo tauri build
```

## 使用方法

1. **捕获** - 按 `Cmd+Shift+S` (Mac) 捕获截图
2. **整理** - 重新排序步骤并编辑描述
3. **生成** - 点击 AI 按钮自动生成描述
4. **导出** - 导出为 Markdown 或 HTML 格式

## 架构

```
tutorial-forge/
├── src/                    # React 前端
│   ├── App.tsx            # 主应用
│   └── components/        # UI 组件
├── crates/                # Rust crate
│   ├── forge-core/       # 核心数据模型
│   ├── forge-capture/    # 截图捕获
│   ├── forge-ai/         # AI 描述生成
│   └── forge-export/     # 导出功能
└── src-tauri/            # Tauri 应用
```

## 配置

可在设置中配置 AI 提供商：
- **Ollama** - 本地 LLM（如 llava, bakllava）
- **硅基流动** - 云端 API
- **OpenAI** - OpenAI API
- **自定义** - 任何 OpenAI 兼容的端点

## 许可证

MIT
