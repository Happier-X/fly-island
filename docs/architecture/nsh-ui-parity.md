# 岛屿 UI parity：把 NSH 外壳做成 Tauri 的样子

NSH 版的岛屿此前是自己一套配色和排版（深灰胶囊 + 文字按钮），和 Tauri 版（`src/windows/island/`）不是同一套视觉。本文记录把 NSH 外壳逐屏向 Tauri 对齐的方案、token 来源和进度。

范围只限外观：窗口尺寸与定位、命中测试与穿透、贴边收起、截图自排除、混合 DPI 与 HDR 的行为都不动。

## 视觉语言从哪来

Tauri 版的样式分散在 `src/styles/tokens.css` 与各组件的 `*.css` 里。NSH 侧把这些值收进 `nsh/src/ui/`：

| 模块 | 内容 |
|---|---|
| `nsh/src/ui/theme.rs` | 几何、颜色、字号、阴影与材质，一项一个常量，注释写明它在 Tauri 里对应哪条规则 |
| `nsh/src/ui/icons.rs` | lucide 图标（与 Tauri 用同一套字形），由 `nsh/scripts/gen-icons.mjs` 从 `lucide-react` 生成，不要手改 |
| `nsh/src/ui/widgets.rs` | 复用的零件：圆形图标按钮、页点、发丝线、进度环、计数徽章、空态文案 |

新写界面用这些名字，不要再写字面量。`palette()` 仍保留给各功能页过渡期使用，但它的取值已经改成 Tauri 的色值，所以旧页面也会自动贴近。

## token 对照

| NSH (`theme::`) | 值 | Tauri 来源 |
|---|---|---|
| `FONT_UI` | Segoe UI Variable Text 栈 | `--font-ui`，`tokens.css` |
| `TEXT_1/2/3/PLACEHOLDER` | `rgba(248,246,240,.96/.68/.54/.42)` | `--text-1` … `--text-placeholder` |
| `ISLAND_BG` | `#000` | `islandBackgroundColor` 默认值，`settingsDefaults.ts` |
| `ISLAND_BG_FALLBACK` | `#2F2F37` | `IslandApp` 舞台兜底色 |
| `COLLAPSED_TOP/BOTTOM` | 白 6% → 黑 22% | `.island__collapsed` 的上下渐变 |
| `CARD_TOP` | 白 4% 渐隐 | 展开卡片顶部的柔光 |
| `RIM` | 白 8% | `--island-rim` |
| `ACCENT` / `SKY` / `SUCCESS` / `DANGER` / `WARNING` | `#74d6ff` / `#a8d8ea` / `#2f8c61` / `#c75065` / `#ffd166` | `--color-accent` 等 |
| `AGENT_IDLE` / `PULSE` / `PULSE_GLOW` | `#35e985` / `#3ae489` / 72% | `--color-agent-idle`，`pulseColor` |
| `DOT_TODO/MUSIC/CLIPBOARD/SHELF/TRANSLATION/BATTERY` | 蓝 / 紫 / 粉 / 灰 / 橙 / 绿 | 页点颜色，`IslandHeader.css` |
| `WHITE_A04…A18` | 白 4%–18% | `--color-white-aNN` |
| `COLLAPSED_HEIGHT` / `COLLAPSED_RADIUS` | 38 / 19 | `.island--collapsed` |
| `EXPANDED_RADIUS` / `PANEL_RADIUS` / `CARD_RADIUS` | 30 / 10 / 8 | `--island-shape-radius` 及其派生 |
| `HEADER_HEIGHT` / `ICON_BUTTON` | 34 / 34 | `.island__header`、`.icon-button` |
| `DOT_WIDTH` / `DOT_CAPSULE_*` | 24 / 18×12 | `.dot-button` 与 `::before` |
| `ISLAND_PADDING_X` / `COLLAPSED_PADDING_X` / `ISLAND_GAP` / `PANEL_PADDING` | 20 / 18 / 14 / 16 | 舞台与面板内边距 |
| `BRAND_SIZE` / `SUMMARY_SIZE` / `BODY_SIZE` / `LABEL_SIZE` / `HINT_SIZE` | 15 / 13 / 13 / 12 / 11 | 与 Tauri 的字号一致 |
| `card_shadow()` | `0 18px 46px rgba(0,0,0,.24)` | 展开卡片的投影（默认玻璃强度） |
| `collapsed_shadow(focused)` | `0 5px 16px rgba(0,0,0,.12)` + 内嵌高光 | `.island--collapsed` 的投影与内描边 |
| `soft_glow()` / `dot_glow()` | 2D 光晕 | 页点与状态点的 `box-shadow` |

## 逐屏进度

| # | 屏幕 | Tauri 参考 | NSH 落点 | 状态 |
|---|---|---|---|---|
| 1 | 收起胶囊 | `IslandCollapsedBar.tsx/.css` | `lib.rs::collapsed_island` | 外壳完成：38px 圆角胶囊、渐变、内嵌高光、9px 状态点带光晕、13px 摘要、计数、chevron 全部在位，右内边距 18（实测 18.0，两档 DPI 都成立） |
| 2 | 展开外壳 | `IslandShell.css`、`IslandPages.tsx` | `lib.rs::expanded_island` | 外壳完成：30px 圆角卡片、顶部柔光、投影、14px 分区间距，页面区固定高度 + 单一页 panel（见「分页外壳」） |
| 3 | 页头（标题 / 页点 / 工具按钮） | `IslandHeader.tsx/.css` | `lib.rs::expanded_header` | 完成：单行 `relative` 行，标题与页点从左侧流式排布，工具按钮组 `absolute().left(462)` + `justify_end()` 右对齐，右内边距实测 20.0（两档 DPI） |
| 4 | 剪贴板列表 | `ClipboardHistoryItemRow`、`ClipboardFilters`、`ClipboardHistoryPanel.css` | `lib.rs::search_and_list` / `history_row` | 视觉对齐完成（见下方逐项表）；四项功能不做 |
| 5 | 设置页 | `src/windows/settings/*` | `lib.rs::settings_content` / `settings_sidebar` | 骨架与分区完成（见下方逐项表）；控件级细节第二批 |
| 6 | 消息（QQ / 微信 / 邮件） | `IslandMessages*`、`QQNotifications.css` | `qq_ui.rs::panel`、`lib.rs::messages_page` | 视觉对齐完成（见下方逐项表）；邮件阅读整页未移植 |
| 7 | 电量 | `PeripheralBatteryPanel.css` | `lib.rs::battery_panel` | 视觉对齐完成（见下方逐项表） |
| 8 | 媒体 | `MusicPlayerPanel.css` | `lib.rs::music_page` | 视觉对齐完成（见下方逐项表）；对照表未移植 |
| 9 | 歌词 | `LyricsView.css`、`CollapsedLyric.css` | `lyrics_ui.rs` | 视觉对齐完成（见下方逐项表）；当前行入场动画已做，上下遮罩未做 |
| 10 | 翻译 | `src/features/translation/TranslationPanel.css` | `translation_ui.rs` | 视觉对齐完成（见下方逐项表） |
| 11 | 快捷启动 | `LauncherView.css` | `launcher_ui.rs` | 视觉对齐完成（见下方逐项表） |
| 12 | 文件暂存 | `IslandShelf*` | `file_shelf_ui.rs` | 视觉对齐完成（见下方逐项表）；多选条、固定徽标、动量动画未做 |
| 13 | 截图工具 | `ScreenshotSettingsSection.css`、`KeyRecordButton.css` | `screenshot_ui.rs` / `screenshot_advanced_ui.rs` | 视觉对齐完成（见下方逐项表） |
| 14 | 更新提示 | `UpdatePanel.css` | `update_ui.rs` / `lib.rs::update_settings` | 视觉对齐完成（见下方逐项表）；进度条未做 |

### 剪贴板页逐项核对（2026-11-30）

参考 `ClipboardFilters.css`、`ClipboardHistoryItemRow.css`、`ClipboardHistoryPanel.css`。截图：`round3/clipboard-125.png`、`round3/clipboard-150.png`。

