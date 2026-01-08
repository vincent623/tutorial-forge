# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

TutorialForge 是一个基于截图的教程生成器桌面应用程序，使用 Tauri 2.0 构建。它可以捕获截图（手动或自动），并帮助创建带有 AI 生成描述的分步教程。

## 命令

```bash
# 前端开发
bun run dev          # 启动 Vite 开发服务器 (端口 5173)
bun run build        # 构建前端生产版本

# Tauri 开发
cargo tauri dev      # 启动 Tauri 开发窗口
cargo tauri build    # 构建生产版本

# Rust 工作区
cargo build          # 构建所有工作区 crate
cargo test           # 运行所有 crate 的测试
cargo check          # 类型检查所有 crate
```

## 架构

### 前端 (React + TypeScript)

位于 `src/`。使用 Tauri 插件实现原生能力：
- `@tauri-apps/api/core` - 用于调用 Rust 命令的核心 API
- `@tauri-apps/api/event` - 事件系统，用于异步通信
- `@tauri-apps/plugin-dialog` - 文件保存/打开对话框
- `@tauri-apps/plugin-fs` - 文件系统访问
- `@tauri-apps/plugin-global-shortcut` - 全局快捷键

### 后端 (Rust + Tauri)

工作区结构位于 `crates/` 和 `src-tauri/`：

- **forge-core** - 核心数据模型 (`Tutorial`, `TutorialStep`) 和序列化
- **forge-capture** - 使用 `screenshots` crate 进行屏幕捕获；处理全局快捷键 (Cmd+Shift+S)
- **forge-ai** - AI 描述生成；支持 Ollama（本地）、SiliconFlow、OpenAI 和自定义端点
- **forge-export** - 使用 `minijinja` 模板导出为 Markdown 和 HTML 格式
- **src-tauri** - 主 Tauri 应用程序；注册命令、管理应用状态、处理事件

### 通信模式

1. 前端通过 `invoke('command_name', args)` 调用 Rust 命令
2. Rust 通过 `app_handle.emit('event-name', payload)` 发送事件
3. 前端通过 `listen<T>('event-name', callback)` 监听事件

关键事件：`auto-capture`, `shortcut-capture`

### 状态管理

应用状态位于 `src-tauri/src/state.rs`，通过 `Arc<AppState>` 共享：
- `capturer: Mutex<ScreenCapturer>` - 截图能力
- `tutorial: Mutex<Tutorial>` - 当前教程数据

## 关键文件

- `src/App.tsx` - 主应用程序组件
- `src-tauri/src/main.rs` - Tauri 入口点和命令注册
- `src-tauri/src/commands.rs` - Tauri 命令实现
- `src-tauri/src/state.rs` - 应用状态管理
- `crates/forge-ai/src/lib.rs` - AI 提供商实现
