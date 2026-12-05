# 2026-11-30 依赖复查与更新

## 结论与范围

这是 11-28 依赖更新（`067d747`，见 [dependency-update-2026-11-28.md](dependency-update-2026-11-28.md)）之后的定时复查。本次只更新 11-28 之后发布的新稳定版；上次因兼容约束保留的项没有变化，理由仍然有效，不重复展开。

- 查询时间：2026-11-30（UTC+8）。npm 取 `dist-tags.latest`，crates.io 取最高未 yanked 稳定版。
- 覆盖：`package.json` 全部 16 个 npm 包，以及 T / N / H / A 四个 Rust workspace 的直接依赖。
- 有更新的全部已升级；没有引入预发布版本，未改应用版本号，未推送、未发布。

## 实际升级

| 依赖 | 前 | 后 |
|---|---|---|
| @tauri-apps/api | 2.12.5 | 2.13.0 |
| @tauri-apps/cli | 2.12.6 | 2.13.0 |
| lucide-react | 1.82.0 | 1.84.0 |
| tauri | 2.12.7 | 2.13.0 |
| tauri-build | 2.7.6 | 2.8.0 |

`tauri 2.13.0` 要求 `tauri-utils ~2.11.0`，而当时锁定的 `tauri-plugin 2.7.4` 要求 `~2.10.4`，两者无法共存。因此同时把 `tauri-plugin` 升到 2.8.0、`tauri-utils` 升到 2.11.0。由此联动带入的传递依赖变化（同一 `Cargo.lock` 内）：

- `wry 0.57.4 → 0.58.2`、`tao 0.37.3 → 0.38.0`、`tray-icon 0.25.1 → 0.27.0`、`tauri-runtime(-wry) → 2.13.0`、`tauri-macros / tauri-codegen → 2.8.0`。
- 移除了 `syn 1`、`toml 0.8`、`toml_edit 0.19/0.20`、`winnow 0.5`、`web_atoms` 等旧传递版本，锁文件净减约 300 行。
- 仅 Linux 目标受影响：`webkit2gtk 2 → 3`。本项目以 Windows 为主，但该变化会进入 Linux 构建。

其余直接依赖（React 19.3.1、Vite 8.4.0、TypeScript 6.0.3、rusqlite 0.43、windows 0.62.2、imap 3.0.0-alpha.15 等）在本次查询中已是最新可用版本，未改动。

## 兼容性核查

- Tauri 2.13.0 与 `@tauri-apps/api` 2.13.0 的官方 changelog 中**没有 Breaking Changes 段落**；`tauri-build` 2.8.0 同样只有新增与修复。
- 本次未改任何源码，应用行为变化只可能来自依赖本身。编译、clippy、单测、Tauri 构建与浏览器回归均通过（见下）。
- 契约未变：应用标识、命令名、事件名、窗口 label、localStorage key、更新端点与 `latest.json` 格式均未触碰。

## 验证结果（本次实际运行）

| 项目 | 结果 | 日志 |
|---|---|---|
| `pnpm check` | 通过；单测 **221/221** | `.git/deprun-2026-11-30/check.log` |
| `pnpm build` | 成功；JS **626.25 kB** / gzip **196.70 kB**，仍有 >500 kB 告警 | `build.log` |
| `cargo test` | **223 passed / 8 ignored** | `cargo-test.log` |
| `cargo clippy --all-targets -- -D warnings` | 通过，无告警 | `clippy.log` |
| `pnpm tauri build --no-bundle` | 成功，2m12s | `tauri-build.log` |
| `pnpm test:regression` | 最终 **14/14 页**通过 | `regression-2.log` |

关于回归页的说明：首次全量运行有 4 页失败（`island-tour` ×3、`music-lyrics`），再次运行失败项却不同，属于耗时与布局断言的时序敏感问题。为排除依赖因素，做了对照：临时回退依赖重新安装后 `island-tour` 通过；恢复新依赖后单独复跑，`island-tour` 46 项检查与 `music-lyrics` 43 项检查均通过；最后全量 14/14。结论是这次升级没有引入确定性回归，但该套回归页在机器负载高时存在不稳定，后续值得加固计时方式。

未验证：真实 QQ / 微信 / 邮箱服务、真实 Cindy SQLite、混合 DPI 多屏、托盘与贴边实机体验、安装包与更新签名闭环、Linux / macOS 与远程 CI。

## 这次更新带来的新能力

### Tauri 2.13（Windows 相关）

