# EasyTier GUI 轻量模式方案

> 更新：2026-08-05  
> 分支：`cursor/easytier-mac-client-a7f4`  
> **修订结论：在现有 `easytier-gui` 上增加「轻量模式」（UI profile），不另建 Swift 客户端。**

---

## 决策变更

此前评估倾向独立 SwiftUI 客户端以追求「超轻量」运行时。按产品方向调整为：

| 问题 | 答案 |
|------|------|
| 在 easytier-gui 上改？ | **是** — 增加 `ui_profile: full \| light` |
| 新建原生 Mac App？ | 暂缓；若未来需要真·菜单栏原生重量再考虑 |
| 控制面？ | **复用现有** `GUIRemoteClient` / Tauri commands / Mode（normal/service/remote） |

轻量模式解决的是 **交互重量**（配置表单、多实例、图表），不是 WebView 进程内存。同一套后端，两套前端密度。

---

## 架构

```
app_mode      = normal | service | remote   // 已有：后端连接方式
ui_profile    = full | light                // 新增：界面密度，与 mode 正交
```

- **完整模式**：现有 `RemoteManagement`（多实例、完整配置、状态/图表）
- **轻量模式**：单网连接面板（名称/密钥/公共服务器）+ 状态条 + 强化托盘

---

## MVP 范围（本分支）

1. `ui_profile` 持久化与菜单切换
2. `LightConnect` 紧凑连接页
3. 托盘：运行状态图标、tooltip、连接/断开入口
4. 一键切回完整界面
5. 轻量窗口尺寸（约 420×520）

## 后续可完善

- 登录启动（`@tauri-apps/plugin-autostart` 已依赖未接线）
- 托盘菜单 popover 式窗口定位
- Secure mode / credential UI
- 轻量路径下懒加载 Chart.js 等（减小首屏）