| 项 | Tauri | NSH 现状 | 结论 |
|---|---|---|---|
| 页内边距 | `.clipboard-panel` `padding: 16px 0 18px` | `pt(PANEL_PADDING=16)` / `pb(18)` | 已对齐 |
| 页内间距 | `grid` `gap: var(--space-lg)` = 10 | `gap(SPACE_LG=10)` | 已对齐 |
| 搜索框尺寸 | `min-height: 32`，`padding: 0 9px` | `h(32)`，`px(9)` | 已对齐 |
| 搜索框底色/圆角 | `--color-white-a06`，`--corner-sm` = 6 | `WHITE_A06`，`CORNER_SM=6` | 本轮修正（原用 8px `CARD_RADIUS`） |
| 搜索框边框 | `1px solid transparent`，聚焦时 `--color-focus-ring-soft` | 同：透明 1px + `focus_within` 换 `FOCUS_RING_SOFT` | 本轮补齐（原来没有边框，聚焦无反馈） |
| 搜索图标 | 列宽 18px，图标 `15 / stroke 2.2` | 18px 列内 15px 图标 | 本轮修正（原 14px 无列宽） |
| 清空按钮 | `24×24`，图标 14 `stroke 2.4` | `24×24`，图标 14 | 已对齐 |
| 输入文字 | 13px / 600，placeholder `--text-placeholder` | `BODY_SIZE=13` / `SEMIBOLD` / `TEXT_PLACEHOLDER` | 本轮补字重 |
| 行高 | `height: 44` | `h(44)` | 已对齐 |
| 行内边距 | `padding: 6px 8px` | `px(SPACE_MD=8)`，垂直由 44 高 + 居中决定 | 已对齐（等效） |
| 行分隔 | `border-bottom: 1px --color-white-a08` | `border_b(1)` + `WHITE_A08` | 已对齐 |
| 行间距 | `.clipboard-list` `gap: var(--space-sm)` = 6 | `gap(SPACE_SM=6)` | 本轮补齐（原来首尾相接） |
| 行悬停 | `background: --color-white-a04`，`150ms ease` | `hover` → `WHITE_A04`，`150ms` | 已对齐 |
| 缩略图 | `30×30`，`--corner-xs` = 4，底 `white-a04` | `30×30`，`CORNER_XS=4`，`WHITE_A04` | 本轮修正圆角（原 6px） |
| 文本图标 | `30×30` 居中，14px `--text-2` | 同 | 已对齐 |
| 预览文案 | 13px / 500 / 行高 1.32 / 单行裁切 | 13px / `MEDIUM` / `truncate()` | 已对齐（行高按 44px 行内居中，视觉等效） |
| 操作按钮 | `26×26`、pill、`--text-3`；悬停白字 + `white-a16` | 同；静止态 `opacity 0`、`group_hover` 显示 | 已对齐 |
| 列表滚动条 | `width: 7px`、track 透明、thumb `rgba(248,246,240,.28)`、pill 圆角 | 由 `ui/scrollbar.rs` 的全局面板主题给出同值 | 本轮修正（见「滚动条」） |
| 空态 | `.clipboard-empty` 118 高居中、13px / 600 / `--text-3` | `clipboard_empty()`：118 高、13 / `SEMIBOLD` / `muted` | 本轮修正（原 12px、`py(36)`、`faint`） |
| 无结果态 | 与空态同壳，文案不同 | 同壳 | 已对齐 |
| 全部/收藏筛选 | `.clipboard-segments` 两段 + 2px 下划线 | 无 | **未做**：功能在本轮禁区（不做筛选） |
| 面板头（条数 / 收藏数 / 快捷键 / 清空） | `ClipboardPanelHeader` | 无 | **未做**：同上 |
| 笔记、删除、复制回钩 | 行内编辑 + 二次确认 + 760ms 动效 | 无 | **未做**：四项功能不做 |
| 聚焦描边 | `outline: 2px --color-focus-ring` 于各行内控件 | 无（键盘导航未做） | **未对齐**：键盘焦点环随键盘导航一起排期 |

### 文件暂存页逐项核对（2026-12-01）

参考 `FileShelfPanel.css`、`FileShelfItem.css`、`FileShelfBar.css`、`FileShelfPanel.tsx`。截图：`round3/shelf-125.png`、`round3/shelf-150.png`（8 个文件 = 行布局）、`round3/shelf-tiles-125.png`（3 个文件 = 磁贴布局）。两次截图都用临时数据喂入 `%APPDATA%\com.focusd.island.nshile-shelf.json`，截完已还原为空表。

| 项 | Tauri | NSH 现状 | 结论 |
|---|---|---|---|
| 面板内边距 | `.shelf-panel` `padding: 12px 12px 10px` | `p(12)` / `pb(10)` | 已对齐 |
| 面板间距 | `gap: var(--space-md)` = 12 | `gap(SPACE_MD)` | 已对齐 |
| 面板底/描边 | `linear-gradient(145deg, white-a09, rgba(255,255,255,.018))` 叠 `rgba(20,20,25,.88)`，`inset 0 0 0 1px white-a09` | `SHELF_BG = rgba(20,20,25,224)` + 1px `WHITE_A09` 描边 | 已对齐（渐变层省略，见差异 1） |
| 圆角 | `var(--island-panel-radius, 10px)` | `PANEL_RADIUS = 10` | 已对齐 |
| 布局切换 | `getShelfLayout`：`≤4` 磁贴，`>4` 行 | 同判断（`items.len() <= 4`） | 已对齐 |
| 磁贴网格 | `repeat(4, minmax(0,1fr))`，`gap: --space-xs` = 4 | `.grid().grid_template_columns("repeat(4, minmax(0,1fr))")` + `gap_x(4)`，卡片 `w_full().min_w(0)` 只定高 | 已对齐（不再写死 145） |
| 磁贴内部 | `grid-template-rows: 48px auto`、`gap: 10`、`padding: 16px 10px 0` | 48px 图 + 名称 + 尺寸，`gap(10)`、`pt(16)`、`px(10)` | 已对齐 |
| 磁贴名称 | 12px / 600 / 行高 16 / 居中 / 扩展名 `--text-2` | `name_line()`：主干 12px `SEMIBOLD` `TEXT_1` 可省略，扩展名常显 `TEXT_2` | 已对齐 |
| 磁贴尺寸行 | 11px / 行高 14 / `--text-3` / 等宽数字 | 11px / `TEXT_3` | 已对齐（等宽数字未设） |
| 行布局 | `repeat(2, minmax(0,1fr))`，`grid-auto-rows: 44px`，`gap: 6px 4px` | `grid_template_columns("repeat(2, minmax(0,1fr))")` + `gap_x(4)`/`gap_y(6)`，行高 44 | 已对齐（不再写死 295） |
| 行内部 | `grid-template-columns: 28px 1fr`、`gap: 10`、`padding: 0 10px 0 8px` | 28px 图 + 文本列，`gap(10)`、`pl(8)`、`pr(10)` | 已对齐 |
| 行名称 / 尺寸 | 12.5px / 600，下方 11px `--text-3` | 12.5px / `SEMIBOLD`，11px `TEXT_3` | 已对齐 |
| 图片块 | 磁贴 48 / 行 28；`--corner-md` 8（行用 `--corner-sm` 6）；无图时 `white-a06` 底 + 类型色 | 同尺寸、同圆角、`WHITE_A06` 底；无 Explorer 图标时按扩展名上类型色（`FILE_*`） | 已对齐 |
| 悬停 / 选中 | 悬停 `white-a06`、选中 `white-a10`、140ms | 同，`transition().duration(140)` | 已对齐 |
| 磁贴空位 | `.shelf-slot` 118 高、`gap: --space-sm`、11px / 600、`rgba(248,246,240,.3)`、`items < 4 && !query` 才出现 | `slot()` 同尺寸同字重同 alpha，条件同为 `< 4 && !query` | 已对齐 |
| 底栏 | 28px、`gap: --space-md`、11px 提示 + 搜索 + 清空 | `bar()` 28px、`gap(SPACE_MD)`、11px 计数 + 加号 + 清空 | 已对齐 |
| 搜索框 | 168×28、`grid-template-columns: 14px 1fr auto`、`padding: 0 6px 0 10px`、`white-a04` 底、1px `white-a08` 边、`--corner-md`、聚焦边 `rgba(248,246,240,.28)`、输入 12px | 同尺寸/底色/边框/圆角，`focus_within` 换 0.28 白边，12px 输入 | 已对齐 |
| 搜索出现条件 | `layout === "rows" || query !== ""` | `items > 4 || !query.is_empty()` | 本轮修正（原来只在 >4 时出现） |
| 清空 | `.shelf-clear-button` 28×28，二次确认变 `--color-danger` 底 | 28 高、两段式（再点一次才清），确认态用 `WARNING_SOFT` 文字 | 已对齐（确认态用文字色而非红底，见差异 4） |
| 空态 | `.shelf-empty`：三张错开 ±16° 的文件卡 + 13px / 600 标题 + 11.5px 说明 | 同：88×56 画布、三张 32×40 卡 ±π/8、标题 13/`SEMIBOLD`、说明 11.5 | 已对齐（拖放时标题换成「松开以加入」） |
| 无结果态 | `.shelf-panel__no-match` 居中 12px `--text-3` | 同 | 已对齐 |
| 错误行 | `.shelf-panel__error` 12px `#ffc7a1` + 重试 | 12px `WARNING_SOFT` + 重试按钮 | 已对齐 |
| 列表面板滚动条 | `scrollbar-width: thin`、thumb `rgba(248,246,240,.24)`、7px | 全局主题（7px、pill、28% 白） | 已对齐（Tauri 这里是 24%，与剪贴板的 28% 差 1 个色阶；全局统一取 28%） |
| 悬停抬起 | 悬停时图片 `translate 0 -2px` + 投影（行 `-1px`） | 卡片 `.group()` + 图片 `group_hover(translate_y(-2/-1))` + `transition_transform` 160ms | 已对齐（投影本身为固定层，不再随悬停加深） |
| 固定徽标 | 图片右下 15×15 白圆 + 深色描边（行 13×13） | 无 | **未做**：置顶只在操作行用 ★ 表示 |
| 缺失 / 不可达 | 图片 `opacity .5 + grayscale`，名称删除线，`--text-3` | 图片 `.opacity(.5).grayscale(1.0)`、名称 `line_through()` + `TEXT_3`，尺寸行 `WARNING_SOFT` | 已对齐 |
| 进场 / 离场动画 | `shelf-item-arrive` 520ms、`leave` 180ms | 进场 `ui::motion::enter`（520ms、上移 6px、按序号 30ms 错开）；离场未接 | 进场已对齐；离场见「动效」节的机制说明 |
| 操作按钮 | 磁贴 22×22 居中排在尺寸行位置（悬停替换），行 26×26 靠右；五个图标；删除悬停变红 | 磁贴与行都有 22×22 操作行（磁贴叠在尺寸行位置，悬停替换）；图标 `PIN / EXTERNAL_LINK / FOLDER_OPEN / COPY / X`，置顶时 `PIN` 用 `ACCENT`，删除悬停转 `DANGER_TEXT` | 已对齐 |
| 多选条 | `.shelf-selection-bar` 28 高、`white-a08` 底 | 无（多选状态存在但无条） | **未做**：属于新增界面而非样式对齐，单独一轮做 |
| 拖放高亮 | 面板描边变 `rgba(248,246,240,.5)` + 36px 内发光，列表/底栏降到 12% | 描边同色，列表 `opacity 12%`（`transition_opacity` 140ms） | 已对齐（内发光用 `soft_glow` 之外未加，见差异） |
| 拖出文件 | 原生拖拽放行 | `start_drag` + `request_file_drag` | 已对齐 |

