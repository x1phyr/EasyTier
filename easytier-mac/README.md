# easytier-mac / GUI 轻量模式

本目录用于记录 **在 `easytier-gui` 上增加轻量模式** 的方案（见 [ASSESSMENT.md](./ASSESSMENT.md)）。

实现代码位于：

- `easytier-gui/src/composables/uiProfile.ts`
- `easytier-gui/src/components/LightConnect.vue`
- `easytier-gui/src/pages/index.vue`（完整 / 轻量切换）
- `easytier-gui/src/composables/tray.ts`（托盘菜单增强）

## 使用

底部菜单 →「轻量模式」/「完整模式」，或通过系统托盘菜单切换。

轻量模式提供：网络名、密钥、公共服务器、连接/断开、基础状态；完整配置仍走完整界面。
