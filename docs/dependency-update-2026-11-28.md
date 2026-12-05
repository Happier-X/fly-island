# 2026-11-28 依赖更新与收尾核查

## 结论与边界

- 基线提交：`9a427da`；分支：`chore/dependencies-2026-11-28`。承接超时任务 `706041fb-6186-4487-bbc5-37147a0002d3`，不是重新做一轮大迁移。
- 前端、Tauri、NSH、NSH host 与 AirSnip 四份 Rust 锁文件已更新；版本号仍为 Tauri 3.6.0 / NSH 0.2.0 / AirSnip 0.11.0，不发布、不推送。
- **不是“所有依赖均已最新稳定、所有检查全绿”**：TypeScript、邮件协议、Windows 支撑 crate 和 AirSnip 签名链保留兼容版本；`serde_yaml` 已弃用但未替换。具体原因见下文。
- 仅纳入本任务依赖变更、必要适配和本报告；用户的 `docs/assets/nsh-ui-parity/_glass.png` 不修改、不提交。

## 查询方法与证据

本次于 **2026-11-28 11:10–11:19（UTC+8，含失败重试）**直接查询官方 registry：npm 取 `dist-tags.latest`（不取 beta/next），crates.io 取未 yanked 且语义版本主体无预发布标识的最高版本。`+spec-1.1.0` 是 build metadata，不能因其中的连字符误判为预发布。

- npm：`https://registry.npmjs.org/<包名>`；crates.io：`https://crates.io/api/v1/crates/<crate>`。
- 原始响应摘录在本机 `.git/dependency-update/finish-registry.json`（含 URL、查询时间、engines/peerDependencies）；补充关系证据在 `finish-*-dependencies.json` 等文件。两项 npm TLS EOF 已重试成功。它们是本机审计缓存，不是发布文件，也不随提交分发。
- 精确“前”版本来自 `git show 9a427da:<锁文件>`，不是把 manifest 中的范围误写成安装版本。“后”版本来自当前锁文件。
- 前任务验证日志位于 `.git/dependency-update/`；本次逐项读取了成功结尾、失败信息和产物，不能仅根据上一任务的口头摘要认定成功。关键文件摘要见报告末尾。

## 一、前端精确版本

下表“前/后”均为锁定版本；除 TypeScript 外，后版本与本次 npm `latest` 相同。`package.json` 同步抬高最低范围，而非仅更新锁文件。

| 包 | 前 | 后 | 实时 latest |
|---|---|---|---|
| @tauri-apps/api | 2.11.1 | 2.12.5 | 2.12.5 |
| @tauri-apps/plugin-opener | 2.5.4 | 2.7.3 | 2.7.3 |
| @tauri-apps/plugin-updater | 2.12.0 | 2.14.1 | 2.14.1 |
| dompurify | 3.4.17 | 3.5.0 | 3.5.0 |
| lucide-react | 1.23.0 | 1.82.0 | 1.82.0 |
| react / react-dom | 19.2.7 | 19.3.1 | 19.3.1 |
| @tauri-apps/cli | 2.11.4 | 2.12.6 | 2.12.6 |
| @types/react | 19.2.17 | 19.3.3 | 19.3.3 |
| @types/react-dom | 19.2.3 | 19.3.0 | 19.3.0 |
| @vitejs/plugin-react | 4.7.0 | 6.3.0 | 6.3.0 |
| eslint | 10.14.0 | 10.16.0 | 10.16.0 |
| eslint-plugin-react-hooks | 7.1.1 | 7.1.1 | 7.1.1 |
| typescript | 5.8.3 | **6.0.3** | **7.0.2** |
| typescript-eslint | 8.72.1 | 8.74.0 | 8.74.0 |
| vite | 7.3.7 | 8.4.0 | 8.4.0 |