差异说明：

1. **渐变层省略**：样式 API 没有线性渐变，用 `rgba(20,20,25,.88)` 单层压住面板；在深色底上两档 DPI 实测看不出差别。
2. **网格宽度的返工**：先前判定「多列 `1fr` 不可用」是错的——`grid_template_columns` 接受完整模板串，`repeat(n, minmax(0, 1fr))` 直接生效，145 / 295 的写死宽度已删除。
3. **内发光**：Tauri 的 36px `inset` 光晕在多个并发阴影层里会和现有面板投影叠加，本轮只保留描边变色与列表降透明度，观感上足够；`BoxShadow{inset:true}` 本身是支持的，需要时可以补。
4. **清空确认态**：Tauri 变红底白字，NSH 用 `WARNING_SOFT` 文字提示，避免为一次二次确认再引入一个 danger 底色 token。

### 滚动条（2026-12-01）

**之前写成「nsh-core 不给 `scroll()` 定制滚动条」是错的**，错法和上一次「没有滚动容器」一样：只查了 `element/style.rs`。能力在 `ops.rs` 和 `nsh-base`：

- `nsh_core::ScrollbarSetting`：`Shown / Hidden / Themed(json) / ThemeValue(theme)`。
- `nsh_base::scrollbar::ScrollbarTheme`：`mode`（`Scrolling / Hover / Always`）、`motion`（`idle / enter / exit / entrance`）、`min_thumb_length`、`vertical` / `horizontal`。
- `ScrollbarLook`：`class` / `style` / `thumb_class` / `thumb_style` / `accessibility_label`，轨道和滑块的圆角、颜色、宽度、渐变都能写，Tailwind 的任意值（`w-[7px]`、`bg-[rgba(...)]`）会被解析。
- 全局 `nsh_base::set_scrollbar_theme(Some(theme))`，单视图 `scroll().scrollbar(theme)`（本项目现在用全局）。

Tauri 的规则（`ClipboardHistoryPanel.css`）：`width: 7px`、track 透明、thumb `rgba(248, 246, 240, 0.28)`、`border-radius: var(--radius-pill)`，列表再加 `padding-right: 4px`。NSH 的落在 `nsh/src/ui/scrollbar.rs`：

| 项 | Tauri | NSH |
|---|---|---|
| 宽度 | 7px | `w-[7px]`，贴右边缘（`absolute inset-y-0 right-0`） |
| 轨道 | 透明、pill | `p-0`，不画底 |
| 滑块 | `rgba(248,246,240,.28)`、pill | `rounded-full bg-[rgba(248,246,240,0.28)]` |
| 最短长度 | 浏览器默认 | `min_thumb_length = 48` |
| 何时出现 | 有溢出就有 | `mode: Always`（有溢出才画） |
| 列表留白 | `padding-right: 4px` | 剪贴板列表 `pr(4)` |

`App()` 启动时调用一次 `ui::scrollbar::install()`。实测：125% 下滑块 8px（7×1.25）、150% 下 10px，颜色实测 R≈85（叠加在 R≈23 的底上，与 28% 白一致）。截图 `round3/clipboard-125-scrollbar.png`、`round3/clipboard-150-scrollbar.png`。

`mode` 取 `Always` 而不是 `Scrolling`：Tauri 的 webkit 滚动条只要溢出就一直画着，`Scrolling` 会在停止滚动后淡出，反而不像。

### 翻译页逐项核对（2026-12-02）

参考 `src/features/translation/TranslationPanel.css`。

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 面板 | `flex: 1`、`padding: 14px 16px`、`gap: 12`、`--radius-lg` 10、`1px white-a09`、投影 `0 16px 32px rgba(0,0,0,.24)` | 同内边距/间距/圆角/描边，`theme::panel_shadow()` | 已对齐 |
| 面板底 | 竖向渐变 `rgba(20,20,25,.88)` | `PAGE_SURFACE` 单层 | 已对齐（渐变层省略，同暂存页） |
| 四行网格 | `grid-template-rows: auto minmax(64px,.9fr) minmax(72px,.9fr) auto` | 同串 | 已对齐 |
| 方向段 | `.translation-segment` 26 高、`white-a08`/`white-a16` 边、`corner-md`、12px / 600 | `segment()` 同 | 已对齐（NSH 无 `<select>`，方向用三个段按钮） |
| 输入区 | `min-height: 64px`、8% 白底、10% 白边、聚焦 `white-a18`、13px 输入、`line-height: 1.5` | 同，`focus_within` 换 `WHITE_A18` | 已对齐 |
| 清空按钮 | 22×22，`top: 5px; right: 5px` | `absolute().top(5).right(5)`，22×22 | 已对齐 |
| 结果区 | `min-height: 72px`、顶部 1px `white-a10` 发丝线、内部滚动、13px、`line-height: 1.55` | 同 | 已对齐 |
| 空态 / 载入 | 居中 12px `--text-3`；载入为圆点转圈 | 12px `TEXT_3` + spinner | 已对齐 |
| 底部按钮 | 28px 圆钮 `white-a08` → 悬停 `white-a16`；翻译按钮 28px、`--radius-pill`、`rgba(240,240,243,.92)` 底 + `#101013` 字 | `round_button()` 同；`PRIMARY_SOFT`/`ON_PRIMARY` | 已对齐 |
| 复制反馈 | 复制后图标换对勾 | 同（`icons::CHECK`） | 已对齐 |
| 错误 / 无 key 行 | 12px `#ff9aa9` | 12px `DANGER_TEXT` | 已对齐 |
| 退出动画 | `translateY(6px)` + 淡出 180ms | 无 | **未接**：机制已验证（同一 helper 反向 + 延迟卸载），但暂存删除目前在数据层立即移除，需要先加「离场中」标记 |

