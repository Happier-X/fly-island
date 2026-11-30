<div align="center">
  <img src="src-tauri/icons/mark.svg" alt="Fly Island logo" width="96" height="96">

  <h1>Fly Island</h1>

  <p><a href="README.en.md">English</a> · 中文</p>

  <p>一款 Windows 桌面效率工具，在屏幕顶部集中管理剪贴板、文件中转、音乐、外设电量、快捷翻译和消息提醒。</p>

  <p>
    <a href="https://island.flyliu.org/">在线预览</a>
    ·
    <a href="https://github.com/Happier-X/fly-island/releases/latest">下载 Release</a>
    ·
    <a href="https://github.com/Happier-X/fly-island/issues">反馈 Issue</a>
    ·
    <a href="#用户交流群">用户交流群</a>
  </p>

  <p>
    <img alt="Version" src="https://img.shields.io/github/v/release/Happier-X/fly-island?label=version">
    <img alt="Platform" src="https://img.shields.io/badge/platform-Windows-0078D4">
    <img alt="NSH" src="https://img.shields.io/badge/NSH-0.7.2-4B8BBE">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2021-DEA584">
  </p>
</div>

> 本仓库是 [flyl1u/fly-island](https://github.com/flyl1u/fly-island) 的 GPL-3.0 分支，在 v3.0.3 的基础上内置了 [AirSnip（轻截）](https://github.com/bd-dxg/airsnip) 的截图能力：框选标注、长截图、OCR、贴图，全部在设置页里配置。

## 这是什么

一款 Windows 优先的灵动岛。集成微信、QQ、邮箱通知，剪贴板历史、文件中转、快捷翻译、外设电量、媒体控制等功能

fly-island 以轻量、无边框、始终置顶的悬浮岛形式运行，它会在需要时展开，用完后回到紧凑状态，减少为了获取一条信息而切换窗口的次数。

## 为什么做它

日常工作或学习过程中，我经常需要在某软件写下 Todo List，为了隔绝噪音，我会打开音乐软件并把音量调到合适的临界点，工作和学习又经常需要借助翻译网站，同时还会反复复制和粘贴代码，与此同时难以避免的是接收不同群聊、好友发送的消息

在这些界面之间来回切换，不仅会降低效率，也容易让人分心，因此我开始思考：能不能把这些高频功能集成到一个足够轻量的地方？

我想到了iPhone的灵动岛，它把消息通知、计时器、媒体控制等信息集中到一个小岛上，缩短了我们获取信息的路程。于是，fly-island 诞生了

## 功能

fly-island 想解决的核心问题，是工作和学习过程中频繁的窗口切换。

fly-island 把分散在不同窗口中的高频操作放到一个可折叠、可展开的悬浮岛里：

- **图文剪贴板历史**：记录复制过的文本和图片，搜索内容，一键复制回剪贴板。历史数量、图片记录和全局唤出快捷键均可设置。
- **文件中转**：把文件拖进岛里暂存，双击打开；保留绝对路径引用，不复制文件本体，置顶项排在前面。
- **QQ、微信与 QQ 邮箱**：在同一行品牌导航中切换 QQ、微信和邮箱，工具按钮共用顶部一行；QQ 通知和邮箱各保留最近 20 项，邮件支持在岛内打开正文并返回列表。
- **快捷翻译**：用全局快捷键打开独立翻译窗口，自动判断中英方向或手动指定；可从剪贴板填入原文并复制译文。
- **AI 事件提示**：Codex 或 Claude Code 开始、完成、需要关注时，收起的岛上冒出提示，不占用展开页。
- **外设电量**：读取蓝牙、HID 和罗技接收器上报的电量，不读取笔记本自身电池。
- **音乐与系统音频**：通过 Windows 媒体会话切换上一首、播放/暂停和下一首，并用动态波形显示音频活动；支持歌词来源设置。
- **设置窗口**：常规、外观、音乐、翻译、剪贴板、截图、启动器、消息、通知、关于十个分类；开机自启、快捷键、目录都在这里配置。

剪贴板、文件中转和应用设置保存在本机。微信提醒只表示微信请求了任务栏关注，不读取聊天正文、发送人或准确未读数。QQ 通知只保留在本次运行的内存中；QQ 邮箱后台仅同步邮件头，正文按需读取且只保留在内存，不下载附件、不加载远程图片，也不会改变邮件已读状态。

## 使用说明

展开岛屿即可在剪贴板、文件中转、翻译、音乐、电量和消息之间切换，页头圆点是切页器；设置按钮打开独立设置窗口。

### 功能设置

- **QQ 和微信提醒**：首次默认开启。QQ 需要 Windows 通知访问权限，且 QQ 已登录并启用系统通知；微信需要电脑版保持登录并发出任务栏提醒。两个来源可分别在「设置 → 通知」或消息页面关闭。参见 [QQ 通知说明](docs/qq-notification-compatibility.md)和[微信提醒说明](docs/wechat-reminder-compatibility.md)。

- **QQ 邮箱**：在邮箱设置中开启 IMAP 并生成授权码，然后在消息页面填写 `@qq.com` 地址和授权码（不是 QQ 登录密码）。凭据保存在 Windows 凭据管理器。支持手动刷新、暂停接收和断开连接；首次同步不提醒历史邮件。详见 [QQ 邮箱接入说明](docs/mail.md)。

- **快捷翻译**：默认按 `Alt+C` 打开翻译窗口。首次使用时配置 DeepSeek API 密钥，密钥保存在 Windows 凭据管理器。提交翻译时，原文会发送到 DeepSeek API；可选择自动识别、中译英或英译中。按 `Tab` 可填入最新剪贴板文本。

- **Cindy 通知**：Cindy 做完任务、停下来等你回答、跑完定时或后台任务、或者出错时，收起的岛上出现数字角标，点一下就把 [Cindy](https://cindy.app/) 的窗口拿到前面。只读 Cindy 自己的本地数据库，不装钩子、不改 Cindy 的任何设置。详见 [Cindy 通知说明](docs/cindy-notifications.md)。

- **剪贴板历史**：可在设置中关闭记录、调整图片捕获和历史数量，并录制唤出快捷键。历史记录保存在本机应用数据目录。

### 技术栈

- NSH 0.7.2：Windows 桌面外壳、布局与渲染（纯 Rust，无 Web 前端、无 JS 运行时）
- Rust：窗口、托盘、快捷键、剪贴板、媒体和文件等桌面能力
- `nsh/host`：自有 Win32 消息循环的宿主，负责 DPI、拖放、贴边与截图联动

## 用户交流群

欢迎加入 **fly-island 用户交流群**，交流使用体验、反馈问题和分享建议。使用微信扫描下方二维码即可入群。

<p align="center">
  <img src="docs/assets/wechat-community.jpg" alt="fly-island 微信用户交流群二维码" width="360">
</p>

二维码有有效期，当前图片标注为 **11 月 18 日前有效**；若已失效，可通过 [Issue](https://github.com/Happier-X/fly-island/issues) 反馈以便更新。

## 开发与构建

### 从源码构建

需要 Windows 10/11、Rust（固定工具链）、x64 MSVC target、Visual Studio C++ Build Tools，以及 NSH CLI 0.7.2。

```powershell
git clone https://github.com/Happier-X/fly-island.git
cd fly-island
nsh run nsh
```

运行测试与检查：

```powershell
cargo test -p nsh
cargo clippy -p nsh -p focusd-island-host
```

### 构建 Release

```powershell
pwsh -NoProfile -File nsh/scripts/package.ps1
```

产物在 `nsh/.package/dist-<版本号>/`：便携 zip、Inno Setup 安装器、`SHA256SUMS.txt`。发布程序的完整入口是 `nsh/host/src/main.rs` 编出的 `focusd-island-host.exe`，不要用 `nsh package` 的默认 runner。

也可以直接从 [GitHub Releases](https://github.com/Happier-X/fly-island/releases/latest) 下载 Windows x64 安装包。

打包、签名与更新清单（Tauri 3.6.x 的 `latest.json` 桥接包、NSH 的 `nsh-update.json`）见 [docs/architecture/nsh-release.md](docs/architecture/nsh-release.md)。

## 贡献致谢

感谢 [@TixXin](https://github.com/TixXin) 在 [PR #36](https://github.com/flyl1u/fly-island/pull/36) 中提出的模块化架构方案与实现。本地重构在当前主线上适配并复用了其中部分代码，来源与验证记录见[改造说明](docs/architecture/refactor-plan.md)。

## 开源协议

本项目采用 [GPL-3.0-only 协议](LICENSE)。v3.0.3 及更早版本为 MIT，原声明保留在 [NOTICE](NOTICE)。

截图功能来自 [AirSnip（轻截）](https://github.com/bd-dxg/airsnip)，源码在 `crates/airsnip/`，同样以 GPL-3.0-only 发布。第三方依赖和内置资源仍遵循各自的许可证。内置字体的许可信息见[字体说明](src/assets/fonts/README.md)。

## Star History

<a href="https://www.star-history.com/?repos=Happier-X%2Ffly-island&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=light&legend=top-left" />
    <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=light&legend=top-left" />
  </picture>
</a>