**TypeScript 未到最新的真实原因**：曾尝试 7.0.2，`updated-check-initial.log` 在 ESLint 加载阶段明确报 `typescript-eslint does not support TS 7.0`。官方 npm 元数据中 typescript-eslint 8.74.0 的 TypeScript peer 范围是 `>=4.8.4 <6.1.0`。因此保留 `~6.0.3`，不是因为 7.0.2 仍是测试版。将来应单独验证官方推荐的 TS 6 API/TS 7 双轨方案或等待解析器支持，不为追版本绕过 lint。[TS 7 官方说明](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/#running-side-by-side-with-typescript-6.0)、[支持跟踪](https://github.com/typescript-eslint/typescript-eslint/issues/10940)。

## 二、Rust 精确版本

简称：T = `src-tauri`，N = `nsh`，H = `nsh/host`，A = `crates/airsnip`。此处列直接依赖的实际选中版本；同名 crate 在锁文件中可能另有传递版本，不能据此认定已消除所有旧版。

| 依赖 | 使用方与精确前→后 | 实时最新稳定 |
|---|---|---|
| tauri | T 2.11.5→2.12.7 | 2.12.7 |
| tauri-build | T 2.6.3→2.7.6 | 2.7.6 |
| tauri-plugin-opener | T 2.5.4→2.7.3 | 2.7.3 |
| tauri-plugin-single-instance | T 2.4.2→2.5.5 | 2.5.5 |
| tauri-plugin-updater | T 2.12.0→2.14.1 | 2.14.1 |
| arboard | T 3.6.1→3.7.0；N 3.7.0 不变 | 3.7.0 |
| base64 | T/N 0.22.1→0.23.1 | 0.23.1 |
| clipboard-win | T 5.4.1→5.4.3；N 5.4.3 不变 | 5.4.3 |
| flate2 | T 1.1.9→1.1.11；N 1.1.11 不变 | 1.1.11 |
| getrandom | T 0.3.4→0.4.3 | 0.4.3 |
| image | T/N 0.25.10 不变 | 0.25.10 |
| imap | T **3.0.0-alpha.15 不变** | **2.4.1** |
| imap-proto | T **0.16.7 不变** | **0.17.0** |
| keyring | T 4.2.0 不变 | 4.2.0 |
| mailparse | T 0.17.0→0.19.0 | 0.19.0 |
| native-tls | T 0.2.18 不变 | 0.2.18 |
| pollster | T/N 0.4.0→1.0.3 | 1.0.3 |
| reqwest | T 0.13.4→0.13.5；N 0.13.5 不变 | 0.13.5 |
| rusqlite | T/N 0.32.1→0.43.0 | 0.43.0 |
| sha2 | T/N 0.10.9→0.11.2；A **0.10.9 不变** | **0.11.2** |
| serde | T/N/A 1.0.229 不变 | 1.0.229 |
| serde_json | T 1.0.150→1.0.154；N/H/A 1.0.154 不变 | 1.0.154 |
| window-vibrancy | T 0.6.0→0.8.1 | 0.8.1 |
| windows | T 0.61.3→0.62.2；N/H/A 0.62.2 不变 | 0.62.2 |
| windows-future | T 0.2.1→0.3.2；A 0.3.2 不变 | **0.100.0** |
| windows-core | A 0.62.2 不变 | **0.100.0** |
| env_logger | N/H 0.11.12 不变 | 0.11.12 |
| log | N/H 0.4.35 不变 | 0.4.35 |
| rusty-leveldb | N 4.0.2 不变 | 4.0.2 |
| rustls | N 0.23.46 不变 | 0.23.46 |
| webpki-roots | N 1.0.12 不变 | 1.0.12 |
| semver | N 1.0.28 不变 | 1.0.28 |
| zip | N（及 H 传递）9.8.2→9.9.0 | 9.9.0 |
| tokio | N 1.54.1 不变 | 1.54.1 |
| nsh-base / nsh-core / nsh-platform-{linux,macos,windows} | 对应 N/H 声明均为 =0.7.2，不变 | 0.7.2 |
| serde_yaml | H **0.9.34+deprecated 不变** | **0.9.34+deprecated** |
| ed25519-dalek | A **2.2.0 不变** | **3.0.0** |
| rand_core（开发工具） | A **0.6.4 不变** | **0.10.1** |
| image-webp | A 0.2.4 不变 | 0.2.4 |
| jpeg-encoder | A 0.7.1 不变 | 0.7.1 |
| png | A 0.18.1 不变 | 0.18.1 |
| tiny-skia | A 0.12.0 不变 | 0.12.0 |
| toml | A 1.1.6+spec-1.1.0→1.2.3+spec-1.1.0 | 1.2.3+spec-1.1.0 |

### 未升级项的理由、代价与下一步（不是已完成的迁移）

1. **imap 仍为 alpha**：这违背“尽量稳定”的理想，但稳定版 2.4.1 比现用 3 alpha 更旧；不是简单升版本。`imap 3.0.0-alpha.15` 官方依赖要求 `imap-proto ^0.16.1`，本项目直接使用协议类型，单独升 0.17 会并存两套不兼容类型。此轮保留已有邮件行为；后续应独立评估退回稳定 API 或替换邮件客户端，覆盖登录、IDLE、附件与重连，不把降级包装为已验证升级。
2. **Windows 支撑 crate 必须成套**：registry 的 windows-core/windows-future 已到 0.100.0，但最新 `windows 0.62.2` 官方依赖仍是 `windows-core ^0.62.2` 和 `windows-future ^0.3.2`；future 0.100 又要求 core 0.100。COM/WinRT 类型身份不能跨这两套混用，故保持与 windows 0.62.2 匹配的版本，不用全局 override 强压。
3. **AirSnip 签名链**：ed25519-dalek 2.2.0 官方依赖 `sha2 ^0.10`、`rand_core ^0.6.4`；这解释了当前组合，但**不是证明它永远不能升级**。3.0.0 已稳定，此轮没有完成旧清单验签、新旧签名互验、密钥工具随机数 API 的专项兼容验证，因此保留 A 的这一组；T/N 已升级 sha2，锁文件保留 0.10 传递版本是有意的。必须在独立安全迁移中补齐再升级，不能在收尾时盲改更新信任链。
4. **serde_yaml**：最新版本本身就带 `+deprecated`（这是 build metadata，不是 prerelease），所以“已经最新”不等于“仍维护”。H 的 build.rs 使用它读取 NSH YAML；候选 [serde_yaml_ng](https://github.com/acatton/serde-yaml-ng) 需先用现有 YAML 全量对照测试/生成输出比较。本次未替换，也没有声称无维护风险。
5. 锁文件中的 base64 0.21/0.22、sha2 0.10、pollster 0.4、getrandom 0.2/0.3 等仍可被上游约束保留。四个独立 Cargo workspace 各维护锁文件；H 锁文件包含 N 和 A，不能只更新 T 的锁文件。其余所有传递依赖精确增删见本提交锁文件 diff，未将直接依赖表冒充全依赖表。

## 三、兼容影响与最小迁移核查

### 已做

- **Vite 7→8 / React 插件 4→6**：构建链切到 Rolldown/Oxc；插件 6 删除 Babel 选项并只支持 Vite 8+。本项目两份 Vite 配置均为 `react()`，没有 Babel 定制、Rollup 插件或手写 manualChunks，因此不引入不必要的迁移配置。生产构建、演示构建、浏览器回归日志均已核查。官方：[插件 6 迁移说明](https://github.com/vitejs/vite-plugin-react/releases/tag/plugin-react%406.0.0)、[Vite 8.4.0](https://github.com/vitejs/vite/releases/tag/v8.4.0)。
- **React / Lucide / DOMPurify**：使用新稳定版但未启用新 UI API、未同步重导出 AirSnip SVG。Lucide 新版本包含箭头图形调整，应手验视觉；现有截图图标失败早于本次更新，不能靠换新版依赖宣称修复。官方：[React 19.3](https://react.dev/blog/2026/09/09/react-19-3)、[Lucide 1.82.0](https://github.com/lucide-icons/lucide/releases/tag/1.82.0)、[DOMPurify](https://github.com/cure53/DOMPurify/releases)。
- **windows 0.62**：`message_window.rs`、`shell_hook.rs` 两处失败分支由 `Error::from_win32()` 迁移为 `Error::from_thread()`，仍读取调用线程错误，不改变窗口行为。[windows-result Error API](https://docs.rs/windows-result/0.4.1/windows_result/struct.Error.html)。
- **sha2 0.11**：NSH 下载摘要改为逐字节两位小写十六进制，保持 64 字符、保留前导零；新增 `abc` / `hello` 已知向量测试。算法和清单字段不变，不意味着新增验签。
- **NSH 0.7.2 测试适配**：`Modifiers` 构造添加 `..Default::default()`，补齐已存在的 `alt_graph` 字段；基线 NSH 测试日志本来就因缺字段编译失败。
- **SQLite / mailparse / base64 / pollster / vibrancy**：声明跨版本更新，当前调用点能够编译并通过现有测试；这不等于真实 Cindy DB、邮箱和 DWM 窗口体验全部人工验收。
- **AirSnip 声明**：`THIRD-PARTY.md` 与本机解析到的 81 个 registry package 逐项核对无遗漏；98→81 主要移除独立 AirSnip 已不再使用的 embed-resource/Windows target 等历史条目，不是声称依赖优化删除了 17 个运行期功能。更正旧文中 embed-resource 示例，未修改生成器。原 PowerShell 生成器两次失败（解析/编码问题），不能写成“生成脚本通过”。
- 应用标识、localStorage key、命令、窗口 label、更新端点、密钥及应用版本均未改变。

### CI 核查与缺口

- `.github/workflows/ci.yml` 固定 Node 26、pnpm 11、Rust 1.99.1；Rust 与 `rust-toolchain.toml` **一致**，本次无需改编译器。
- 当前机器 Node **24.15.0**、pnpm **10.33.0**、rustc/cargo **1.99.1**。npm engines 显示当前工具满足 Vite/插件要求；前任务 `pnpm install --frozen-lockfile` 成功。但本地 pnpm 10 的成功**不是**已运行 CI 的 pnpm 11 成功，未触发远程 CI。
- CI 已有 frozen install、check、build、浏览器回归、Tauri test 与 clippy；**没有** NSH/H/A 独立测试、host release、完整安装包或 cargo-deny gate。本次不借收尾扩展 CI 结构；建议后续把独立工作区作为矩阵加入（AirSnip 已知失败需明确处置，不能悄悄跳过）。
- 本地缓存存在旧 `.sig` / `latest.json`，时间早于本次新 MSI/NSIS。**只能认定安装包构建成功，不能认定可发布、签名匹配或更新清单可用。** 未运行 release 脚本，未同步仓库外桌面快捷方式，遵守仅在本仓库写入的授权边界。

## 四、实际验证记录

下列“既有”均实际读取本地日志；为避免无意义重编译，本次未重新做全部大规模构建。除专门说明外日志目录为 `.git/dependency-update/`。

| 项目 | 真实结果 | 证据文件 |
|---|---|---|
| pnpm frozen install（既有） | 锁文件无需解析，成功 | `final-install.log` |
| **pnpm check（本次重跑）** | 类型/回归类型/lint/行数通过，单测 **221/221** | `finish-check.log` |
| **pnpm build（本次重跑）** | 成功；JS **625.89 kB**，gzip **196.61 kB**；仍有 >500 kB 告警 | `finish-build.log` |
| 演示构建（既有） | 成功 | `updated-web-demo.log` |
| Tauri tests（既有） | **223 passed / 8 ignored** | `updated-tauri-test.log` |
| Tauri release / no-bundle（既有） | 成功，5m51s | `updated-tauri-build.log` |
| Tauri 完整 MSI + NSIS（既有） | 成功，MSI **10,534,912 B** / NSIS **7,706,843 B**；产物实际存在 | `updated-tauri-bundle.log` |
| Tauri clippy all-targets（既有） | 日志无 warning，成功结束 | `updated-clippy.log` |
| **NSH tests（本次重跑，locked/offline）** | **123 passed / 9 ignored**，包含最后新增 SHA-256 测试 | `finish-nsh-test.log` |
| NSH host tests（既有） | 编译成功，**0 tests**，不是“覆盖了 host 行为” | `updated-host-test.log` |
| NSH host release（既有） | 成功，11m38s，exe **43,759,104 B** 实际存在；**早于 update.rs 最后修改，非最终源码 release 再验** | `updated-host-release.log` |
| 浏览器回归（既有最终隔离运行） | **14/14 页**通过；动画页 **154.3s**，有临时 profile 清理 EPERM | `regression-isolated.log` |
| AirSnip tests（既有升级前/后） | 均为 **388 passed / 2 failed / 15 ignored**；同两项图标测试 | `baseline-airsnip.log` / `updated-airsnip-test.log` |
| AirSnip cargo deny（既有） | advisories / bans / licenses / sources 均 ok | `cargo-deny.log`（A 有 `deny.toml`） |
| Tauri 全图 cargo deny（既有） | advisories/bans/sources ok，**licenses FAILED**；日志明确无配置，默认未授权 MIT 等 | `tauri-deny.log`，不能借 A 成功宣称全项目通过 |
| pnpm audit（既有） | 缓存结果漏洞数均 0；不是本次新的实时安全审计 | `npm-audit.json` |
| AirSnip fmt（既有） | **未完成**：1.99.1 未安装 rustfmt，未为此写入仓库外工具链 | `airsnip-fmt.log` |
| git diff --check（本次） | 通过；有仓库换行策略提示，无空白错误 | 命令输出 |

AirSnip 两个失败分别为 `render::icon::tests::every_icon_parses`、`render::icon::tests::icon_weight_is_balanced`。这是可对照的基线失败，不是放宽断言后的成功。浏览器早先多次运行有动画页超时与 launcher 失败，最终隔离日志才全过；不能将其解释为 CI 一定稳定。`final-nsh-test.log` 只到编译中途，不能作成功证据，本次已补跑到结束。另核对时间：host release exe 为 10:20，`nsh/src/update.rs` 最后修改为 10:54（含新增测试）；没有该时刻的历史 diff 快照，不能断言 host release 覆盖最终全部源码。本次最终 NSH debug 测试已通过；按不重复大构建的约束未再跑 host release，这一缺口保留。

**未验证**：真实 QQ/微信/邮箱服务、系统凭据读写迁移、Cindy SQLite 实库、混合 DPI/多屏、折叠/展开/贴边/托盘人工体验、安装/卸载、新旧更新包与签名完整闭环、Linux/macOS、远程 CI。以上不应在发布说明中写成已完成。

## 五、推荐替换自维护实现（全部是建议，未落地）

| 现状与路径 | 推荐与官方资料 | 保留边界 / 验收条件 |
|---|---|---|
| `src-tauri/src/translation/mod.rs` 等自建普通全局热键消息循环 | 评估 [Tauri global-shortcut 插件](https://v2.tauri.app/plugin/global-shortcut/)（官方 plugins-workspace）接管注册/注销 | 双 Ctrl、低级钩子透传、多功能冲突策略不是等价替换；需启停/冲突/重绑回归，不一刀切删 Win32 层 |
| `nsh/src/update.rs` 自写下载、解压、cmd 替换，仅比较 SHA-256，signature 字段未参与验证 | 首先设计独立签名验证器；评估 NSH 官方 updater 能否覆盖便携包格式，或借鉴 [Tauri updater](https://v2.tauri.app/plugin/updater/) 的强制签名模式 | Tauri 插件不能直接塞进非 Tauri host；保持旧清单兼容、同卷 staging/回滚、摘要与签名绑定版本，验签后才安装。属于**发布前高优先级安全补强**，本次未宣称解决 |
| 前端多处 localStorage 状态与原生 JSON 偏好写盘 | 评估 [Tauri store 插件](https://v2.tauri.app/plugin/store/) 承载将来确有跨进程需要的设置 | 旧 key 与数据迁移必须读旧写新并可回退；当前纯前端状态继续 localStorage，不为“统一”引入 IPC 或数据库 |
| `nsh/host/build.rs` 依赖已弃用 serde_yaml | 对照测试后换维护中的 [serde_yaml_ng](https://github.com/acatton/serde-yaml-ng)，或将受控构建输入统一 JSON | 保留锚点/标签/数字解释等现有 YAML 语义，比较生成输出；不可简单改 crate 名就算完成 |

不建议再自写 HTML 消毒器、密码存储、图片编码、IMAP parser；已有 DOMPurify、keyring/Windows 凭据库、image/codec、imap-proto，应优先维护这些边界，而不是用“减依赖”替代安全能力。

## 六、新优化设计（均未实施）

1. **按窗口/功能拆包，不调大告警阈值掩盖问题**：当前单 JS 从基线 591.47 kB / gzip 190.41 kB 到 625.89 kB / 196.61 kB（构建器不同，不能全归因于 React）。先以主岛首次显示时间、settings/translation/launcher 首开耗时、包分析为基线，再把重型设置/邮件正文等按需 `lazy` 导入；窗口公共状态协议不变。Vite 8 应使用 [Rolldown codeSplitting](https://rolldown.rs/reference/OutputOptions.codeSplitting)，不要照抄旧 Rollup manualChunks。演示页需要同屏功能，保持独立预算。
2. **动画由测量驱动迁移**：[React 19.3 ViewTransition](https://react.dev/blog/2026/09/09/react-19-3) 可作为普通内容切换试点，不能直接替代带透明窗口、原生尺寸/贴边时序的小岛动画。先记录 rAF 长帧、窗口大小提交次数及 reduced-motion，再做 A/B；浏览器动画页曾超时，应先明确基准与计时稳定性。
3. **更新安全与内存预算**：NSH 当前 `.bytes()` 全量下载后才做长度复查，240 MiB 上限不保证读取阶段峰值。建议流式限额读取、增量 SHA-256、固定验证公钥、安装目录临时副本与失败回滚；拒绝超限/坏签名/路径穿越，网络与解压不阻塞 UI。参考 [reqwest blocking Response](https://docs.rs/reqwest/latest/reqwest/blocking/struct.Response.html)、[RustCrypto SHA-2](https://docs.rs/sha2/latest/sha2/)。不要把此设计说成这次的摘要格式兼容改动已实现。
4. **四工作区依赖健康看板**：在 CI 保存 direct/latest/locked 差异、编译器与 pnpm 版本、冻结安装结果；例外清单注明负责人/触发条件（TS parser 支持、Windows crate 同步、签名迁移完成），分别运行 A/N/H/T 测试与许可证策略。避免拿全图默认 deny 的误配置失败当真实许可证不兼容，也避免拿 A 子图成功代替全图合规。

## 七、证据摘要（便于本机追溯）

下列 SHA-256 由收尾时直接读取文件计算；日志为本地缓存，不在版本库中。成功日志并不替代上述缺口说明。

| 本机文件 | 字节数 | SHA-256 |
|---|---:|---|
| `.git/dependency-update/finish-registry.json` | 27,444 | `1ed56b62d242e2c2b750886ffa737d75cb50fe341345d2bf4adc4f3784a7d08f` |
| `.git/dependency-update/finish-check.log` | 17,861 | `67ef85c6c43c50354c4625f2359d5957fd5ebae8dbf1fb75a0b614de16f30f13` |
| `.git/dependency-update/finish-build.log` | 1,425 | `135fd9a6d572c89c0aa69b2e0d78a59853f2b1ee674a08fb315bad806618a4ce` |
| `.git/dependency-update/finish-nsh-test.log` | 11,381 | `166c710fc089ca639ee59956e0637e478f60c24dbc8462b39c5b5815c0fe14fb` |
| `.git/dependency-update/updated-tauri-test.log` | 20,930 | `0247d4e812b7ba5efb16a68288aa5a942cd6ca9a6abde6eba88bcbf75b08fe5b` |
| `.git/dependency-update/updated-tauri-build.log` | 10,039 | `442a4612e1626f853046c6dc5cc93b324d45a14fce8e8574d5092acd20ea46dc` |
| `.git/dependency-update/updated-tauri-bundle.log` | 3,142 | `485a9c7c188ce78172f5a5f040889de7d1bfd19b698fd82b24a881d55f2f5e8b` |
| `.git/dependency-update/updated-clippy.log` | 7,167 | `fa13e7232b26c819968958b5db715394050f8ab172b49b574b07d2814ff1d0b6` |
| `.git/dependency-update/updated-host-test.log` | 639 | `e56ccc67adf8d0313c476e6624aa3cefeda51cf390c918e08e55a39efee9cd76` |
| `.git/dependency-update/updated-host-release.log` | 14,155 | `efb7076cb4427fefce3a619a1ee82c7ea0c300f95ad2769e04a4eeb92ea7fd11` |
| `.git/dependency-update/regression-isolated.log` | 1,127 | `7be9160ff0547b984c32fb3a6304a4a741e4cc9d44c9df1451ba8885f32d52a0` |
| `.git/dependency-update/baseline-airsnip.log` | 29,072 | `ea9694f52b4fea8809e4816aae0c3de047f04b2a345fdcfee57b45dd91cf445a` |
| `.git/dependency-update/updated-airsnip-test.log` | 29,947 | `7344ec5862f94b8c58aeb2c04d59b8a99e7f4326a18bc97b12bf3970a565f2c3` |
| `.git/dependency-update/cargo-deny.log` | 48 | `f1a0fca39d4280363937aabd77783990ea6480bd9ca257816de3b68fc8efa845` |
| `.git/dependency-update/tauri-deny.log` | 2,054,362 | `fc779517a362a4eccb0b15e5c9ea90dfa720d8d96ccb09a92c593a50b9155b48` |
| `src-tauri/target/release/bundle/msi/fly-island_3.6.0_x64_en-US.msi` | 10,534,912 | `24a2e01f9e666c0432ef969110dee1f6a5346440b7a7fe889bb6355116865d71` |
| `src-tauri/target/release/bundle/nsis/fly-island_3.6.0_x64-setup.exe` | 7,706,843 | `40c191ca6fcfbdda415050529124bc2b46af79cd01b954c1608869a9d95fa4f0` |
| `nsh/host/target/release/focusd-island-host.exe` | 43,759,104 | `56f041306659983f7d277f79baba98f936d45563e970f04cdb141736375b0f1d` |