### 音乐页逐项核对（2026-12-02）

参考 `MusicPlayerPanel.css`、`MusicProgress.css`、`MusicIdle.css`、`MusicEqualizer.css`。

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 页容器 | 列、`gap: 12`、直接坐在岛上（无卡片） | `music_page` 列、`gap(12)`，左右内缩 12 | 已对齐 |
| 歌曲头 | 默认 `gap: 16`、有歌词时 `gap: 12` 且头部不再拉伸 | 同条件 | 已对齐 |
| 封面 | 112×112 → 有歌词 52、`radius-xl` 16（小态 12）、`linear-gradient(150deg,#2c2c33,#19191d)`、`0 10px 28px rgba(0,0,0,.45)` + `inset 0 0 0 1px white-a08`、暂停时 `scale(.94)` | 同尺寸/圆角/投影/暂停缩放（`scale(.94)` + `transition_transform` 360ms）；底色 `ARTWORK_BG` 单色 | 已对齐（渐变见差异 1） |
| 标题 / 艺人 / 来源 | 20px → 15px、14px → 13px、12px，均单行省略 | 同 | 已对齐 |
| 均衡器 | 18×14、四根 3px 条 | 同，按音频峰值起伏 | 已对齐 |
| 侧边按钮 | 28px 圆钮 `MIC` 打开设置 | `music_icon_button` | 已对齐 |
| 进度条 | 整宽 4px、`white-a12` 轨 + `--text-2` 填充、拉开到 16px 命中条、拖动显示圆点、下方 11px 左右两行时间 | 同 | 已对齐（时间格式用 `mm:ss` / `-mm:ss`） |
| 传输区 | 居中、`gap: 28`；上一首/下一首 40（禁用 `opacity .3`）、播放 48 | 同；随机/重复在左，音量 `− 百分比 +` 在右 | 已对齐（音量控件 Tauri 是滑块，NSH 无滑块） |
| 空态 | 92px 唱片（三道 `radial-gradient` 纹路）+ 两行文字 + 一颗安静按钮，`gap: 24`、`padding: 0 12px` | 同尺寸/间距；唱片用同心圆描边代替三道渐变 | 已对齐（纹路见差异 3） |
| 封面柔光 | 封面副本 `blur(22px) saturate(1.6)`、`opacity .55`（暂停 `.3`）、圆形、`inset: 8% 4% -6%` | 同参数：绝对定位 92%×98%、`blur(22)` + `saturate(1.6)`、`rounded_full`、播放/暂停两档透明度 | 已对齐 |
| 歌词 | 滚动歌词、当前行高亮 | 已有（`lyrics_ui`），本轮未改动 | 见歌词行（进度表 9） |

### 电量页逐项核对（2026-12-02）

参考 `src/features/device-battery/PeripheralBatteryPanel.css`。

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 面板 | 列、`gap: --space-md` 12、`padding: 16px 0 18px` | 同 | 已对齐 |
| 头部 | 标题 14px / 700 + 11px 计数 + 28px 刷新圆钮 | 同（标题 14/700、计数 11、28px 圆钮） | 已对齐 |
| 头部间距 | `justify-content: space-between`、`margin-bottom: 4px` | 同 | 已对齐 |
| 列表 | 行间 `gap: 6px`、细滚动条 | `gap(6)`、全局滚动条主题 | 已对齐 |
| 设备行 | `min-height: 52`、`gap: 10`、`padding: 8px 10px`、`radius-xl` 12、`white-a04` 底 + `inset 1px white-a06` | 同 | 已对齐 |
| 设备图标 | 34×34、`radius-lg` 10、`white-a08` 底 | 同；按 kind 取鼠标/键盘/耳机/接收器/其它 | 已对齐 |
| 电量条 | 4px、轨 `white-a10`、填充 `--text-1` | 同 | 已对齐 |
| 颜色档位 | ≤15% `#ffb08a`、≤40% `#ffd479`、其余 `--text-1` | `BATTERY_LOW` / `BATTERY_MEDIUM_TONE` / `TEXT_1` | 已对齐 |
| 空态 | 居中、13px / 650 标题 + 11px 说明 | 同 | 已对齐 |
| 进场动画 | 逐行 `fade + translateY` | 无 | **未对齐**：样式 API 无进场过渡 |

### 消息页逐项核对（2026-12-02）

参考 `Messages.css`、`qq-notifications/QQNotifications.css`、`wechat/WeChatReminders.css`。

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 页容器 | `.message-panel` 列、`padding: 0 2px` | `messages_page` 列、`px(2)` | 已对齐 |
| 分段头 | `.qq-panel__header` `min-height: 46`、`padding-bottom: 12`、下沿 `1px rgba(255,255,255,.075)` | 46 高 + `pb(12)` + `WHITE_A09` 下沿 | 已对齐 |
| 头部标题 | 图标 + 12.5px / 600 | 同（`MESSAGE_CIRCLE` 15px） | 已对齐 |
| 头部动作 | 28×28 无底色，悬停 `white-a08` + 白字 | `header_button()` 同 | 已对齐 |
| 动作按钮（微信） | `.message-action` 30 高、`padding: 5px 12px`、`white-a08` 底 + `white-a10` 边、圆角胶囊、12px | `message_action()` 同 | 已对齐 |
| 通知行 | `.qq-panel__item` 13px / 600 标题 + 12px 正文、`padding: 13px 8px`、行间 `1px rgba(255,255,255,.055)`、悬停 `white-a035` | 同（悬停取 `WHITE_A04`） | 已对齐（悬停差 0.5 个色阶） |
| 空态 | 36px 图标 + 12px 一行、`padding: 16`、居中 | 同 | 已对齐 |
| 通知时间 | 行右侧 10px 等宽数字 | 无 | **未对齐**：`created_at` 是 WinRT 100ns 计数，取本地时间还要时区换算，本轮不做 |
| 来源切换 | `.message-sources` 三个分段按钮（QQ / 微信 / 邮件），30 高、12px、选中 `white-a07` + 白字 | 微信与 QQ 上下并列，无切换段 | **未对齐**：NSH 只有两个来源且都能同时显示，加段按钮会与「一屏看全」冲突 |
| 邮件 | 账户标签 + 列表 + 阅读页（`MailPanel.css` 等） | `mail_ui.rs` 只有连接与列表雏形 | **未移植** |

### 设置页逐项核对（2026-12-03）

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 结构 | 左侧栏 + 右侧单页 | `settings_sidebar` + 单一 `settings_page_body` | 已对齐 |
| 侧栏底色 | `#111317` | `Color::rgba(0x11,0x13,0x17,255)` | 已对齐（浅色 `#efeeeb`） |
| 侧栏分隔线 | `1px var(--color-white-a08)` | `.border_r(1)` + `WHITE_A08` | 已对齐 |
| 侧栏内边距 | `12px 8px 8px` | `.pt(12).px(8).pb(8)` | 已对齐 |
| 分组间距 | `margin-top: 10px` | 两组之间 `.gap(10)` | 已对齐 |
| 行高 / 圆角 | `min-height: 30px`、`--corner-md` | `theme::SIDEBAR_ROW_HEIGHT`、`CORNER_MD` | 已对齐（单测钉值） |
| 行内距 | `gap: 9px`、`padding: 0 10px` | `.gap(9).px(10)` | 已对齐 |
| 行字色 | `rgba(255,255,255,.72)` | `TEXT_2` | 已对齐 |
| 选中态 | 左侧 3px 强调条 + 着色 | `absolute` 3×16 圆角条 + `ACCENT` 底 | 已对齐 |
| 内容列 | `max-width: 600px`、`padding: 14px 20px 20px` | `SETTINGS_PAGE_WIDTH`、`.pt(14).px(20).pb(20)` | 已对齐（单测钉值） |
| 页序 | general…about，about 单独一组 | `SettingsPage` 枚举与侧栏顺序一致 | 已对齐 |
| 页面标题 | 页内 18px 标题 | `page_title` 18px / 600 | 已对齐 |
| 行距 | `--space-md`（8px）分区间、`--space-xl` 行间 | `.gap(theme::SPACE_MD)` | 约等（行间未单独加 16px） |

未对齐项：§窗口尺寸仍是 520×820 固定高（改尺寸属窗口几何，按下单前停手）；控件级细节（开关、下拉、色板、路径选择器）留第二批；「待办」页在 NSH 没有对应数据源，未列出。

