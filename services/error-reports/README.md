# 灵动岛错误报告接收端

宿主把启动阶段、窗口初始化错误和 Rust panic 写入 `%LOCALAPPDATA%\灵动岛\diagnostics\host.log`。已有的 Windows 崩溃转储仍由 Windows 保存。

启用自动提交后，应用只将版本号、出错阶段和错误码写入待发送队列，下次启动补交。提交成功后移除对应摘要。原始错误消息、诊断日志和转储文件留在本机。

## 部署

1. 使用已登录目标 Cloudflare 账号的 Wrangler，在此目录运行 `wrangler secret put GITHUB_ISSUES_TOKEN`。凭据只授予 `Happier-X/fly-island` 的 Issue 写权限。
2. 运行 `wrangler deploy`。客户端默认使用 `https://fly-island-reports.370125.xyz/report`。部署到其他站点时，可用构建环境变量 `FOCUSD_DIAGNOSTICS_URL` 指定 HTTPS 接收地址。
3. 编译后的应用会在「设置 → 常规」显示自动提交开关。默认关闭。开启后，报告会公开出现在源码仓库的 Issues，同一版本、阶段和错误码合并为一条。客户端用户无需 GitHub 账号。

未配置上传地址时，应用仍会写本地日志。
