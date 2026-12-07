# 追番养肥看板 Pro

极简编辑风格的追番养肥与系列原作管理看板，支持系列正篇小说/漫画库、改编跳跃区间、多级外传树、多选年份与声优筛选、以及追番日历。

## GitHub 云端自动编译

仓库已配置 `.github/workflows/build.yml` 工作流：

1. 将本项目全部源码文件上传 / 推送到 GitHub 仓库（`main` 或 `master` 分支）。
2. 打开仓库页面的 **Actions** 标签页，工作流会自动执行：
   - 安装依赖（`npm install` / `npm ci`）
   - 类型检查（`npm run lint`）
   - 生产编译（`npx vite build --base=./`）
3. 编译完成后，可在该次 Action 运行详情底部的 **Artifacts** 中直接下载 `anime-tracker-dist` 编译产物（`dist/` 静态网站包，解压即可部署或托管）。

## 本地开发与构建

```bash
npm install
npm run dev      # 启动本地开发服务器（端口 3000）
npm run lint     # TypeScript 类型检查
npm run build    # 生成 dist/ 生产构建产物
```