### 歌词逐项核对（2026-12-03）

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 行数 | 三行（上一行 / 当前 / 译文或下一行） | 同 | 已对齐 |
| 行距 | `row-gap: 5px` | `.gap(5)` | 已对齐 |
| 左右留白 | `padding: 0 60px` | `.px(60)` | 已对齐 |
| 当前行 | 18px / 600 / `--text-1` | 18px / `SEMIBOLD` / `palette().fg` | 已对齐 |
| 侧行 | 13px / `--text-3` | 13px / `palette().faint` | 已对齐 |
| 译行 | 13px / `--text-2` | 13px / `TEXT_2` | 已对齐 |
| 行高 | `1.35` | `LineHeight::Multiple(1.35)` | 已对齐 |
| 偏移控件 | `.lyrics-offset`：药丸、11px、`rgba(30,30,34,.92)`、`inset 1px white-a08` | 同（`absolute` 右上） | 已对齐（常显而非悬停显示） |
| 折叠歌词 | 13px / 600 / 1.2 | 13px / `MEDIUM` / 单行截断 | 字重差一档（`MEDIUM` vs `SEMIBOLD`），下一批统一 |

当前行 280ms 上浮淡入（`lyrics-line-in`）已做：歌词行以行号为 key，换行即换节点，新节点以 `opacity .4 + translate_y(8)` 挂载、下一帧改成 `1 / 0`。未对齐项只剩上下遮罩（`mask-image` 无对应接口）。

### 快捷启动逐项核对（2026-12-03）

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 舞台外留白 | `padding: 8px` | `.p(8)` | 已对齐 |
| 面板 | `#1c1d21`、12px 圆角、`1px white-a12` | 同（浅色 `#f6f7f9`） | 已对齐 |
| 搜索行 | `padding: 14px 16px`、`gap: 10px`、底部发丝线 | `.pt(14).pb(14).px(16)`、`.gap(10)`、`WHITE_A08` 下边线 | 已对齐 |
| 输入 | 16px、透明底、占位 `subtle` | 16px、透明、`subtle` | 已对齐 |
| Esc 键帽 | `11px`、`1px` 边、4px 圆角、`2px 5px` | 同 | 已对齐 |
| 结果区 | `padding: 6px` | `.p(6)` | 已对齐 |
| 结果行 | `padding: 7px 10px`、`gap: 11px`、8px 圆角 | 同 | 已对齐 |
| 图标格 | 28×28 | 28×28 | 已对齐 |
| 名称 / 副标题 | 14px / 11.5px、1.4 行高 | 同 | 已对齐 |
| 选中态 | `rgba(255,255,255,.10)` | `WHITE_A10`（浅色 `rgba(0,0,0,.078)`） | 已对齐 |
| 空态 | `28px 18px`、13px、1.6 行高、居中 | 同 | 已对齐 |
| 页脚 | `min-height: 34px`、`4px 14px 8px`、11.5px | 同 | 已对齐 |
| 错误色 | `#ff9aa6` | `DANGER_TEXT` | 已对齐 |

未对齐项：窗口默认尺寸仍为 680×460（Tauri 由前端按结果数调整），改属窗口几何；结果行右侧的类型标签 Tauri 没有，保留。

### 截图工具逐项核对（2026-12-03）

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 设置行 | `min-height: 46px`、`padding: 14px 14px`、`gap: --space-xl` | `setting_row` 同 | 已对齐 |
| 行标签 | 14px / 400 / `--color-text` | 14px / `text_color(dark)` | 已对齐 |
| 快捷键行 | `grid: 1fr auto`、`padding: 14px` | 同 | 已对齐 |
| 键帽 | `.key-record-button` 30px 高、`min-width: 64px`、8px 圆角、12px/600、`white-a08` | `key_chip` 同 | 已对齐 |
| 录制态 | `rgba(120,170,255,.28)` + 白字 | 同 | 已对齐 |
| 尝试按钮 | `.screenshot-try-button` 32px 药丸、`0 14px`、12px/600、`white-a08` | `try_button` 同 | 已对齐 |
| 幽灵按钮 | `.screenshot-ghost-button` 32px、`0 12px`、悬停 `white-a10` | `ghost_button` 同 | 已对齐 |
| 格式控件 | `.screenshot-format-control { width: 150px }` | `.w(150)` | 已对齐 |
| 色板 | 26×26、7px 圆角、`1px white-a18` 边 | 同（高级面板） | 已对齐 |
| 工具键格 | 13px 标签 + 键帽 | 标签 11px | 未对齐（仍用 11px，下一批改 13px） |
| 工具条 chips | `.screenshot-toolbar-chip` 26px 高、7px 圆角、12px/600、关 `rgba(255,255,255,.045)` 文字 40% | `chip` 同 | 已对齐 |
| 错误行 | `padding: 0 14px 14px`、12px、`#ff9aa9` | 同（`DANGER_TEXT`） | 已对齐 |
| OCR 提示 | 11px 弱色 | `TEXT_3` 11px | 已对齐 |

未对齐项：选择目录按钮（Tauri 有系统文件夹选择器，NSH 目前只输入路径）；OCR 语言下拉仍是药丸组；键位录制借用 1×1 隐藏输入框承接焦点，Tauri 是按钮自身聚焦。

### 更新提示逐项核对（2026-12-03）

| 项 | Tauri | NSH | 状态 |
|---|---|---|---|
| 结构 | About 页首行是整行按钮，图标 + 标题 + 10px 细节 | `update_row` 同 | 已对齐 |
| 行内距 | `padding: 12px 16px` | 同 | 已对齐 |
| 悬停 | 整行 `white-a06` | `.hover(WHITE_A06)` | 已对齐 |
| 忙碌图标 | `--color-sky` + 旋转 | `SKY`（未旋转，见下） | 色已对齐 |
| 错误文字 | `#ffd8df`（10–11px） | `Color::rgba(0xff,0xd8,0xdf,255)` | 已对齐 |
| 细节字号 | `10px`、1.4 行高 | 同 | 已对齐 |
| 文案 | 前端 i18n | 移入 `locales/*.yml`（`update_*`） | 已对齐（原来硬编码中文） |

未对齐项：下载进度条（`.update-panel__track`）未做——`update::download_and_stage` 目前不回报字节进度；忙碌图标不旋转（`Spin` 关键帧只对已挂载元素生效，需改结构，留后）。

## 误判更正（2026-12-02 / 12-03）

前几轮把几条本来能做的写成了「做不到」，都在这一轮改掉了。记下查过的位置，避免再犯：

| 曾经的说法 | 实际 | 证据 |
|---|---|---|
| 多列 `1fr` 网格不可用，只能写死 145/295 | 可用，已改成 `repeat(n, minmax(0, 1fr))` | `nsh-core/src/grid.rs` 整个文件是 CSS grid 语法；样式入口 `element/style.rs::grid_template_columns` |
| `scroll()` 不能定制滚动条 | 能，已用全局 `ScrollbarTheme`（7px、28% 白 pill） | `nsh-base::scrollbar::ScrollbarTheme` + `set_scrollbar_theme`，见「滚动条」节 |
| `group_hover` 只影响自身，够不到子节点 | 够得到，卡片 `.group()` 后子元素 `group_hover` 生效 | `element/style.rs::group_hover` → `in_group(.., state::HOVERED, ..)`；本轮磁贴悬停操作行与图片抬起都靠它 |
| 没有滤镜，缺失文件没法降饱和 | 有，`.grayscale(/.opacity(/.blur(/.saturate(` 都在 `Styled` 上 | `element/style.rs` 中 `FilterFn` 与 `blur/brightness/contrast/grayscale/hue_rotate/invert/saturate/sepia` 一组方法 |
| 名称删除线做不了 | 能做，`.line_through()` | `element/style.rs` 的 `Decoration` 一组：`underline` / `line_through` / `no_underline` |
| 名称主干/扩展名分色要先有富文本 | 不必，相邻两个 `Text` 就够（主干 `truncate()`、扩展名常显） | 本轮 `file_shelf_ui::name_line` |
| 一次性进场动画做不了，只能靠 `@keyframes` | 能做：节点先以初始态挂载，隔一帧改成终态，`transition_*` 就会跑；本轮已在切页、设置分页、歌词行、暂存磁贴上落地 | `nsh/src/ui/motion.rs`，验证过程见「动效」节 |
| 挂载首帧就当成过渡起点，所以没有起点可过渡 | 不是；但**计时器不能在建树时启动**，否则元素真正上屏时早已过期 | 见「动效」节的两个坑 |

