# 追番养肥看板 Pro (Tauri 桌面版)

极简编辑风格的追番养肥与系列原作管理看板，支持系列正篇小说/漫画库、改编跳跃区间、多级外传树、多选年份与声优筛选、追番日历、本地文件一键调用，以及**程序内网页/直链视频播放器**。

## 绿色单文件 EXE 特性

- **体积小巧**：基于 Tauri 2 + 系统自带 WebView2（Windows 10/11 原生内置），启用 `lto = true`、`opt-level = "s"`、`strip = true` 与 `--no-bundle` 编译为**绿色单文件** `追番养肥看板Pro.exe`（通常约 4~6 MB，免安装、双击即用）。
- **绿色便携存储**：数据自动保存在程序同目录 `AnimeTrackerData/anime_tracker_data.json`（若所在目录只读则回退到系统本地应用目录），也可在左侧栏随时自定义或迁移存储目录。
- **大数据量流畅运行**：采用防抖异步写入 + 退出自动刷盘、预计算搜索索引、卡片按需分批渲染，支持录入大量番剧与分集记录而不卡顿。
- **程序内播放视频**：支持内置剧场弹窗直接播放直链视频（`.mp4` / `.webm` / `.m3u8` 等）或嵌入播放器网页（B 站 / YouTube / Vimeo 等），同时支持一键调用外部默认浏览器或本地播放器打开。

## GitHub 云端自动编译 EXE

仓库已配置 `.github/workflows/build.yml` 工作流（Windows 云端构建环境）：

1. 将本项目全部源码文件（包含 `src/`、`src-tauri/`、`package.json`、`.github/` 等）推送到 GitHub 仓库的 `main` 或 `master` 分支。
2. 打开仓库页面的 **Actions** 标签页，等待工作流自动完成：
   - 配置 Node.js 22 与 Rust 工具链
   - 安装依赖并执行 TypeScript 类型检查（`npm run lint`）
   - 编译生成 Tauri 单文件 EXE（`npm run tauri:build`）
3. 编译完成后，在该次 Action 运行详情底部的 **Artifacts** 中下载 `anime-tracker-pro-windows-exe`，解压即可直接运行 `追番养肥看板Pro.exe`。

## 本地开发与构建

```bash
npm install
npm run dev          # 启动前端开发服务器（端口 3000）
npm run lint         # TypeScript 类型检查
npm run tauri:dev    # 启动 Tauri 桌面窗口调试（需本机已安装 Rust）
npm run tauri:build  # 编译生成绿色单文件 EXE（src-tauri/target/release/anime-tracker-pro.exe）
```
