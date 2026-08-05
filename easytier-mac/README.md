# easytier-mac

超轻量 EasyTier macOS 客户端（规划中）。

目标：菜单栏优先、最小配置即可连接、不依赖 Tauri/WebView。

方案结论与对比见 [ASSESSMENT.md](./ASSESSMENT.md)。

## 状态

当前仅完成仓库同步后的方案评估与目录占位，待确认后进入 SwiftUI 脚手架与 sidecar/RPC MVP。

## 不做什么

- 不 fork / 瘦身 `easytier-gui`
- 不复用 `easytier-frontend-lib` 的 Vue UI
- MVP 不做完整配置面板、图表、远程多机管理