仍然确实做不到的一类：

- **需要父/兄弟选择器的样式**：页点的 `:has(+ :hover)` 这类没有对应 API。

## 动效（2026-12-03）

`nsh-core` 没有自定义关键帧，但**进场仍然能做**：把节点以初始样式挂载，隔一帧改成终态，`transition_opacity` / `transition_transform` 就会补间。封装在 `nsh/src/ui/motion.rs::enter(content, from_opacity, from_y, duration_ms, delay_ms)`，`delay_ms` 用来做逐项错开。

已经接上的位置：

| 位置 | 起始 → 终态 | 时长 | 错开 |
|---|---|---|---|
| 岛内切页（6 页） | `opacity 0 / y 4` → `1 / 0` | `theme::PAGE_ENTER_MS`（180ms） | — |
| 设置窗口分页 | 同上 | 180ms | — |
| 歌词当前行 | `opacity .4 / y 8` → `1 / 0` | `theme::LYRIC_LINE_MS`（280ms） | 每次换行 |
| 暂存磁贴 / 行 | `opacity 0 / y 6` → `1 / 0` | `theme::SHELF_ARRIVE_MS`（520ms） | 序号 × 30ms，最多 8 项 |

验证方式（本轮唯一一次抓图，只为确认过渡真的跑起来）：把 `PAGE_ENTER_MS` 临时改成 6000ms，启动后立刻抓一张（展开后约 200ms）、2.5s 后再抓一张，最后 6s 时再抓一张。前两张的像素差 mean ≈ 6.06（差异集中在页面区 y≥103），后两张 ≈ 0.53（已稳定），说明内容确实在过渡中而不是瞬间到位；随后把时长改回 180ms。这条验证只跑一次，结果记在这里，不再重复抓图。

两个坑（都踩过）：

1. **计时器不能在建树时启动。** 第一版在 `enter()` 里直接 `spawn(async { timer(40ms).await; shown.set(true) })`，岛上六页是一次性建好、展开时才上屏的，等页面真正显示时计时器早就走完了，动画一次都没跑（临时把时长设成 6000ms、延迟设成 400ms 后抓图仍是完全不透明，才定位到这里）。
2. **正确时机是元素第一次 `on_layout`。** 改成在 `on_layout` 回调里（用 `Cell<bool>` 保证只接一次）再起计时器/置位，过渡就有了起点；上表的四处都走这条路径。

离场沿用同一机制反过来：先把信号置回起始态，等过渡时长到了再卸载节点（而不是立刻 `when(false)`）。目前只有暂存删除需要它，而删除现在是数据层立即移除，尚未接；接的时候要给条目加「离场中」标记，避免列表在过渡中途就重排。

## 分页外壳

Tauri 的展开岛是「页头 + 单一页 panel」：`IslandPages.tsx` 里每个页都是一条互斥的 `page === "…"` 条件，同一时刻只渲染一个；页点就是切页器。NSH 之前把所有面板竖着堆在卡片里，那个结构在 Tauri 里不存在。

现在改成同一模型：`lib.rs` 里新增 `enum IslandPage { Clipboard, Shelf, Translation, Music, Battery, Messages }`，`expanded_island` 按 `page` 只渲染一个页，页头六个页点切页。原来平铺在卡片上的几块各归其位：

| 原来平铺的块 | 现在 |
|---|---|
| 媒体 / 歌词 | `IslandPage::Music` |
| 电量 | `IslandPage::Battery` |
| 微信提醒 / QQ 通知 | `IslandPage::Messages` |
| 剪贴板 | `IslandPage::Clipboard`（默认页） |

**有意的差异**：

- **页集合**：Tauri 的内置页是 `todo / music / clipboard / shelf / qq / battery / translation`，默认页是 `todo`。NSH 没有待办数据，不造待办功能，所以没有 `todo` 页，默认页是剪贴板。Tauri 的 `qq` 页在 NSH 叫 `Messages`（微信 + QQ 同页）。
- **页点**：Tauri 的页点可拖动重排、可配置显示；NSH 现在固定六个，顺序即枚举顺序。`Messages` 在 Tauri 没有页点（从收起栏进），NSH 用强调色给它加了一个，否则这页无法从页头到达。这是**唯一保留的页点差异**，尺寸/间距/颜色必须继续逐项对齐 `.dot-button`，不因为多了两个页点而变形：

  | 项 | Tauri（`IslandHeader.css`） | NSH（`ui/widgets.rs::page_dot`） |
  |---|---|---|
  | 命中区 | `24×34` | `24×34`（`DOT_WIDTH × HEADER_HEIGHT`） |
  | 胶囊 | `18×12`，`top 11 / left 3` | `18×12`，`DOT_CAPSULE_*`，在 24×34 里居中即 `top 11 / left 3` |
  | 间距 | `.editor-dots` `gap: 4px` + 左内边距 `4px` | 行 `gap: SPACE_XS(4)` + `ml(SPACE_XL)(12)`（= Tauri 的 8 网格间距 + 4 内边距） |
  | 常态光晕 | `0 0 12px var(--dot-glow)` | `dot_glow()`，12px、同 alpha(118/255≈0.46) |
  | 选中 | `scale(1.1)` + `0 0 0 2px white-a18, 0 0 14px glow` | `scale(1.1)` + `dot_glow_active()`，2px `WHITE_A18` 环 + 14px 光晕 |
  | 悬停 | `translateY(-3px) scale(1.4)` + `brightness(1.12)` | `translateY(-3) scale(1.4)`；**没有** `brightness`，样式 API 里没有 filter |
  | 邻位跟随 | 相邻页点 `translateY(-1px) scale(1.12)` | 不支持——需要 `:has(+ :hover)` 这类兄弟选择器，NSH 没有 |

  颜色六项也逐条对照过：剪贴板 `#f4a7c4`、暂存 `#d8d6cf`、翻译 `#ff9a76`、音乐 `#b69cff`、电量 `#9ae2bd`、强调色（待办/消息）`ACCENT`。
- **高度固定**：Tauri 按页变高（`expandedHeight.ts` / `useSettingsPageHeight`），NSH 恒为 620×420。改高度属于窗口几何，不在本轮范围，这是目前有意的差异。
- **AI 运行状态**：**已定：不单独成页、不并进消息页，只在有新事件时冒一条提示，其余时间展开卡里没有它。**
  依据：Tauri 的 `src/windows/island/`（含 `IslandPages.tsx`）和 `src/features/cindy-notifications/` 里**都没有** AI / agent 运行状态这个面板或页，它是 NSH 移植时自己加的。目标是向 Tauri 看齐，所以移除它既符合对齐、损失也最小。实现复用现有通知能力（收起栏的摘要 + 通知提示），不为它新造一套；`ai_panel` / `ai_summary_row` 保持 parked（`#[allow(dead_code)]`），下一轮再决定删还是并进通知流。收起栏的状态点继续显示摘要。

## 本轮已落地

- 新增 `nsh/src/ui/`：token、图标、零件三部分，在 `nsh/src/lib.rs` 里以 `mod ui;` 挂上。
- `palette()` 换成 Tauri 色值（暗色直接用 `theme::` 常量），所以尚未重做的页面配色也随之改变；浅色沿用同一套 alpha 但落在纸白底上。
- 收起、展开、页头三处按上表重写；旧的文字按钮 `EN / ⚙ / ^` 换成图标，`复制 / 收藏` 等页内文字按钮留到各页时改。
- 删掉随之失效的 `ai_dot`、`divider`（新代码内联了它们）。

## 功能差异（不是视觉未对齐）

以下三项在 Tauri 有完整实现，NSH 侧缺少对应的数据或交互，属于功能差异，不计入视觉对齐清单：

- **通知时间显示**：QQ / 微信通知的 `created_at` 是 WinRT 的 100ns 计数，要显示成本地时间还需按宿主时区换算，目前直接省略时间行。
- **消息来源分段按钮**：Tauri 的通知页按来源分段（QQ / 微信），NSH 是双源同屏，切分段会把另一来源藏起来，与现有布局冲突，因此不做分段按钮。
- **邮件阅读整页**：QQ 邮箱的正文阅读页未移植，NSH 只有邮件提醒列表与未读角标。

## 已知差异与取舍