- `browserAcceleratorKeys` / `WebviewBuilder::browser_accelerator_keys`：可控制 WebView2 的 F5、Ctrl+R、Ctrl+F、Ctrl+P 等默认浏览器快捷键。生产窗口可据此禁掉刷新与查找，避免用户误按把岛屿刷成白屏。
- `TrayIcon::set_native_icon`（`NativeIcon`）：托盘图标可使用系统自带图形，并跟随系统主题变化。托盘菜单的 `IconMenuItem` / `Submenu::set_native_icon` 也从 macOS 专属扩展到 Windows。
- `profile_identifier`（Windows 映射到 WebView2 命名 profile）：不同窗口可隔离 cookie 与本地存储；同时废弃了旧的 `data_store_identifier`。
- 新增更多预定义菜单项（`paste_and_match_style`、`delete`、`zoom_in/out`、`start_speaking` 等）与 `onNewWindow` 选项，控制 `window.open` 是否放行。
- `tauri-build` 2.8.0 把 Windows 资源文件（含应用清单）链接进包内所有目标，安装包与可执行文件的清单信息更一致。

### 前端

- `@tauri-apps/api` 2.13：`PhysicalSize.round` / `LogicalSize.round` 等取整方法，`setBadgeCount` 扩展到移动端，Linux 新增 `pacman` 打包目标。与 Windows 岛本体关系不大，但取整方法可简化窗口尺寸计算。
- `lucide-react` 1.84：新增 `football`、`ice-skate`、`shuttlecock`、`mail-send`、`stairs-arrow-*` 等图标；1.83 调整了 `party-popper` 与 `list-clock` 的图形。项目里若用到这两个图标，视觉会略有变化，属官方修正。

## 可以做的优化设计（均为建议，未实施）

1. **生产窗口关闭浏览器快捷键**：当前主窗口没有禁用 WebView2 默认快捷键，F5 / Ctrl+R 会触发页面重载，桌面应用里通常是误操作。可用新的 `browserAcceleratorKeys` 在 `tauri.conf.json` 或构建窗口时关闭，开发模式保留。需在 `pnpm tauri dev` 中实测刷新被拦截、开发者工具仍可用。
2. **托盘图标改用系统原生图形**：`tray.rs` 目前使用应用自带图标。若希望托盘在深浅色主题下自动适配，可评估 `set_native_icon`；但会失去品牌图标，属于产品取舍，不建议默认替换。
3. **窗口尺寸取整统一**：贴边收起与展开涉及 DPI 换算，可评估用 `LogicalSize.round()` 替代手写取整，减少 125% / 150% 缩放下的亚像素抖动。改动面在窗口尺寸计算处，需覆盖折叠、展开、贴边三种状态。
4. **构建体积**：单 JS 已达 626 kB，Vite 8 的提示指向 Rolldown `codeSplitting`。建议先测主岛首屏时间，再按窗口（settings / translation / launcher）懒加载，不要直接调高告警阈值。
5. **回归页计时加固**：本次暴露的时序敏感问题，建议把动画断言改为基于 `requestAnimationFrame` 计数或显式等待条件，而不是固定延时，避免 CI 偶发失败。

## 仍未升级的项（沿用 11-28 结论）

- **TypeScript 7.0.2**：`typescript-eslint` 8.74.0 的 peer 范围仍是 `>=4.8.4 <6.1.0`，升至 TS 7 会让 lint 无法运行，保留 `~6.0.3`。需等解析器支持或采用官方双轨方案。
- **imap 3.0.0-alpha.15**：稳定版 2.4.1 反而更旧，且 `imap-proto` 版本绑定，属独立迁移任务。
- **windows-future 0.100 / windows-core 0.100**：必须与 `windows` 主 crate 成套升级，当前 `windows 0.62.2` 仍依赖 0.3 / 0.62 系。
- **AirSnip 签名链（ed25519-dalek 2.2.0、sha2 0.10、rand_core 0.6）**：需专项验签兼容测试，不在定时任务中盲改信任链。
- **serde_yaml 0.9.34+deprecated**：已是“最新”但上游弃用，待评估 `serde_yaml_ng` 并做生成输出对照。

## 待人工确认

- 依赖更新提交是否合入 `main`：当前工作分支为 `chore/dependencies-2026-11-28`，本次提交叠加在其上，未推送。
- 是否要在 CI 中加入 `cargo deny` 许可证策略（上次全图检查因缺少配置失败），以及是否为回归页加固计时。
