# EasyTier 超轻量 macOS 客户端：方案评估

> 评估日期：2026-08-05  
> 分支：`cursor/easytier-mac-client-a7f4`  
> 结论：**新建独立 SwiftUI 轻量客户端，不基于 easytier-gui 改造。**

---

## 1. 现有客户端盘点

| 组件 | 技术栈 | 定位 |
|------|--------|------|
| `easytier-gui` | Tauri 2 + Vue 3 + PrimeVue + Tailwind；进程内链接完整 `easytier` crate | 官方跨平台完整 GUI（Win/Mac/Linux + Android） |
| `easytier-web` + `frontend-lib` | Axum + Vue 共享组件库（~4k LOC） | Web 控制台 / GUI 共享配置与状态 UI |
| `easytier-core` / `easytier-cli` | 纯 Rust CLI | 守护进程 + RPC 控制 |
| `easytier-ffi` | `cdylib` C ABI（已有 C# 示例） | 嵌入式：parse / run / stop / status |
| `easytier-android-jni` / `easytier-ohrs` | JNI / NAPI | 移动端嵌入，与 Mac 无关 |

**仓库内没有原生 Swift / SwiftUI / AppKit Mac 客户端。**  
唯一相关 Swift 代码是 `tauri-plugin-vpnservice/ios/` 下的 iOS 桩。

---

## 2. 为什么不改 easytier-gui

`easytier-gui` 已经具备成熟的 macOS 支持（tray、elevate、launchd、双架构 CI、Homebrew cask），但它的重量是**架构性**的，不是功能多少的问题：

1. **运行时重**：WKWebView + Vue + PrimeVue + Chart.js + 完整 easytier 进程内嵌入
2. **UI 职责重**：共享 `frontend-lib` 覆盖完整配置编辑、远程管理、图表、多模式（普通 / 系统服务 / 远程 RPC）
3. **目标冲突**：官方 GUI 追求功能完整与跨平台一致；超轻量 Mac 客户端追求 menubar、秒开、最小依赖
4. **瘦身成本高**：砍掉 WebView/Vue 等于重写；保留它们则无法称为「超轻量」

结论：easytier-gui 继续作为**完整桌面客户端**；轻量 Mac 客户端应另起路径，避免互相拖累。

---

## 3. 推荐方案：新建 `easytier-mac`

### 产品形态（MVP）

- 菜单栏（menubar）优先，可选设置窗口
- 核心动作：填 network name / secret（或粘贴 TOML）→ 连接 / 断开
- 状态：本机 IP、peer 数量、连接状态
- 可选：登录启动 / launchd 常驻
- **不做**：完整配置表单、图表、远程多机管理、ACL 编辑（留给 CLI / GUI / Web）

### 控制面选型

| 方案 | 说明 | 建议 |
|------|------|------|
| **A. Sidecar + TOML + RPC** | 随应用分发或调用已安装的 `easytier-core`，用配置文件 + RPC portal（默认 `127.0.0.1:15888`）控制 | **运维简单、进程隔离，首选用于 MVP** |
| **B. 链接 `easytier-ffi`** | Swift 直接调用 C ABI：`parse_config` / `run_network_instance` / `retain_network_instance` / `collect_network_infos` | **进程内嵌入更紧凑；需扩展 FFI 若缺元数据/多实例 API** |
| C. 复用 Tauri/Vue | 不适合超轻量目标 | 否 |

特权与 TUN：与现有 GUI 相同，仍需管理员提权或未来走 `macos-ne`（Network Extension）。MVP 可先对齐 GUI 的 elevate + launchd 思路。

### 技术栈建议

- **UI**：SwiftUI + MenuBarExtra（macOS 13+）
- **Core**：方案 A 起步；需要更紧集成时切方案 B
- **目录**：本目录 `easytier-mac/`，不并入 `easytier-gui`
- **分发**：独立 `.app` / 可选后续 Homebrew formula（与 `easytier-gui` cask 并存）

---

## 4. 与现有代码的复用边界

**可复用（概念 / 协议，非 UI）：**

- TOML 配置模型（`TomlConfigLoader`）
- RPC portal 协议（`easytier/src/proto/`）
- `easytier-ffi` C API 与 C# 示例的调用模式
- GUI 中 macOS elevate / launchd service 的行为设计（用 Swift 重写，不拷贝 Tauri 代码）

**不要复用：**

- `easytier-frontend-lib` Vue 组件
- Tauri 窗口 / tray / WebView 壳
- Android VPN plugin 路径

---

## 5. 建议落地顺序

1. **脚手架**：Xcode SwiftUI MenuBarExtra 工程骨架（本仓库 `easytier-mac/`）
2. **连接 MVP**：spawn/连接 `easytier-core`，读写最小 TOML，RPC 查询状态
3. **状态 UI**：菜单栏图标 + 简短 peer/IP 信息
4. **提权与常驻**：管理员启动 / launchd（对齐现有 service 行为）
5. **可选增强**：切到 `easytier-ffi` 进程内嵌入；评估 `macos-ne` 是否做 App Store 路径

---

## 6. 决策摘要

| 问题 | 答案 |
|------|------|
| 在现有 GUI 上改？ | **否** — 重量来自 WebView + 全功能前端，无法瘦成超轻量 |
| 新建？ | **是** — SwiftUI menubar 客户端 |
| Core 怎么控？ | MVP 用 **sidecar + RPC**；需要时再上 **easytier-ffi** |
| 与官方 GUI 关系？ | 并存：GUI = 完整；本客户端 = 轻量 Mac 日常连接 |