- **模糊与玻璃**：nsh-core 0.7.2 有 `backdrop_blur`，但宿主窗口目前不透明、也没有做 backdrop 采样，本轮只用渐变 + 投影模拟材质。真正的毛玻璃需要改窗口属性，属于行为改动，留到单独一轮。
- **字体**：`FONT_UI` 已定义但还没全局应用，页面会在改造时逐块接上，避免一次性改变所有文案的换行。
- **设置窗口尺寸**：Tauri 的设置窗口随内容自适应，NSH 侧仍是固定 520×820；改尺寸属于窗口几何，留到专门一轮，现按 600px 内容列 + 侧栏排版，窗口更窄时右列被裁的是内容而不是布局。
- **页点数量**：Tauri 默认 6 个（待办 / 音乐 / 剪贴板 / 暂存 / 翻译 / 电量），NSH 有 6 个（剪贴板 / 暂存 / 翻译 / 音乐 / 电量 / 消息）。多出的消息页点在 Tauri 里没有对应物，样式已逐项对齐 `.dot-button`，是唯一保留的结构差异。
- **渐变与滤镜**：样式 API 没有线性渐变、`filter: blur` 与 `grayscale`，凡 Tauri 靠它们做材质的地方（面板底、封面光晕、缺失文件降饱和、唱片纹路）都用单色或描边近似，逐页表里已逐条注明。
- **图标**：`icons.rs` 由 lucide 生成后带 `#[allow(dead_code)]`，未用到的图标会在对应页面接上后消失。

## 已撤销的「阻塞」：抓图工具造成的假象

上一轮记录的「右对齐控件落到窗口之外」是**测量错误，不是布局 bug**。

原因：抓图用的是 `PrintWindow`，而执行抓图的 PowerShell 进程是 DPI 未感知的。2026-11-30 用同一进程做过对照实验：非 DPI-aware 进程里 `GetWindowRect` 报的窗口是 **620×420**（窗口自己 `GetDpiForWindow` 仍是 120），按这个虚拟矩形 `CopyFromScreen` 只能拷到表面左上角的 620×420 物理像素——**右下角 20% 被丢掉**。于是所有贴右的控件（chevron、条数、最右的工具按钮）看起来都被切掉，卡片看起来比窗口宽；150% 时丢掉的是更多。

两次错误结论都由此而来：先前「卡片 644 宽、居中偏移 -12」和「`left(462)` 实测落在 566」同样是这个位图的坐标，不是布局坐标。

**抓图一律用 `nsh/scripts/capture-window.ps1`，禁止再用 `PrintWindow`。**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File nsh/scripts/capture-window.ps1 `
  -Out docs/assets/nsh-ui-parity/round2/y125-expanded.png -Expanded
```

脚本做三件事，缺一不可：

1. `SetProcessDpiAwarenessContext(-4)`（PER_MONITOR_AWARE_V2），让进程按物理像素工作；必须在取任何坐标之前调用。
2. `EnumWindows` 按**窗口类名**找句柄（`NshWindow` / launcher / translation），不要用 `MainWindowHandle`——同一进程里还有 `airsnip.hidden`、`FocusdIslandHost`、`MSCTFIME UI` 等隐藏窗口，取到哪个是随机的。
3. `GetWindowRect` 的物理矩形 → `CopyFromScreen` 1:1 拷贝，然后打印 `monitor_dpi / window_dpi / client / window / logical` 五行，方便和设计值对账（脚本末行会自己标 `ok` 或 `MISMATCH`）。

用这套方式重测：展开页头三个按钮落在逻辑 **462..604**（`ISLAND_ACTIONS_INSET=462` + 138 宽，右边距 20），收起胶囊的状态点 / `运行 4` / `焦点岛` / `30 条` / chevron 全部完整。**没有盒模型问题，窗口几何和命中测试都不需要动。**

跨屏 DPI 重算也顺带验证了：125% → 窗口 775×525，切到 150% 显示器 → 930×630，`center_on` 正常重算。

顺带作废一个旧疑点：早先记过的「客户区 744×504」不是真实窗口尺寸，是那几次非 DPI-aware 抓图/测量留下的数字，不再追查。

跨屏 DPI 重算也顺带验证了：125% → 窗口 775×525，切到 150% 显示器 → 930×630，`center_on` 正常重算。

## 页面区高度与滚动

展开页把 AI 状态、媒体、歌词、电量、微信、QQ、剪贴板**全部竖着堆**在一个 620×420 的卡片里，总高必然超出卡片。

原因不是「没有滚动容器」——早先记过一句 `nsh-core 0.7.2 只有 overflow_hidden()` 是错的，`nsh_core::element::host::scroll()` 一直存在并且在 prelude 里。真正的原因是**弹性子项的默认最小高度**：卡片是 `flex_col`，页面区写了 `flex_1()` 但没写 `min_h(0)`，于是按内容高度撑开，把卡片顶穿，搜索框被推到卡片外面。

已修。这一类问题在滚动容器里会反复出现，统一记成**一条通用规则**，后面每页都按它检查：

> **弹性 / 滚动容器里的子项，主轴和交叉轴都要显式让出收缩余量：主轴 `min_h(0)`（横向是 `min_w(0)`），交叉轴 `w_full` / `h_full` 或显式宽度。** 只写 `flex_1()` 或什么都不写，尺寸就由内容决定：高度方向按内容撑开把卡片顶穿，宽度方向按最长一行撑开溢出卡片。

三条具体表现（同一条规则，不同轴）：

1. **高度：`flex_1()` 不带 `min_h(px(0.0))`。** 卡片是 `flex_col`，页面区的默认 `min-height: auto` 让它按内容高度撑开，搜索框被推到窗口外。`flex_1()` 只决定"分到多少比例"，`min_h(0)` 才决定"允许缩到多小"。
2. **宽度：滚动区里不给 `w_full + min_w(0)`。** 滚动区的交叉轴尺寸跟着内容走，剪贴板那条超长预览行会把整张卡片撑出去。行本身要 `w_full + min_w(0) + overflow_hidden`，承载多块面板的页还要给外层一个显式宽度（音乐页、消息页用 `w(px(EXPANDED_WIDTH))`）。
3. **`scroll()` 里再套 `scroll().flex_1()` 会拿到 0 高度。** 内层在外层滚动区里没有可分配的高度，高度算成 0，列表永远不出现。要么只留一层滚动，要么给内层显式高度。

当前结构：页面区是**固定高度、自己不滚**的容器（`view().flex_1().min_h(0).overflow_hidden()`），每个页各自套一层滚动（`fn page_scroll`），和 Tauri 里"页面自己管溢出"一致。窗口尺寸全程未变（620×420）。

## 热键与展开态一致性

现象：「窗口已经是 775×525，内容还停在收起胶囊」，用户视角就是"点开了但没打开"。

**排查结论：热键没有被两边同时持有，代码里没有要拆的双触发。** 展开模式下 App 的快捷键安装是空实现（`#[cfg(feature = "embedded")] pub fn install_shortcut(_expanded: Signal<bool>) {}`），Ctrl+Shift+I 只有一个所有者——宿主消息窗口的 `RegisterHotKey(HOTKEY_TOGGLE, MOD_CONTROL|MOD_SHIFT, 'I')`；App 侧的状态由 `embedded::start` 每 60ms 轮询 `wanted_expanded()` 单向同步，不存在第二条写入路径。

按最小动作复测（都在同一构建上跑）：

| 场景 | 次数 | 结果 |
|---|---|---|
| 连续 Ctrl+Shift+I 开关（每次等 1.2s 读客户区尺寸 + App 同步日志） | 10 | 10/10 尺寸与内容一致 |
| 重启进程后 0.9s 内立刻按热键（启动竞态） | 5 | 5/5 展开为 775×525 且内容已展开 |
| 展开后抢走焦点（另开记事本）再抓图 | 1 | 仍保持展开，未自动收起 |
| 抓图脚本自身判定（尺寸 + 渲染内容） | 10 | 10/10 PASS |

记录（逻辑尺寸 = 物理 / 缩放；125%）：

```text
1 collapsed PASS client=400x50     6 expanded  PASS client=775x525
2 expanded  PASS client=775x525    7 collapsed PASS client=400x50
3 collapsed PASS client=400x50     8 expanded  PASS client=775x525
4 expanded  PASS client=775x525    9 collapsed PASS client=400x50
5 collapsed PASS client=400x50    10 expanded  PASS client=775x525
```

验收图：`docs/assets/nsh-ui-parity/round2/toggle-expanded-content.png`（第 10 次展开后抓的，页头六个页点、剪贴板页内容都在）。

**那之前的"没打开"是怎么来的：抓图脚本的判定口径。** 旧脚本只用客户区宽度判断展开成功，宽度一到位就保存——如果那一刻表面还没重绘完，存下来的就是"窗口大了、内容还是胶囊"的图，看起来像状态不同步。同时我手工跑的 `toggle.ps1` 和脚本内部的重按可能在一秒内都发一次热键，把中间态抓进了图里。

修的是**判定**，不是状态机：`capture-window.ps1` 现在两项一起验——客户区宽度对上，**且页点真的画出来了**（`Test-ExpandedContent` 扫页头色带里有没有高饱和像素，页点只存在于展开卡）。任一项不符才重按热键，最多 3 次，仍不符就打印 `MISMATCH` 而不是保存一张假图。热键、状态同步、窗口几何都没有改动。

## 旧截图审计（2026-11-30）

用上面的判据回查早期验收留下的图：**岛窗口截图如果是 125% 显示器，物理尺寸必然是 400×50（收起）或 775×525（展开）**；出现 320×40 / 620×420 就说明抓图进程是 DPI 未感知的，图只剩左上角，右侧内容不可信。

| 目录 | 结论 |
|---|---|
| `nsh-media/2026-11-24/idle-collapsed.png`（320×40）、`idle-expanded.png`（620×420） | **无效**，就是非 DPI-aware 抓图的典型尺寸。恰好那版页头还没有右上工具按钮，切片没被看出来。需重拍。 |
| `nsh-media/*-collapsed.png`（400×50）、`*-expanded.png`（775×525）、`drag-*.png` | 尺寸与 125% 物理值一致，抓图方式可信，内容有效。 |
| `nsh-file-shelf/2026-11-24/*`（除 `secondary-150.png`、`picker-125.png`、`settings-shelf-125.png`） | 775×525 / 400×50，有效。`secondary-150.png` 标 150% 却是 775×525（= 125% 物理值），**标签与内容不符**，需要确认是拍在 125% 屏还是抓图被裁。`picker-125.png` 是文件选择对话框，`settings-shelf-125.png` 是设置窗口，各自独立，有效。 |
| `nsh-messaging/2026-11-24/qq-*.png` | 775×525，有效。`mail-*.png` 是设置窗口（668×1072），有效。 |
| `nsh-translation/2026-11-24/island-auto.png` | 775×525，有效。其余是窗口截图/设置窗口，有效。 |
| `nsh-settings/*.png` | `ai-panel-125`、`ai-three-states`、`media-battery-125`、`media-parity-125` 都是 775×425，高度比 525 少 100——是**人为截掉顶部 100px 的区域图**，宽度对、内容完整，作为局部对比有效，但不能当整卡证据。`primary-125-*` / `secondary-150-*` 是设置窗口（668×797 / 668×1022），与岛窗口无关。 |
| `nsh-dpi/primary-125-collapsed.png`（460×130）、`secondary-150-expanded.png`（1010×600） | 屏幕区域裁图，不是窗口 1:1，用于说明 DPI 差异仍然成立，但不用于像素对账。 |
| `nsh-launcher/2026-11-24/*` | 混合：`3541×1152` 是全屏截图，`850×575` / `870×595` / `880×600` 是区域裁图，`1020×690` 标 150%。都是非岛窗口的独立窗口，需逐张按当时场景判断，暂不作为像素证据引用。 |

**结论**：绝大部分历史截图是 125% 物理尺寸，抓图方式可信；明确作废的是 `nsh-media` 的两张 `idle-*`。带 `secondary-150` 的两张标签需要复核。这两条已经写进下面的待办，不重拍就不会再引用。

## 验证

- 静态：`cargo check --manifest-path nsh/host/Cargo.toml`、`cargo clippy --manifest-path nsh/host/Cargo.toml`（`nsh/src/wechat.rs` 的 `is_multiple_of` 提示是既有问题，不在本次范围）。
- 构建产物：`cargo build --manifest-path nsh/host/Cargo.toml`，运行 `nsh/host/target/debug/focusd-island-host.exe`。
- 截图：`docs/assets/nsh-ui-parity/round1/` 下的 `x125-collapsed.png`、`x125-expanded.png`、`x150-collapsed.png`、`x150-expanded.png`，用 DPI-aware 的 `CopyFromScreen` 按 `NshWindow` 的物理矩形 1:1 抓取（`nsh/host/target/debug/focusd-island-host.exe`，抓前先退出已安装的 0.2.0 以避开单实例互斥，抓完恢复）。
- DPI 说明：本机没有 100% 缩放的显示器，逻辑基准按 620×420 / 320×40 记录，不拍 100% 档。125% 档窗口 775×525 物理像素（= 620×420 逻辑），150% 档 930×630（= 620×420 逻辑），两者都是 DPI-aware 抓图，缩放已验证。
- 逐屏与 Tauri 版并排比对：外壳三屏已用同一套方式确认（下表的实测值）。
- 主题常量单测（2026-12-02）：`nsh/src/ui/theme.rs` 与 `nsh/src/ui/scrollbar.rs` 里的 `#[cfg(test)]` 模块把圆角、字号、扩展宽度、内边距、文本/按钮/电量色、面板投影与滚动条主题逐条钉在它们读自的 Tauri 样式表数值上，值一漂移测试就失败。运行：`cargo test --manifest-path nsh/Cargo.toml`（128 项通过）。
- 翻译 / 音乐 / 电量 / 消息四屏按源码逐项对齐，没有新增截图；视觉验收留到统一抓图（收起 / 展开 / 任一页，125%）。
- 设置 / 歌词 / 快捷启动 / 截图 / 更新五屏（2026-12-03）同样按源码落值：`theme.rs` 新增 `SIDEBAR_WIDTH`、`SIDEBAR_ROW_HEIGHT`、`SETTINGS_PAGE_WIDTH` 三个常量并有单测钉值；`cargo test --manifest-path nsh/Cargo.toml` 130 项通过。
- 更新提示的状态文案从硬编码中文移入 `locales/zh-CN.yml` 与 `en.yml`（`update_checking` / `update_latest` / `update_found` / `update_no_endpoint` / `update_downloading` / `update_applied` / `update_signed_note` / `update_unsigned_note`）。

### 窗口尺寸与 DPI 契约（实测）

同一次抓图里同时记录显示器 DPI、窗口 DPI、客户区物理尺寸与位图尺寸，两档 DPI 各一次：

| 状态 | monitor_dpi | GetDpiForWindow | 客户区 | 位图 | 逻辑尺寸 | 误差 |
|---|---|---|---|---|---|---|
| 125% 收起 | 120 | 120 | 400×50 | 400×50 | 320×40 | 0 |
| 125% 展开 | 120 | 120 | 775×525 | 775×525 | 620×420 | 0 |
| 150% 收起 | 144 | 144 | 480×60 | 480×60 | 320×40 | 0 |
| 150% 展开 | 144 | 144 | 930×630 | 930×630 | 620×420 | 0 |

`monitor_dpi` 与 `GetDpiForWindow` 每次都相等，客户区 = 逻辑尺寸 × dpi/96，没有偏差，所以 `size()` / `center_on()` 与那段 watchdog 不需要改。

### 右侧元素落点（实测，逻辑点）

在页头带（y 22..44）逐列扫描亮像素，两档换算后：

| 元素 | 125% | 150% | 设计值 |
|---|---|---|---|
| 标题图标 | 21.6..32.8 | 22..32.7 | `ISLAND_PADDING_X` = 20 起 |
| 三个页点 | 104..177.6 | 104..178 | 24 宽、间距 12 |
| 搜索按钮字形 | 500.8..512.8 | 500.7..513.3 | 按钮 490..524 |
| 设置按钮字形 | 538.4..550.4 | 538.7..551.3 | 按钮 528..562 |
| 收起按钮字形 | 578.4..587.2 | 578.7..587.3 | 按钮 566..600 |
| 右内边距 | 20.0 | 20.0 | 20 |

收起胶囊同法扫描：chevron 字形止于 298，按钮右缘 302，右内边距 18.0（与设计一致）。

### `backdrop_blur` 实测结论

`nsh-core` 0.7.2 确实有 `backdrop_blur` / `backdrop_saturate`，在展开卡片上挂 `backdrop_blur(px(22))` + 半透明底（`rgba(0,0,0,150)`）后：编译通过、运行时无报错，但卡片仍然是不透光的纯黑，背后的桌面完全没有透出或被模糊。说明宿主窗口的表面不采样桌面（或表面根自己刷了不透明底），真正的磨砂玻璃需要改窗口/表面合成方式，属于行为改动。已回退到渐变 + 投影模拟，代码里没有留下 `backdrop_blur`。
