//! FocuSD Island on NSH: Phase 2 shell and clipboard pilot.
//!
//! The Win32 host (nsh/host) owns the top-level window and embeds this root
//! through AppView. The island keeps the capsule, adds a searchable
//! text/image clipboard with favorites, and a small settings page.

mod ai;
mod battery;
mod launcher;
mod launcher_ui;
mod lyrics;
mod lyrics_ui;
mod mail;
mod mail_ui;
mod media;
mod qq;
mod qq_ui;
pub mod screenshot;
mod screenshot_ui;
mod screenshot_advanced_ui;
mod sound;
mod translation;
mod translation_ui;
pub mod diagnostics;
pub mod update;
mod update_ui;
mod clipboard;
mod file_shelf;
mod file_shelf_media;
pub mod file_shelf_drag;
pub mod file_shelf_picker;
mod file_shelf_ui;
mod ui;
pub mod focus;
#[cfg(feature = "embedded")]
pub mod embedded;
mod preferences;
mod window;

use std::{
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use nsh_core::{element::input, prelude::*, Color, LineHeight};

use ai::{AgentSession, AgentState, AiSnapshot};
use battery::PeripheralBatteryDevice;
use clipboard::{ClipItem, ClipKind, ClipboardHistory};
use launcher_ui::{LauncherSettingsState, LauncherState};
use lyrics_ui::LyricsState;
use translation_ui::{TranslationSettings, TranslationState};
use media::MediaState;
use ui::{icons, theme, widgets};

/// The pages the expanded island can show, one at a time. Tauri's set also has
/// `todo` (the default there) and `settings`; NSH has no todo data and opens
/// settings inside the card, so its dots are this list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum IslandPage {
    Clipboard,
    Shelf,
    Translation,
    Music,
    Battery,
    Messages,
}

#[cfg(feature = "embedded")]
fn wechat_set_enabled(enabled: bool) {
    embedded::set_wechat_enabled(enabled);
}
#[cfg(not(feature = "embedded"))]
fn wechat_set_enabled(_enabled: bool) {}

#[cfg(feature = "embedded")]
fn wechat_status() -> (bool, Option<u64>) {
    (embedded::wechat_available(), embedded::wechat_pending())
}
#[cfg(not(feature = "embedded"))]
fn wechat_status() -> (bool, Option<u64>) {
    (false, None)
}

#[cfg(feature = "embedded")]
fn wechat_request_focus() {
    embedded::request_focus_wechat();
}
#[cfg(not(feature = "embedded"))]
fn wechat_request_focus() {}

#[cfg(feature = "embedded")]
fn take_dropped_files() -> Vec<String> {
    embedded::take_dropped_files()
}


#[cfg(feature = "embedded")]
fn take_drag_result() -> Option<Result<(), String>> {
    embedded::take_drag_result()
}


#[cfg(feature = "embedded")]
pub(crate) fn request_file_drag(paths: Vec<String>) -> Result<(), String> {
    embedded::request_drag(paths);
    Ok(())
}

#[cfg(not(feature = "embedded"))]
pub(crate) fn request_file_drag(_paths: Vec<String>) -> Result<(), String> {
    Err("拖出文件只支持宿主窗口。".to_string())
}

#[cfg(feature = "embedded")]
fn take_pick_result() -> Option<Result<Vec<String>, String>> {
    embedded::take_pick_result()
}


#[cfg(feature = "embedded")]
pub(crate) fn request_file_pick() {
    embedded::request_pick();
}

#[cfg(not(feature = "embedded"))]
pub(crate) fn request_file_pick() {}


// The standalone build sizes its window with these; the embedded host keeps its own copy
// in `host/src/island.rs`, so they read as unused there.
#[allow(dead_code)] const COLLAPSED_WIDTH: f32 = 320.0;
#[allow(dead_code)] const COLLAPSED_HEIGHT: f32 = 40.0;
#[allow(dead_code)] const EXPANDED_WIDTH: f32 = 620.0;
#[allow(dead_code)] const EXPANDED_HEIGHT: f32 = 420.0;

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    bg: Color,
    fg: Color,
    muted: Color,
    faint: Color,
    border: Color,
    row: Color,
    input: Color,
    accent: Color,
    running: Color,
    warning: Color,
    success: Color,
}

pub(crate) fn palette(dark: bool) -> Palette {
    // The dark side is the Tauri island's own palette (`src/styles/tokens.css`); a light island
    // keeps the same alphas over a paper surface.
    if dark {
        Palette {
            bg: theme::ISLAND_BG,
            fg: theme::TEXT_1,
            muted: theme::TEXT_2,
            faint: theme::TEXT_3,
            border: theme::WHITE_A08,
            row: theme::WHITE_A04,
            input: theme::WHITE_A06,
            accent: theme::ACCENT,
            running: Color::rgba(91, 156, 245, 255),
            warning: theme::WARNING,
            success: theme::SUCCESS,
        }
    } else {
        Palette {
            bg: rgba(0xF7F7F5FF).into(),
            fg: rgb(0x1B1D21).into(),
            muted: rgba(0x1B1D21AE).into(),
            faint: rgba(0x1B1D218A).into(),
            border: rgba(0x00000014).into(),
            row: rgba(0x0000000A).into(),
            input: rgba(0x0000000F).into(),
            accent: rgb(0x2E86B8).into(),
            running: rgb(0x2F6FD0).into(),
            warning: rgb(0xB57616).into(),
            success: rgb(0x2E8B62).into(),
        }
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct AiState {
    enabled: Signal<bool>,
    snapshot: Signal<AiSnapshot>,
    sessions: Signal<Vec<AgentSession>>,
    watermark: Signal<i64>,
    kinds: [Signal<bool>; 4],
}

#[derive(Clone, Copy)]
struct LyricsSettingsState {
    folder: Signal<String>,
    online: Signal<bool>,
    chinese: Signal<bool>,
}

#[derive(Clone, Copy)]
struct SettingsState {
    detached: Signal<bool>,
    auto_tuck: Signal<bool>,
    auto_error_reports: Signal<bool>,
    dark: Signal<bool>,
    clipboard_enabled: Signal<bool>,
    capture_images: Signal<bool>,
    max_items: Signal<usize>,
    ai: AiState,
    wechat_enabled: Signal<bool>,
    qq_enabled: Signal<bool>,
    mail: mail_ui::MailState,
    sound_enabled: Signal<bool>,
    lyrics: LyricsSettingsState,
    music_sources: Signal<Vec<media::KnownSource>>,
    translation: TranslationSettings,
    launcher: LauncherSettingsState,
    screenshot: screenshot_ui::ScreenshotSettingsState,
    shelf_show_count: Signal<bool>,
    shelf: file_shelf_ui::ShelfState,
    update: update_ui::UpdateState,
}

#[native_module("focusd-island-nsh/native")]
fn native(registry: &mut Registry) {
    registry.assets(assets!());
    registry.register::<App>();
}

/// The island root: capsule, clipboard history and settings.
#[component]
pub fn App() -> impl IntoElement {
    ui::scrollbar::install();
    let expanded = signal(false);
    let preview = signal(false);
    let hover_ticket = signal(0u64);
    let settings_open = signal(false);
    let settings_page = signal(SettingsPage::General);
    let query = signal(String::new());
    let saved = preferences::load();
    let dark = signal(saved.dark);
    let clipboard_enabled = signal(saved.clipboard_enabled);
    let capture_images = signal(saved.capture_images);
    let max_items = signal(saved.max_items.clamp(5, 200));
    let wechat_enabled = signal(saved.wechat_enabled);
    let qq_enabled = signal(saved.qq_enabled);
    let mail = mail_ui::start(saved.mail_accounts.clone());
    let qq = qq_ui::start(qq_enabled);
    let sound_enabled = signal(saved.sound_enabled);
    let shelf_show_count = signal(saved.shelf_show_count);
    let shelf = file_shelf_ui::start(saved.shelf_max_items, saved.shelf_double_click.clone());
    let update = update_ui::start(saved.update_endpoint.clone(), true);
    let lyrics_folder = signal(saved.lyrics_folder.clone());
    let lyrics_online = signal(saved.lyrics_online);
    let lyrics_chinese = signal(saved.lyrics_chinese);
    let music_sources = signal(saved.music_sources.clone());
    let translation_enabled = signal(saved.translation_enabled);
    let translation_shortcut = signal(saved.translation_shortcut.clone());
    let translation_direction = signal(saved.translation_direction.clone());
    let translation_provider = signal(saved.translation_provider.clone());
    let translation_custom_base_url = signal(saved.translation_custom_base_url.clone());
    let translation_models = signal(saved.translation_models.clone());
    let translation_auto = signal(saved.translation_auto);
    let translation_recording = signal(false);
    let translation_key_draft = signal(String::new());
    let translation_key_saved = signal(0u64);
    let translation_key_present = signal(false);
    let translation_error = signal(String::new());
    let translation_dirty = signal(0u64);
    let launcher_enabled = signal(saved.launcher_enabled);
    let launcher_shortcut = signal(saved.launcher_shortcut.clone());
    let launcher_search_apps = signal(saved.launcher_search_apps);
    let launcher_search_files = signal(saved.launcher_search_files);
    let launcher_search_web = signal(saved.launcher_search_web);
    let launcher_engine = signal(saved.launcher_engine.clone());
    let launcher_folder_mode = signal(saved.launcher_folder_mode.clone());
    let launcher_folders = signal(saved.launcher_folders.clone());
    let launcher_shortcut_draft = signal(saved.launcher_shortcut.clone());
    let launcher_recording = signal(false);
    let launcher_folder_draft = signal(String::new());
    let launcher_error = signal(String::new());
    let launcher_dirty = signal(0u64);
    let launcher_settings = LauncherSettingsState {
        enabled: launcher_enabled,
        shortcut: launcher_shortcut,
        search_apps: launcher_search_apps,
        search_files: launcher_search_files,
        search_web: launcher_search_web,
        engine: launcher_engine,
        folder_mode: launcher_folder_mode,
        folders: launcher_folders,
        shortcut_draft: launcher_shortcut_draft,
        recording: launcher_recording,
        folder_draft: launcher_folder_draft,
        error: launcher_error,
        dirty: launcher_dirty,
    };
    let screenshot_settings = screenshot::load();
    if let Err(error) = screenshot::start(&screenshot_settings) {
        log::warn!("screenshot unavailable: {error}");
    }
    let screenshot_state = screenshot_ui::ScreenshotSettingsState::new(&screenshot_settings);
    screenshot_ui::load_ocr_languages(screenshot_state);
    let translation_settings = TranslationSettings {
        enabled: translation_enabled,
        shortcut: translation_shortcut,
        direction: translation_direction,
        provider: translation_provider,
        custom_base_url: translation_custom_base_url,
        models: translation_models,
        auto: translation_auto,
        recording: translation_recording,
        key_draft: translation_key_draft,
        key_saved: translation_key_saved,
        key_present: translation_key_present,
        error: translation_error,
        dirty: translation_dirty,
    };
    wechat_set_enabled(saved.wechat_enabled);
    let ai_enabled = signal(saved.ai_enabled);
    let notify_done = signal(saved.notify_done);
    let notify_question = signal(saved.notify_question);
    let notify_scheduled = signal(saved.notify_scheduled);
    let notify_error = signal(saved.notify_error);
    let ai_status = ai::start(ai_enabled);
    let ai_sessions = signal(Vec::<AgentSession>::new());
    effect(move || {
        let list = ai_status.snapshot.get().sessions;
        ai_sessions.set(list.into_iter().take(4).collect());
    });
    let known_sound_keys = signal(Vec::<String>::new());
    let sound_ready = signal(false);
    effect(move || {
        let snapshot = ai_status.snapshot.get();
        let current: Vec<String> = snapshot.events.iter().map(|event| event.key.clone()).collect();
        if !sound_ready.get_untracked() {
            sound_ready.set(true);
            known_sound_keys.set(current);
            return;
        }
        let previous = known_sound_keys.get_untracked();
        let watermark = ai_status.watermark.get_untracked();
        let kinds = [
            notify_done.get_untracked(),
            notify_question.get_untracked(),
            notify_scheduled.get_untracked(),
            notify_error.get_untracked(),
        ];
        let fresh: Vec<&str> = snapshot
            .events
            .iter()
            .filter(|event| !previous.contains(&event.key) && event.at > watermark)
            .filter(|event| match event.kind {
                "done" => kinds[0],
                "question" => kinds[1],
                "scheduled" => kinds[2],
                "error" => kinds[3],
                _ => false,
            })
            .map(|event| event.kind)
            .collect();
        known_sound_keys.set(current);
        if fresh.is_empty() || !sound_enabled.get_untracked() {
            return;
        }
        if fresh.contains(&"error") {
            sound::play("error");
        } else if fresh.contains(&"question") {
            sound::play("question");
        } else {
            sound::play("complete");
        }
    });

    let ai_state = AiState {
        enabled: ai_enabled,
        snapshot: ai_status.snapshot,
        sessions: ai_sessions,
        watermark: ai_status.watermark,
        kinds: [notify_done, notify_question, notify_scheduled, notify_error],
    };
    let settings_state = SettingsState {
        detached: signal(saved.detached_settings),
        auto_tuck: signal(saved.auto_tuck),
        auto_error_reports: signal(saved.auto_error_reports),
        dark,
        clipboard_enabled,
        capture_images,
        max_items,
        ai: ai_state,
        wechat_enabled,
        qq_enabled,
        mail,
        sound_enabled,
        lyrics: LyricsSettingsState { folder: lyrics_folder, online: lyrics_online, chinese: lyrics_chinese },
        music_sources,
        translation: translation_settings,
        launcher: launcher_settings,
        screenshot: screenshot_state,
        shelf_show_count,
        shelf,
        update,
    };
    if !saved.locale.is_empty() {
        if let Some(locale) = nsh_core::platform::Locale::parse(&saved.locale) {
            nsh_core::i18n::set_locale(Some(locale));
        }
    }
    let history = ClipboardHistory::start(clipboard_enabled, capture_images, max_items);
    let items = history.items;
    let visible = signal(Vec::<ClipItem>::new());
    effect(move || {
        let needle = query.get().to_lowercase();
        let list = items.get();
        let filtered: Vec<ClipItem> = list
            .into_iter()
            .filter(|item| {
                needle.is_empty()
                    || item.text.to_lowercase().contains(&needle)
                    || (item.kind == ClipKind::Image && "image 图片".contains(&needle))
            })
            .collect();
        visible.set(filtered);
    });


    let batteries = signal(Vec::<PeripheralBatteryDevice>::new());
    let read_batteries = Rc::new(move || {
        spawn(async move {
            batteries.set(battery::read_batteries());
        });
    });
    read_batteries();
    let poll_batteries = read_batteries.clone();
    set_interval(Duration::from_secs(60), move || poll_batteries());

    let wechat = signal(wechat_status());
    let read_wechat = Rc::new(move || wechat.set(wechat_status()));
    read_wechat();
    let poll_wechat = read_wechat.clone();
    set_interval(Duration::from_secs(1), move || poll_wechat());

    let media_state = signal(Option::<MediaState>::None);
    media::set_source_order(saved.music_sources.clone());
    effect(move || media::set_source_order(music_sources.get()));
    let read_media = Rc::new(move || {
        let order = music_sources.get_untracked();
        spawn(async move {
            if let Ok(next) = media::state() {
                let mut sources = order;
                if media::remember_sources(&mut sources, &next.sessions) {
                    music_sources.set(sources);
                    save_settings(settings_state);
                }
                media_state.set(Some(next));
            }
        });
    });
    read_media();
    let poll_media = read_media.clone();
    set_interval(Duration::from_millis(1500), move || poll_media());
    let lyrics = lyrics_ui::start(media_state, lyrics_folder, lyrics_online, lyrics_chinese);

    translation::hotkey::start(&saved.translation_shortcut, saved.translation_enabled);
    let page = signal(IslandPage::Clipboard);

    #[cfg(feature = "embedded")]
    {
        let paths: Vec<String> = std::env::args()
            .skip(1)
            .filter(|arg| std::path::Path::new(arg).is_absolute())
            .collect();
        if !paths.is_empty() {
            file_shelf_ui::add_dropped(shelf, paths);
            page.set(IslandPage::Shelf);
            window::set_expanded(expanded, true);
        }
    }
    let translation_active = signal(false);
    let translation = translation_ui::start(translation_settings, translation_active);
    launcher::hotkey::start(&saved.launcher_shortcut, saved.launcher_enabled);
    launcher::ensure_index(saved.launcher_search_apps, saved.launcher_search_files, &launcher::effective_folders(&saved.launcher_folder_mode, &saved.launcher_folders));
    let launcher = launcher_ui::start(launcher_settings);
    effect(move || {
        let _ = launcher_dirty.get();
        save_settings(settings_state);
    });
    effect(move || translation_active.set(translation.open.get() || page.get() == IslandPage::Translation));
    effect(move || {
        if page.get() == IslandPage::Translation && !translation_settings.enabled.get() {
            page.set(IslandPage::Clipboard);
        }
    });
    effect(move || {
        let _ = translation_dirty.get();
        save_settings(settings_state);
    });
    effect(move || {
        let _ = mail.dirty.get();
        save_settings(settings_state);
    });
    window::configure(expanded);
    window::install_tray(expanded);
    window::install_shortcut(expanded);
    #[cfg(feature = "embedded")]
    {
        embedded::start(expanded, settings_open, preview);
        effect(move || {
            let enabled = settings_state.auto_tuck.get();
            let settings = settings_open.get();
            let hovering = preview.get();
            embedded::set_idle_tuck_allowed(enabled && !settings && !hovering);
        });
    }
    effect(move || {
        if settings_open.get() && !settings_state.detached.get() {
            preview.set(false);
            if !expanded.get_untracked() {
                window::set_expanded(expanded, true);
            }
        }
    });
    effect(move || {
        if !expanded.get() {
            preview.set(false);
            if !settings_state.detached.get_untracked() {
                settings_open.set(false);
            }
        }
    });

    effect(move || {
        if page.get() == IslandPage::Shelf {
            file_shelf_ui::refresh(shelf);
        }
    });

    #[cfg(feature = "embedded")]
    {
        let shelf_state = shelf;
        let expanded_signal = expanded;
        let page_signal = page;
        spawn(async move {
            loop {
                timer(Duration::from_millis(80)).await;
                if let Some(result) = take_pick_result() {
                    match result {
                        Ok(paths) => file_shelf_ui::add_dropped(shelf_state, paths),
                        Err(error) => shelf_state.error.set(error),
                    }
                }
                if let Some(result) = take_drag_result() {
                    file_shelf_ui::drag_finished(shelf_state, result);
                }
                let paths = take_dropped_files();
                if paths.is_empty() {
                    continue;
                }
                file_shelf_ui::add_dropped(shelf_state, paths);
                preview.set(false);
                page_signal.set(IslandPage::Shelf);
                shelf_state.dropping.set(true);
                if !expanded_signal.get_untracked() {
                    window::set_expanded(expanded_signal, true);
                }
                timer(Duration::from_millis(700)).await;
                shelf_state.dropping.set(false);
            }
        });
    }

    let lock_open = move |target: Option<IslandPage>| {
        if let Some(target) = target {
            page.set(target);
        }
        preview.set(false);
        if !expanded.get_untracked() {
            window::set_expanded(expanded, true);
        }
    };
    let capsule = move || {
        collapsed_island(lock_open, shelf, shelf_show_count, items, dark, ai_state, media_state, lyrics)
    };

    view()
        .flex_1()
        .items_center()
        .justify_center()
        .on_mouse_enter(move |_: &MouseEvent| {
            let ticket = hover_ticket.get_untracked() + 1;
            hover_ticket.set(ticket);
            if !expanded.get_untracked() {
                set_timeout(Duration::from_millis(220), move || {
                    if hover_ticket.get_untracked() == ticket && !expanded.get_untracked() {
                        preview.set(true);
                        window::set_expanded(expanded, true);
                    }
                });
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            let ticket = hover_ticket.get_untracked() + 1;
            hover_ticket.set(ticket);
            #[cfg(not(feature = "embedded"))]
            if preview.get_untracked() {
                set_timeout(Duration::from_millis(250), move || {
                    if hover_ticket.get_untracked() == ticket && preview.get_untracked() {
                        window::set_expanded(expanded, false);
                    }
                });
            }
        })
        .on_key_down(move |event: &KeyEvent| {
            #[cfg(not(feature = "embedded"))]
            if event.key == "Escape" && expanded.get_untracked() {
                window::set_expanded(expanded, false);
            }
            #[cfg(feature = "embedded")]
            let _ = event;
        })
        .child(when(expanded, move || {
            expanded_island(expanded, preview, capsule, lock_open, settings_open, settings_state, settings_page, page, shelf, query, items, visible, dark, ai_state, media_state, lyrics, translation, translation_settings, launcher, launcher_settings, batteries, read_batteries.clone(), wechat, wechat_enabled, qq, qq_enabled)
        }))
        .child(when(move || !expanded.get(), capsule))
        .child(settings_window(settings_open, settings_state, items, media_state, settings_page))
        .child(translation_ui::translation_window(translation, translation_settings, settings_open, dark))
        .child(when(move || launcher.open.get(), move || launcher_ui::launcher_window(launcher, launcher_settings, dark)))
}

fn collapsed_island(
    lock_open: impl Fn(Option<IslandPage>) + Copy + 'static,
    shelf: file_shelf_ui::ShelfState,
    shelf_show_count: Signal<bool>,
    items: Signal<Vec<ClipItem>>,
    dark: Signal<bool>,
    ai: AiState,
    media_state: Signal<Option<MediaState>>,
    lyrics: LyricsState,
) -> impl IntoElement {
    let pulse_color = move || {
        if !ai.enabled.get() {
            return theme::PULSE;
        }
        ai_state_color(palette(dark.get()), ai.snapshot.get().state())
    };
    view()
        .relative()
        .w(px(theme::COLLAPSED_WIDTH))
        .h(px(theme::COLLAPSED_HEIGHT))
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .rounded(px(theme::COLLAPSED_RADIUS))
        .overflow_hidden()
        .bg(move || palette(dark.get()).bg)
        .bg_linear_to_b()
        .gradient_from(theme::COLLAPSED_TOP)
        .gradient_to(theme::COLLAPSED_BOTTOM)
        .shadow(theme::collapsed_shadow(false))
        .cursor_pointer()
        .text_color(move || palette(dark.get()).fg)
        // The leading 8px strip drags the window; the rest of the bar opens it.
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(8.0))
                .h(px(theme::COLLAPSED_HEIGHT))
                .window_drag(true),
        )
        // The pulse dot: the agent's state color, lit as the Tauri dot is.
        .child(
            view()
                .ml(px(theme::COLLAPSED_PADDING_X))
                .w(px(9.0))
                .h(px(9.0))
                .flex_shrink(0.0)
                .rounded(px(4.5))
                .bg(pulse_color)
                .shadow(theme::soft_glow(theme::PULSE_GLOW, 14.0)),
        )
        .child(when(
            move || ai.enabled.get() && ai.snapshot.get().state().is_some(),
            move || {
                text(move || ai_inline_label(ai))
                    .ml(px(theme::SPACE_MD))
                    .flex_shrink(0.0)
                    .text_size(px(theme::HINT_SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || ai_state_color(palette(dark.get()), ai.snapshot.get().state()))
            },
        ))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .child(lyrics_ui::collapsed(lyrics, media_state, dark))
                .on_press(move || {
                    let target = media_state.get_untracked().and_then(|media| media.title).map(|_| IslandPage::Music);
                    lock_open(target);
                }),
        )
        .child(when(move || ai_unseen(ai) > 0, move || {
            widgets::count_badge(
                move || ai_unseen(ai).to_string(),
                theme::ISLAND_BG,
                theme::WARNING,
            )
            .ml(px(theme::SPACE_SM))
            .on_press(move || open_cindy(ai))
        }))
        .child(when(
            move || shelf_show_count.get() && !shelf.items.get().is_empty(),
            move || {
                view()
                    .ml(px(theme::SPACE_SM))
                    .h(px(22.0))
                    .px(px(7.0))
                    .flex_shrink(0.0)
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .rounded(px(11.0))
                    .bg(theme::WHITE_A08)
                    .text_color(theme::TEXT_2)
                    .on_press(move || lock_open(Some(IslandPage::Shelf)))
                    .child(widgets::icon(icons::INBOX, 13.0))
                    .child(
                        text(move || shelf.items.get().len().to_string())
                            .text_size(px(theme::HINT_SIZE))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
            },
        ))
        .child(
            text(move || t!("island.count", count = items.get().len()))
                .ml(px(theme::SPACE_MD))
                .flex_shrink(0.0)
                .text_size(px(theme::LABEL_SIZE))
                .text_color(move || palette(dark.get()).faint),
        )
        .child(
            view()
                .mr(px(theme::COLLAPSED_PADDING_X))
                .flex_shrink(0.0)
                .text_color(theme::TEXT_3)
                .child(widgets::icon(icons::CHEVRON_UP, 14.0)),
        )
        .on_press(move || lock_open(None))
}
enum CopyTarget {
    Text(String),
    Image(String),
    None,
}

fn copy_target(item: &ClipItem) -> CopyTarget {
    match item.kind {
        ClipKind::Text => CopyTarget::Text(item.text.clone()),
        ClipKind::Image => item
            .image_url
            .clone()
            .map_or(CopyTarget::None, CopyTarget::Image),
    }
}

fn expanded_island<H: IntoElement>(
    expanded: Signal<bool>,
    preview: Signal<bool>,
    capsule: impl Fn() -> H + 'static,
    lock_open: impl Fn(Option<IslandPage>) + Copy + 'static,
    settings_open: Signal<bool>,
    settings_state: SettingsState,
    settings_page: Signal<SettingsPage>,
    page: Signal<IslandPage>,
    shelf: file_shelf_ui::ShelfState,
    query: Signal<String>,
    items: Signal<Vec<ClipItem>>,
    visible: Signal<Vec<ClipItem>>,
    dark: Signal<bool>,
    ai: AiState,
    media_state: Signal<Option<MediaState>>,
    lyrics: LyricsState,
    translation: TranslationState,
    translation_settings: TranslationSettings,
    launcher: LauncherState,
    launcher_settings: LauncherSettingsState,
    batteries: Signal<Vec<PeripheralBatteryDevice>>,
    read_batteries: Rc<dyn Fn()>,
    wechat: Signal<(bool, Option<u64>)>,
    wechat_enabled: Signal<bool>,
    qq: qq_ui::QqState,
    qq_enabled: Signal<bool>,
) -> impl IntoElement {
    let inline_settings = move || settings_open.get() && !settings_state.detached.get();
    view()
        .w(px(theme::EXPANDED_WIDTH))
        .h(px(theme::EXPANDED_HEIGHT))
        .min_w(px(0.0))
        .flex_col()
        .rounded(px(theme::EXPANDED_RADIUS))
        .overflow_hidden()
        .bg(move || palette(dark.get()).bg)
        .bg_linear_to_b()
        .gradient_from(theme::CARD_TOP)
        .gradient_to(Color::TRANSPARENT)
        .shadow(theme::card_shadow())
        .child(when(preview, move || view().w_full().items_center().justify_center().child(capsule())))
        .child(when(move || !preview.get(), move || {
            expanded_header(
                expanded,
                settings_open,
                settings_state.detached,
                page,
                launcher,
                launcher_settings,
                dark,
                ai,
            )
        }))
        .child(
            // Fixed page area: the card is 420 tall and the header takes its
            // share. `min_h(0)` is what keeps it at the leftover height — a flex
            // child's default `min-height: auto` grows to its content and pushes
            // the page out of the card. Each page brings its own scroll view,
            // like Tauri's pages; the area itself does not scroll.
            view()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .mb(px(theme::ISLAND_PADDING_X))
                .relative()
                .flex_col()
                .rounded(px(theme::PANEL_RADIUS))
                .overflow_hidden()
                // Each page mounts faded and a few points low, then settles: the page switch
                // reads as a change of content rather than a hard cut (`IslandPages.tsx`).
                .child(when(move || !inline_settings() && page.get() == IslandPage::Clipboard, move || {
                    ui::motion::enter(
                        page_scroll(search_and_list(query, items, visible, dark)),
                        0.0,
                        4.0,
                        theme::PAGE_ENTER_MS,
                        0,
                    )
                }))
                .child(when(move || !inline_settings() && page.get() == IslandPage::Shelf, move || {
                    ui::motion::enter(page_scroll(file_shelf_ui::panel(shelf)), 0.0, 4.0, theme::PAGE_ENTER_MS, 0)
                }))
                .child(when(move || !inline_settings() && page.get() == IslandPage::Translation, move || {
                    ui::motion::enter(
                        page_scroll(translation_ui::island_panel(
                            translation,
                            translation_settings,
                            settings_open,
                        )),
                        0.0,
                        4.0,
                        theme::PAGE_ENTER_MS,
                        0,
                    )
                }))
                .child(when(move || !inline_settings() && page.get() == IslandPage::Music, move || {
                    ui::motion::enter(
                        page_scroll(music_page(media_state, dark, lyrics, settings_open)),
                        0.0,
                        4.0,
                        theme::PAGE_ENTER_MS,
                        0,
                    )
                }))
                .child(when(move || !inline_settings() && page.get() == IslandPage::Battery, move || {
                    ui::motion::enter(
                        page_scroll(battery_panel(batteries, read_batteries.clone())),
                        0.0,
                        4.0,
                        theme::PAGE_ENTER_MS,
                        0,
                    )
                }))
                .child(when(move || !inline_settings() && page.get() == IslandPage::Messages, move || {
                    ui::motion::enter(
                        page_scroll(messages_page(wechat, wechat_enabled, qq, qq_enabled, dark)),
                        0.0,
                        4.0,
                        theme::PAGE_ENTER_MS,
                        0,
                    )
                }))
                .child(when(inline_settings, move || {
                    settings_content(settings_open, settings_state, items, media_state, settings_page)
                }))
                .child(when(preview, move || {
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .on_press(move || lock_open(None))
                })),
        )
}

fn expanded_header(
    expanded: Signal<bool>,
    settings_open: Signal<bool>,
    detached: Signal<bool>,
    page: Signal<IslandPage>,
    launcher: LauncherState,
    launcher_settings: LauncherSettingsState,
    dark: Signal<bool>,
    ai: AiState,
) -> impl IntoElement {
    // One relative row: the title and page dots flow from the left, the action
    // cluster is pinned at `ISLAND_ACTIONS_INSET` so it cannot be pushed out by
    // whatever the title or a long page row happens to measure.
    view()
        .relative()
        .flex_row()
        .items_center()
        .w_full()
        .h(px(theme::HEADER_HEIGHT))
        .mt(px(18.0))
        .mb(px(theme::ISLAND_GAP))
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(8.0))
                .h(px(theme::HEADER_HEIGHT))
                .window_drag(true),
        )
        .child(
            view()
                .ml(px(theme::ISLAND_PADDING_X))
                .flex_row()
                .items_center()
                .gap(px(9.0))
                .flex_shrink(0.0)
                .child(
                    view()
                        .text_color(theme::ACCENT)
                        .child(widgets::icon(icons::CLIPBOARD, 15.0)),
                )
                .child(
                    text(move || t!("island.title"))
                        .text_size(px(theme::BRAND_SIZE))
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || palette(dark.get()).fg)
                        .truncate(),
                ),
        )
        .child(
            view()
                .ml(px(theme::SPACE_XL))
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_XS))
                .flex_shrink(0.0)
                .child(page_dot_button(page, settings_open, detached, IslandPage::Clipboard, theme::DOT_CLIPBOARD))
                .child(page_dot_button(page, settings_open, detached, IslandPage::Shelf, theme::DOT_SHELF))
                .child(page_dot_button(page, settings_open, detached, IslandPage::Translation, theme::DOT_TRANSLATION))
                .child(page_dot_button(page, settings_open, detached, IslandPage::Music, theme::DOT_MUSIC))
                .child(page_dot_button(page, settings_open, detached, IslandPage::Battery, theme::DOT_BATTERY))
                .child(page_dot_button(page, settings_open, detached, IslandPage::Messages, theme::DOT_MESSAGES)),
        )
        .child(
            view()
                .absolute()
                .left(px(theme::ISLAND_ACTIONS_INSET))
                .top(px(0.0))
                .w(px(theme::ISLAND_ACTIONS_WIDTH))
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(4.0))
                .child(when(move || ai_unseen(ai) > 0, move || {
                    widgets::count_badge(
                        move || ai_unseen(ai).to_string(),
                        theme::ISLAND_BG,
                        theme::WARNING,
                    )
                    .on_press(move || open_cindy(ai))
                }))
                .child(
                    widgets::icon_button(icons::SEARCH, 16.0, theme::TEXT_2)
                        .on_press(move || launcher_ui::open_now(launcher, launcher_settings)),
                )
                .child(when(move || settings_open.get(), move || {
                    widgets::icon_button(icons::X, 16.0, theme::TEXT_2)
                        .on_press(move || settings_open.set(false))
                }))
                .child(when(move || !settings_open.get(), move || {
                    widgets::icon_button(icons::SETTINGS, 16.0, theme::TEXT_2)
                        .on_press(move || settings_open.set(true))
                }))
                .child(
                    widgets::icon_button(icons::CHEVRON_UP, 16.0, theme::TEXT_2)
                        .on_press(move || window::set_expanded(expanded, false)),
                ),
        )
}

/// One page's own scroll view. The page area gives it a bounded height, so the
/// content scrolls inside the page instead of stretching the card.
fn page_scroll(content: impl IntoElement) -> impl IntoElement {
    scroll().w_full().h_full().child(content)
}

/// One page dot: the page's colour, lit while its page is the one showing.
fn page_dot_button(
    page: Signal<IslandPage>,
    settings_open: Signal<bool>,
    detached: Signal<bool>,
    target: IslandPage,
    color: Color,
) -> impl IntoElement {
    widgets::page_dot(color, page.get() == target && (!settings_open.get() || detached.get()))
        .on_press(move || {
            if !detached.get_untracked() {
                settings_open.set(false);
            }
            page.set(target);
        })
}

// Parked: the expanded card no longer stacks the AI status, and its placement is
// still being decided (the collapsed bar keeps showing the summary).
#[allow(dead_code)]
fn ai_panel(ai: AiState, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .w_full()
        .gap(px(3.0))
        .px(px(14.0))
        .pb(px(6.0))
        .child(ai_summary_row(ai, dark))
        .child(each(ai.sessions, |session| session.id.clone(), move |session, _| {
            ai_row(ai, session, dark)
        }))
}

// Parked: the expanded card no longer stacks the AI status, and its placement is
// still being decided (the collapsed bar keeps showing the summary).
#[allow(dead_code)]
fn ai_summary_row(ai: AiState, dark: Signal<bool>   ) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text(move || t!("island.ai"))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || ai_state_color(palette(dark.get()), ai.snapshot.get().state())),
        )
        .child(
            text(move || ai_counts(ai))
                .text_size(px(11.0))
                .text_color(move || palette(dark.get()).muted),
        )
        .child(view().flex_1())
        .child(
            text(move || t!("island.ai_focus"))
                .text_size(px(10.0))
                .text_color(move || palette(dark.get()).accent)
                .on_press(move || open_cindy(ai)),
        )
}

// Parked: the expanded card no longer stacks the AI status, and its placement is
// still being decided (the collapsed bar keeps showing the summary).
#[allow(dead_code)]
fn ai_row(ai: AiState, session: ReadSignal<AgentSession>, dark: Signal<bool>) -> impl IntoElement {
    let session = session.get();
    let state = session.state;
    let color = ai_state_color(palette(dark.get()), Some(state));
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .active(|style| style.bg(palette(dark.get()).row))
        .on_press(move || open_cindy(ai))
        .child(view().w(px(5.0)).h(px(5.0)).rounded(px(3.0)).bg(color))
        .child(
            text(ai_state_label(state))
                .text_size(px(9.0))
                .text_color(color),
        )
        .child(
            text(session.agent.clone())
                .text_size(px(10.0))
                .text_color(move || palette(dark.get()).faint),
        )
        .child(
            text(session.title.clone())
                .flex_1()
                .truncate()
                .text_size(px(11.0))
                .text_color(move || palette(dark.get()).fg),
        )
}

fn ai_state_color(palette: Palette, state: Option<AgentState>) -> Color {
    match state {
        Some(AgentState::Attention) => palette.warning,
        Some(AgentState::Running) => palette.running,
        Some(AgentState::Done) => palette.success,
        None => palette.faint,
    }
}

// Parked: the expanded card no longer stacks the AI status, and its placement is
// still being decided (the collapsed bar keeps showing the summary).
#[allow(dead_code)]
fn ai_state_label(state: AgentState) -> String {
    match state {
        AgentState::Attention => t!("island.ai_attention"),
        AgentState::Running => t!("island.ai_running"),
        AgentState::Done => t!("island.ai_done"),
    }
}

fn ai_inline_label(ai: AiState) -> String {
    let snapshot = ai.snapshot.get();
    match snapshot.state() {
        Some(AgentState::Attention) => {
            t!("island.ai_attention_count", count = snapshot.count(AgentState::Attention))
        }
        Some(AgentState::Running) => {
            t!("island.ai_running_count", count = snapshot.count(AgentState::Running))
        }
        Some(AgentState::Done) => t!("island.ai_done"),
        None => String::new(),
    }
}

// Parked: the expanded card no longer stacks the AI status, and its placement is
// still being decided (the collapsed bar keeps showing the summary).
#[allow(dead_code)]
fn ai_counts(ai: AiState) -> String {
    let snapshot = ai.snapshot.get();
    let mut parts = Vec::new();
    let running = snapshot.count(AgentState::Running);
    let attention = snapshot.count(AgentState::Attention);
    let done = snapshot.count(AgentState::Done);
    if running > 0 {
        parts.push(t!("island.ai_running_count", count = running));
    }
    if attention > 0 {
        parts.push(t!("island.ai_attention_count", count = attention));
    }
    if done > 0 {
        parts.push(t!("island.ai_done_count", count = done));
    }
    if parts.is_empty() {
        t!("island.ai_idle")
    } else {
        parts.join(" · ")
    }
}

fn ai_unseen(ai: AiState) -> usize {
    ai::unseen(
        &ai.snapshot.get(),
        ai.watermark.get(),
        [
            ai.kinds[0].get(),
            ai.kinds[1].get(),
            ai.kinds[2].get(),
            ai.kinds[3].get(),
        ],
    )
}

fn open_cindy(ai: AiState) {
    spawn(async move {
        if ai::focus_cindy() {
            ai::mark_seen(ai.snapshot, ai.watermark);
        }
    });
}

/// `PeripheralBatteryPanel.css`: a 14px heading with its count and a refresh disc, then one
/// 52px card per device — its kind's icon, its name and kind, and the level over a 4px bar.
fn battery_panel(
    batteries: Signal<Vec<PeripheralBatteryDevice>>,
    refresh: Rc<dyn Fn()>,
) -> impl IntoElement {
    let count = move || batteries.get().len();
    view()
        .w_full()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(theme::SPACE_MD))
        .pt(px(16.0))
        .pb(px(18.0))
        .child(
            view()
                .w_full()
                .flex_shrink(0.0)
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_MD))
                .px(px(4.0))
                .child(
                    view()
                        .flex_row()
                        .flex_shrink(0.0)
                        .items_center()
                        .gap(px(theme::SPACE_SM))
                        .min_w(px(0.0))
                        .child(
                            text(move || t!("island.battery_title"))
                                .text_size(px(14.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::TEXT_1),
                        )
                        .child(
                            text(move || {
                                if count() == 0 {
                                    t!("island.battery_reading").to_string()
                                } else {
                                    t!("island.battery_count", count = count()).to_string()
                                }
                            })
                            .text_size(px(11.0))
                            .text_color(theme::TEXT_3),
                        ),
                )
                .child(
                    view()
                        .w(px(28.0))
                        .h(px(28.0))
                        .flex_shrink(0.0)
                        .items_center()
                        .justify_center()
                        .rounded(px(14.0))
                        .text_color(theme::TEXT_2)
                        .hover(|s| s.bg(theme::WHITE_A08).text_color(theme::TEXT_1))
                        .on_press(move || refresh())
                        .child(crate::ui::widgets::icon(crate::ui::icons::REFRESH_CW, 15.0)),
                ),
        )
        .child(when(move || count() == 0, move || {
            // `.battery-empty`: the mark, a title and one line of why, centred in the page.
            view()
                .flex_1()
                .min_h(px(150.0))
                .w_full()
                .items_center()
                .justify_center()
                .flex_col()
                .gap(px(theme::SPACE_SM))
                .p(px(theme::SPACE_MD))
                .text_color(theme::TEXT_3)
                .child(crate::ui::widgets::icon(crate::ui::icons::BATTERY_MEDIUM, 22.0))
                .child(
                    text(move || t!("island.battery_empty_title"))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::TEXT_2),
                )
                .child(
                    text(move || t!("island.battery_empty_hint"))
                        .max_w(px(280.0))
                        .text_size(px(11.0))
                        .line_height(LineHeight::Multiple(1.5))
                        .text_color(theme::TEXT_3),
                )
        }))
        .child(when(move || count() > 0, move || {
            scroll().flex_1().min_h(px(0.0)).w_full().child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(6.0))
                    .px(px(2.0))
                    .child(each(batteries, |device| device.id.clone(), |device, _| {
                        battery_device(device)
                    })),
            )
        }))
}

/// `.battery-device`: 52px tall, white 4% with a white 6% inner edge, the level at the right.
fn battery_device(device: ReadSignal<PeripheralBatteryDevice>) -> impl IntoElement {
    let level = move || device.get().level;
    let tone = move || battery_tone(level());
    view()
        .w_full()
        .min_h(px(52.0))
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(12.0))
        .bg(theme::WHITE_A04)
        .border(px(1.0))
        .border_color(theme::WHITE_A06)
        .child(
            view()
                .w(px(34.0))
                .h(px(34.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(px(10.0))
                .bg(theme::WHITE_A08)
                .text_color(theme::TEXT_1)
                .child(crate::ui::widgets::icon(battery_kind_icon(device), 19.0)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap(px(1.0))
                .child(
                    text(move || device.get().name)
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::TEXT_1),
                )
                .child(
                    text(move || battery_kind_label(device.get().kind))
                        .truncate()
                        .text_size(px(10.0))
                        .text_color(theme::TEXT_3),
                ),
        )
        .child(
            view()
                .w(px(84.0))
                .flex_shrink(0.0)
                .flex_col()
                .items_end()
                .gap(px(4.0))
                .child(
                    text(move || format!("{}%", level()))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || battery_tone_color(tone())),
                )
                .child(
                    view()
                        .w_full()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .overflow_hidden()
                        .bg(theme::WHITE_A10)
                        .child(
                            view()
                                .h_full()
                                .rounded(px(2.0))
                                .w(move || px(84.0 * level() as f32 / 100.0))
                                .bg(move || battery_tone_color(tone())),
                        ),
                ),
        )
}

/// Tauri's `levelTone`: 15% and under is low, 40% and under medium, the rest the page's text.
fn battery_tone(level: u8) -> u8 {
    if level <= 15 {
        0
    } else if level <= 40 {
        1
    } else {
        2
    }
}

fn battery_tone_color(tone: u8) -> Color {
    match tone {
        0 => theme::BATTERY_LOW,
        1 => theme::BATTERY_MEDIUM_TONE,
        _ => theme::TEXT_1,
    }
}

fn battery_kind_icon(device: ReadSignal<PeripheralBatteryDevice>) -> &'static str {
    match device.get().kind {
        battery::PeripheralKind::Mouse => crate::ui::icons::MOUSE,
        battery::PeripheralKind::Keyboard => crate::ui::icons::KEYBOARD,
        battery::PeripheralKind::Headset => crate::ui::icons::HEADPHONES,
        battery::PeripheralKind::Receiver => crate::ui::icons::BLUETOOTH,
        battery::PeripheralKind::Other => crate::ui::icons::CPU,
    }
}

fn battery_kind_label(kind: battery::PeripheralKind) -> String {
    match kind {
        battery::PeripheralKind::Mouse => t!("island.battery_kind_mouse").to_string(),
        battery::PeripheralKind::Keyboard => t!("island.battery_kind_keyboard").to_string(),
        battery::PeripheralKind::Headset => t!("island.battery_kind_headset").to_string(),
        battery::PeripheralKind::Receiver => t!("island.battery_kind_receiver").to_string(),
        battery::PeripheralKind::Other => t!("island.battery_kind_other").to_string(),
    }
}

/// `.message-panel`: the sources one under the other, 2px in from the page's edges — the WeChat
/// reminders first, then QQ's notifications.
fn messages_page(
    wechat: Signal<(bool, Option<u64>)>,
    wechat_enabled: Signal<bool>,
    qq: qq_ui::QqState,
    qq_enabled: Signal<bool>,
    dark: Signal<bool>,
) -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(theme::SPACE_MD))
        .px(px(2.0))
        .pt(px(4.0))
        .child(wechat_panel(wechat, wechat_enabled, dark))
        .child(when(move || qq_enabled.get(), move || qq_ui::panel(qq, dark)))
}

/// WeChat's reminders: the same 46px header as the QQ panel over the text that says whether the
/// island is listening, and the way to open WeChat when it is.
fn wechat_panel(
    wechat: Signal<(bool, Option<u64>)>,
    enabled: Signal<bool>,
    dark: Signal<bool>,
) -> impl IntoElement {
    let listening = move || enabled.get() && wechat.get().0;
    view()
        .w_full()
        .flex_shrink(0.0)
        .flex_col()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_MD))
                .min_h(px(46.0))
                .pb(px(12.0))
                .border_b(px(1.0))
                .border_color(theme::WHITE_A09)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(theme::SPACE_SM))
                        .min_w(px(0.0))
                        .child(crate::ui::widgets::icon(crate::ui::icons::MESSAGE_CIRCLE, 15.0))
                        .child(
                            text(move || t!("island.wechat"))
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::TEXT_1),
                        ),
                )
                .child(
                    text(move || wechat_state_label(wechat, enabled))
                        .truncate()
                        .text_size(px(10.0))
                        .text_color(move || {
                            if listening() {
                                theme::SUCCESS
                            } else {
                                theme::TEXT_3
                            }
                        }),
                )
                .child(view().flex_1())
                .child(when(listening, move || {
                    message_action(move || t!("island.wechat_open"), wechat_request_focus)
                })),
        )
        .child(view().w(px(0.0)).h(px(0.0)).bg(move || palette(dark.get()).bg))
}

/// Whether the island is listening for WeChat reminders, as the panel's one line says.
fn wechat_state_label(wechat: Signal<(bool, Option<u64>)>, enabled: Signal<bool>) -> String {
    if !enabled.get() {
        return t!("island.wechat_disabled").to_string();
    }
    let (available, pending) = wechat.get();
    if available && pending.is_some() {
        t!("island.wechat_pending").to_string()
    } else if available {
        t!("island.wechat_listening").to_string()
    } else {
        t!("island.wechat_missing").to_string()
    }
}

/// `.message-action`: a 30px pill with a white-8% fill and a white-10% edge.
fn message_action(label: impl Fn() -> String + 'static, press: impl Fn() + 'static) -> impl IntoElement {
    view()
        .h(px(30.0))
        .flex_shrink(0.0)
        .px(px(12.0))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(theme::SPACE_SM))
        .rounded(px(15.0))
        .bg(theme::WHITE_A08)
        .border(px(1.0))
        .border_color(theme::WHITE_A10)
        .text_size(px(12.0))
        .text_color(theme::TEXT_1)
        .hover(|s| s.bg(theme::WHITE_A16).text_color(white()))
        .on_press(press)
        .child(text(label))
}

fn wechat_toggle_row(state: SettingsState   ) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text(move || t!("island.wechat"))
                .flex_1()
                .text_size(px(13.0))
                .text_color(move || palette(state.dark.get()).muted),
        )
        .child(pill(
            move || t!("island.on"),
            Rc::new(move || state.wechat_enabled.get()),
            move || {
                state.wechat_enabled.set(true);
                wechat_set_enabled(true);
                save_settings(state);
            },
            state.dark,
        ))
        .child(pill(
            move || t!("island.off"),
            Rc::new(move || !state.wechat_enabled.get()),
            move || {
                state.wechat_enabled.set(false);
                wechat_set_enabled(false);
                save_settings(state);
            },
            state.dark,
        ))
}

fn qq_toggle_row(state: SettingsState) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text(move || t!("island.qq_title"))
                .flex_1()
                .text_size(px(13.0))
                .text_color(move || palette(state.dark.get()).muted),
        )
        .child(pill(
            move || t!("island.on"),
            Rc::new(move || state.qq_enabled.get()),
            move || {
                state.qq_enabled.set(true);
                save_settings(state);
            },
            state.dark,
        ))
        .child(pill(
            move || t!("island.off"),
            Rc::new(move || !state.qq_enabled.get()),
            move || {
                state.qq_enabled.set(false);
                save_settings(state);
            },
            state.dark,
        ))
}
/// `.music-player`: the song's head, its lyrics when there are any, the progress and the
/// transport, 12px apart inside a 12px inset. The panel is the page, like Tauri's.
const MUSIC_INSET: f32 = 12.0;

/// The page's inner width: the card minus the inset on both sides. Tauri's progress bar spans it,
/// so the drag maths below work in these units.
const PROGRESS_WIDTH: f32 = theme::EXPANDED_WIDTH - MUSIC_INSET * 2.0;

fn music_page(
    media_state: Signal<Option<MediaState>>,
    dark: Signal<bool>,
    lyrics: LyricsState,
    settings_open: Signal<bool>,
) -> impl IntoElement {
    let available = move || media_state.get().as_ref().is_some_and(|media| media.available);
    let singing = move || !lyrics.lines.get().is_empty();
    view()
        .w_full()
        .min_w(px(0.0))
        .p(px(MUSIC_INSET))
        .flex_col()
        .gap(px(12.0))
        .child(when(available, move || music_head(media_state, dark, settings_open, singing)))
        .child(when(move || !available(), move || media_idle(media_state, dark)))
        .child(when(move || available() && singing(), move || lyrics_ui::panel(lyrics, media_state, dark)))
        .child(when(available, move || media_progress(media_state, dark)))
        .child(when(available, move || music_transport(media_state, dark)))
}

/// `.music-player__head`: the cover, the track over its artist and source, and the aside with the
/// equalizer and the way to the lyrics settings. With lyrics the cover and the type step down so
/// the words keep the room.
fn music_head(
    media_state: Signal<Option<MediaState>>,
    dark: Signal<bool>,
    settings_open: Signal<bool>,
    singing: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let track = move || media_state.get().and_then(|media| media.title).unwrap_or_default();
    let artist = move || {
        media_state
            .get()
            .and_then(|media| media.artist)
            .filter(|artist| !artist.is_empty())
            .unwrap_or_else(|| t!("island.media_unknown").to_string())
    };
    // `[album, source].filter(Boolean).join(" · ")`: where the song comes from, when it says.
    let source = move || {
        let Some(media) = media_state.get() else {
            return String::new();
        };
        let label = media
            .sessions
            .iter()
            .find(|session| Some(&session.id) == media.active_session_id.as_ref())
            .map(|session| session.label.clone())
            .or_else(|| media.source_app.clone())
            .unwrap_or_default();
        [media.album, Some(label)]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    };
    view()
        .flex_row()
        .w_full()
        .min_w(px(0.0))
        .items_center()
        .gap(move || px(if singing() { 12.0 } else { 16.0 }))
        .child(music_artwork(media_state, singing))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap(move || px(if singing() { 1.0 } else { 3.0 }))
                .child(
                    text(track)
                        .truncate()
                        .text_size(move || px(if singing() { 15.0 } else { 20.0 }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(LineHeight::Multiple(1.3))
                        .text_color(theme::TEXT_1),
                )
                .child(
                    text(artist)
                        .truncate()
                        .text_size(move || px(if singing() { 13.0 } else { 14.0 }))
                        .text_color(theme::TEXT_2),
                )
                .child(
                    text(source)
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(theme::TEXT_3),
                ),
        )
        .child(
            view()
                .flex_shrink(0.0)
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(music_equalizer(media_state, dark))
                .child(music_icon_button(crate::ui::icons::MIC, move || settings_open.set(true))),
        )
}

/// `.music-player__artwork`: 112px without lyrics, 52px with them, the cover or a quiet note.
fn music_artwork(
    media_state: Signal<Option<MediaState>>,
    singing: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let thumbnail = move || media_state.get().and_then(|media| media.thumbnail).unwrap_or_default();
    let playing = move || {
        media_state
            .get()
            .as_ref()
            .is_some_and(|media| media.playback_status == "playing")
    };
    let side = move || px(if singing() { 52.0 } else { 112.0 });
    view()
        .flex_shrink(0.0)
        .relative()
        .w(side)
        .h(side)
        .items_center()
        .justify_center()
        // `.music-player__glow`: a blurred copy of the cover as its own light.
        .child(when(move || !thumbnail().is_empty(), move || {
            view()
                .absolute()
                .top(percentage(8.0))
                .left(percentage(4.0))
                .w(percentage(92.0))
                .h(percentage(98.0))
                .overflow_hidden()
                .rounded_full()
                .blur(px(22.0))
                .saturate(1.6)
                .opacity(move || if playing() { 0.55_f32 } else { 0.3_f32 })
                .child(image(thumbnail).w_full().h_full().object_fit(ResizeMode::Cover))
        }))
        .child(
            view()
                .relative()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .rounded(move || px(if singing() { theme::CORNER_XL } else { theme::CORNER_2XL }))
                .bg(theme::ARTWORK_BG)
                .shadow(theme::artwork_shadow())
                .text_color(theme::TEXT_3)
                // Paused, the cover settles back a little, as in Apple Music.
                .scale(move || if playing() { 1.0_f32 } else { 0.94_f32 })
                .transition_transform()
                .duration(360.0)
                .child(when(move || !thumbnail().is_empty(), move || {
                    image(thumbnail).w_full().h_full()
                }))
                .child(when(move || thumbnail().is_empty(), move || {
                    crate::ui::widgets::icon(crate::ui::icons::MUSIC, 24.0)
                })),
        )
}

/// `.music-equalizer`: four 3px bars in the song's tint, taller while it plays.
fn music_equalizer(media_state: Signal<Option<MediaState>>, dark: Signal<bool>) -> impl IntoElement {
    let playing = move || media_state.get().as_ref().is_some_and(|media| media.playback_status == "playing");
    let peak = move || media_state.get().as_ref().map_or(0.0, |media| media.audio_peak);
    view()
        .w(px(18.0))
        .h(px(14.0))
        .flex_shrink(0.0)
        .flex_row()
        .items_end()
        .justify_between()
        .child(equalizer_bar(media_state, dark, 0.30, 0.55))
        .child(equalizer_bar(media_state, dark, 0.85, 0.95))
        .child(equalizer_bar(media_state, dark, 0.50, 0.75))
        .child(equalizer_bar(media_state, dark, 0.95, 1.00))
        .opacity(move || if playing() { 1.0_f32 } else { 0.7_f32 })
        .child(view().w(px(0.0)).h(px(0.0)).opacity(move || {
            let _ = peak();
            1.0_f32
        }))
}

/// One equalizer bar: `rest` of the 14px height when stopped, `loud` × the audio peak while playing.
fn equalizer_bar(
    media_state: Signal<Option<MediaState>>,
    dark: Signal<bool>,
    rest: f32,
    loud: f32,
) -> impl IntoElement {
    view()
        .w(px(3.0))
        .rounded(px(2.0))
        .h(move || {
            let media = media_state.get();
            let height = match media.as_ref() {
                Some(media) if media.playback_status == "playing" => {
                    (0.35 + media.audio_peak * 2.2).clamp(0.35, 1.0) * loud
                }
                _ => rest,
            };
            px((14.0 * height).max(2.0))
        })
        .bg(move || media_color(media_state, dark))
}

/// `.music-icon-button`: 28px, no fill until the pointer is on it.
fn music_icon_button(markup: &'static str, press: impl Fn() + 'static) -> impl IntoElement {
    view()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .text_color(theme::TEXT_3)
        .hover(|s| s.bg(theme::WHITE_A10).text_color(theme::TEXT_1))
        .on_press(press)
        .child(crate::ui::widgets::icon(markup, 16.0))
}

/// `.music-player__controls`: previous, play and next at 28px apart with the play button larger,
/// and the island's own shuffle, repeat and volume out at the two ends.
fn music_transport(media_state: Signal<Option<MediaState>>, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_row()
        .w_full()
        .items_center()
        .gap(px(8.0))
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(media_shuffle(media_state, dark))
                .child(media_repeat(media_state, dark)),
        )
        .child(
            view()
                .flex_row()
                .flex_shrink(0.0)
                .items_center()
                .gap(px(28.0))
                .child(music_control_button(media_state, dark, 40.0, crate::ui::icons::SKIP_BACK, 22.0, media::previous, true))
                .child(music_play_button(media_state, dark))
                .child(music_control_button(media_state, dark, 40.0, crate::ui::icons::SKIP_FORWARD, 22.0, media::next, false)),
        )
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(4.0))
                .child(media_volume_control(crate::ui::icons::MINUS, -0.1, media_state, dark))
                .child(
                    text(move || {
                        let volume = media_state.get().as_ref().map_or(0.0, |media| media.volume);
                        format!("{:.0}%", volume * 100.0)
                    })
                    .text_size(px(11.0))
                    .text_color(theme::TEXT_3),
                )
                .child(media_volume_control(crate::ui::icons::PLUS, 0.1, media_state, dark)),
        )
}

/// `.music-control-button`: a plain glyph in a disc that fills on hover, dimmed when the player
/// cannot go that way.
fn music_control_button(
    media_state: Signal<Option<MediaState>>,
    _dark: Signal<bool>,
    size: f32,
    markup: &'static str,
    icon: f32,
    command: fn() -> Result<MediaState, String>,
    previous: bool,
) -> impl IntoElement {
    let dim = move || {
        media_state.get().is_some_and(|media| {
            media.available && if previous { !media.can_previous } else { !media.can_next }
        })
    };
    let blocked = dim;
    view()
        .w(px(size))
        .h(px(size))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(size / 2.0))
        .text_color(theme::TEXT_1)
        .opacity(move || if dim() { 0.3_f32 } else { 1.0_f32 })
        .hover(|s| s.bg(theme::WHITE_A08))
        .on_press(move || {
            if blocked() {
                return;
            }
            spawn(async move {
                if let Ok(next) = command() {
                    media_state.set(Some(next));
                }
            });
        })
        .child(crate::ui::widgets::icon(markup, icon))
}

/// `.music-control-button--primary`: the 48px play/pause.
fn music_play_button(media_state: Signal<Option<MediaState>>, _dark: Signal<bool>) -> impl IntoElement {
    let playing = move || media_state.get().as_ref().is_some_and(|media| media.playback_status == "playing");
    view()
        .w(px(48.0))
        .h(px(48.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(24.0))
        .text_color(theme::TEXT_1)
        .hover(|s| s.bg(theme::WHITE_A08))
        .on_press(move || {
            spawn(async move {
                if let Ok(next) = media::play_pause() {
                    media_state.set(Some(next));
                }
            });
        })
        .child(
            crate::ui::widgets::icon(
                if playing() { crate::ui::icons::PAUSE } else { crate::ui::icons::PLAY },
                26.0,
            ),
        )
}

/// `.music-idle`: a still record beside two lines and one quiet button, centred as one group.
fn media_idle(media_state: Signal<Option<MediaState>>, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_row()
        .w_full()
        .items_center()
        .justify_center()
        .gap(px(24.0))
        .px(px(12.0))
        .child(
            view()
                .flex_shrink(0.0)
                .w(px(92.0))
                .h(px(92.0))
                .rounded(px(46.0))
                .bg(theme::WHITE_A06)
                .border(px(1.0))
                .border_color(theme::WHITE_A08)
                .items_center()
                .justify_center()
                .child(
                    view()
                        .w(px(30.0))
                        .h(px(30.0))
                        .rounded(px(15.0))
                        .bg(theme::ARTWORK_BG)
                        .items_center()
                        .justify_center()
                        .child(view().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(theme::WHITE_A16)),
                ),
        )
        .child(
            view()
                .min_w(px(0.0))
                .max_w(px(280.0))
                .flex_col()
                .items_start()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.media_idle"))
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(LineHeight::Multiple(1.3))
                        .text_color(theme::TEXT_1),
                )
                .child(
                    text(move || t!("island.media_idle_hint"))
                        .text_size(px(12.0))
                        .line_height(LineHeight::Multiple(1.5))
                        .text_color(theme::TEXT_3),
                )
                .child(
                    view()
                        .mt(px(6.0))
                        .h(px(28.0))
                        .px(px(12.0))
                        .rounded(px(14.0))
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .bg(theme::WHITE_A06)
                        .text_color(theme::TEXT_2)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .hover(|s| s.bg(theme::WHITE_A10).text_color(theme::TEXT_1))
                        .on_press(move || {
                            spawn(async move {
                                if let Ok(next) = media::play_pause() {
                                    media_state.set(Some(next));
                                }
                            });
                        })
                        .child(crate::ui::widgets::icon(crate::ui::icons::PLAY, 13.0))
                        .child(text(move || t!("island.media_resume"))),
                ),
        )
        .child(view().flex_shrink(0.0).w(px(0.0)).h(px(1.0)).bg(move || palette(dark.get()).bg))
}

#[derive(Clone, Copy, PartialEq)]
struct DragSeek {
    start_x: f32,
    current_x: f32,
}

fn unix_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

fn media_position(media: &MediaState, drag: Option<DragSeek>, now: i64) -> i64 {
    let duration = media.duration_ms.max(0);
    if duration == 0 {
        return 0;
    }
    if let Some(drag) = drag {
        return ((drag.current_x.clamp(0.0, PROGRESS_WIDTH) / PROGRESS_WIDTH) as f64 * duration as f64).round() as i64;
    }
    let moved = if media.playback_status == "playing" { (now - media.updated_at).max(0) } else { 0 };
    media.position_ms.saturating_add(moved).clamp(0, duration)
}

fn media_fraction(media: &MediaState, drag: Option<DragSeek>, now: i64) -> f32 {
    if media.duration_ms <= 0 {
        0.0
    } else {
        (media_position(media, drag, now) as f32 / media.duration_ms as f32).clamp(0.0, 1.0)
    }
}

fn seek_progress(media_state: Signal<Option<MediaState>>, x: f32) {
    let Some(media) = media_state.get_untracked() else {
        return;
    };
    if !media.can_seek || media.duration_ms <= 0 {
        return;
    }
    let duration = media.duration_ms;
    let target = ((x.clamp(0.0, PROGRESS_WIDTH) / PROGRESS_WIDTH) as f64 * duration as f64).round() as i64;
    let target = target.clamp(0, duration);
    spawn(async move {
        if let Ok(next) = media::seek(target) {
            media_state.set(Some(next));
        }
    });
}

fn media_time(ms: i64) -> String {
    let total = (ms.max(0) / 1000) as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

fn media_color(media_state: Signal<Option<MediaState>>, dark: Signal<bool>) -> Color {
    media_state
        .get_untracked()
        .and_then(|media| media.tint)
        .and_then(|tint| u32::from_str_radix(tint.trim_start_matches('#'), 16).ok())
        .map(|value| rgb(value).into())
        .unwrap_or_else(|| palette(dark.get_untracked()).accent)
}

fn media_progress(
    media_state: Signal<Option<MediaState>>,
    _dark: Signal<bool>,
) -> impl IntoElement {
    let drag = signal(None::<DragSeek>);
    let now = signal(unix_millis());
    set_interval(Duration::from_millis(500), move || now.set(unix_millis()));
    let seekable = move || media_state.get().is_some_and(|media| media.can_seek && media.duration_ms > 0);
    let fraction = move || {
        media_state
            .get()
            .as_ref()
            .map_or(0.0, |media| media_fraction(media, drag.get(), now.get()))
    };
    view()
        .w_full()
        .flex_shrink(0.0)
        .flex_col()
        .gap(px(7.0))
        .text_size(px(11.0))
        .text_color(theme::TEXT_3)
        .child(
            // A taller strip than the 4px bar, so the pointer has something to aim at.
            view()
                .w_full()
                .h(px(16.0))
                .items_center()
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(theme::WHITE_A12)
                        .child(
                            view()
                                .absolute()
                                .top(px(0.0))
                                .left(px(0.0))
                                .h(px(4.0))
                                .rounded(px(2.0))
                                .bg(theme::TEXT_2)
                                .w(move || px(fraction() * PROGRESS_WIDTH)),
                        )
                        .child(
                            view()
                                .absolute()
                                .top(px(-3.0))
                                .left(move || px(fraction() * PROGRESS_WIDTH - 5.0))
                                .w(px(10.0))
                                .h(px(10.0))
                                .rounded(px(5.0))
                                .bg(theme::TEXT_1)
                                .opacity(move || if drag.get().is_some() { 1.0_f32 } else { 0.0_f32 }),
                        ),
                )
                .on_press_down(move |event: &nsh_core::PressEvent| {
                    if !seekable() {
                        return;
                    }
                    let x = event.position.x.0.clamp(0.0, PROGRESS_WIDTH);
                    drag.set(Some(DragSeek { start_x: x, current_x: x }));
                })
                .on_mouse_move(move |event: &nsh_core::MouseEvent| {
                    let Some(mut current) = drag.get_untracked() else {
                        return;
                    };
                    if event.pressed_button.is_none() {
                        return;
                    }
                    current.current_x = event.position.x.0.clamp(0.0, PROGRESS_WIDTH);
                    drag.set(Some(current));
                })
                .on_mouse_up(move |event: &nsh_core::MouseEvent| {
                    let Some(mut current) = drag.get_untracked() else {
                        return;
                    };
                    current.current_x = event.position.x.0.clamp(0.0, PROGRESS_WIDTH);
                    drag.set(None);
                    seek_progress(media_state, current.current_x);
                })
                .on_pan_start(move |_event: &nsh_core::element::PanEvent| {
                    if drag.get_untracked().is_none() {
                        drag.set(Some(DragSeek { start_x: 0.0, current_x: 0.0 }));
                    }
                })
                .on_pan_end(move |event: &nsh_core::element::PanEvent| {
                    let Some(current) = drag.get_untracked() else {
                        return;
                    };
                    drag.set(None);
                    if event.cancelled {
                        return;
                    }
                    seek_progress(media_state, current.start_x + event.translation.x.0);
                }),
        )
        .child(
            // Elapsed on the left, what is left on the right, tabular in Tauri too.
            view()
                .w_full()
                .flex_row()
                .justify_between()
                .child(text(move || {
                    media_state
                        .get()
                        .as_ref()
                        .map(|media| media_time(media_position(media, drag.get(), now.get())))
                        .unwrap_or_else(|| media_time(0))
                }))
                .child(text(move || {
                    media_state
                        .get()
                        .as_ref()
                        .map(|media| {
                            let left = (media.duration_ms - media_position(media, drag.get(), now.get())).max(0);
                            format!("-{}", media_time(left))
                        })
                        .unwrap_or_else(|| "-0:00".to_string())
                })),
        )
}

fn media_shuffle(media_state: Signal<Option<MediaState>>, _dark: Signal<bool>) -> impl IntoElement {
    let active = move || {
        media_state
            .get()
            .as_ref()
            .is_some_and(|media| media.shuffle_active == Some(true))
    };
    view()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .text_color(move || if active() { theme::TEXT_1 } else { theme::TEXT_3 })
        .hover(|s| s.bg(theme::WHITE_A08).text_color(theme::TEXT_1))
        .on_press(move || {
            spawn(async move {
                if let Ok(next) = media::toggle_shuffle() {
                    media_state.set(Some(next));
                }
            });
        })
        .child(crate::ui::widgets::icon(crate::ui::icons::SHUFFLE, 14.0))
}

fn media_repeat(media_state: Signal<Option<MediaState>>, _dark: Signal<bool>) -> impl IntoElement {
    let active = move || {
        media_state
            .get()
            .as_ref()
            .is_some_and(|media| media.repeat_mode != "none" && media.repeat_mode != "unknown")
    };
    view()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .text_color(move || if active() { theme::TEXT_1 } else { theme::TEXT_3 })
        .hover(|s| s.bg(theme::WHITE_A08).text_color(theme::TEXT_1))
        .on_press(move || {
            spawn(async move {
                if let Ok(next) = media::cycle_repeat() {
                    media_state.set(Some(next));
                }
            });
        })
        .child(crate::ui::widgets::icon(crate::ui::icons::REPEAT, 14.0))
}

fn media_volume_control(
    markup: &'static str,
    delta: f32,
    media_state: Signal<Option<MediaState>>,
    _dark: Signal<bool>,
) -> impl IntoElement {
    view()
        .w(px(22.0))
        .h(px(22.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(11.0))
        .text_color(theme::TEXT_3)
        .hover(|s| s.bg(theme::WHITE_A08).text_color(theme::TEXT_1))
        .on_press(move || {
            let level = media_state
                .get_untracked()
                .as_ref()
                .map(|media| media.volume)
                .unwrap_or(0.5);
            spawn(async move {
                if let Ok(next) = media::set_volume((level + delta).clamp(0.0, 1.0)) {
                    media_state.set(Some(next));
                }
            });
        })
        .child(crate::ui::widgets::icon(markup, 13.0))
}

fn search_and_list(
    query: Signal<String>,
    items: Signal<Vec<ClipItem>>,
    visible: Signal<Vec<ClipItem>>,
    dark: Signal<bool>,
) -> impl IntoElement {
    // The page area outside already scrolls, so this section takes its natural
    // height; nesting a second scroll view inside it left the list with no
    // height to show.
    view()
        // Inside the page scroll the width is the card's, not the content's;
        // without this the longest preview widens every row past the card.
        .w(px(theme::EXPANDED_WIDTH))
        .min_w(px(0.0))
        .flex_col()
        .gap(px(theme::SPACE_LG))
        .pt(px(theme::PANEL_PADDING))
        .pr(px(4.0))
        .pb(px(18.0))
        // `.clipboard-search`: a 32px field, white 6% fill, focus ring soft.
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_MD))
                .h(px(32.0))
                .px(px(9.0))
                .rounded(px(theme::CORNER_SM))
                .bg(theme::WHITE_A06)
                .border(px(1.0))
                .border_color(Color::rgba(0, 0, 0, 0))
                .focus_within(|s| s.border_color(theme::FOCUS_RING_SOFT))
                .text_color(theme::TEXT_3)
                .child(
                    view()
                        .w(px(18.0))
                        .flex_shrink(0.0)
                        .items_center()
                        .justify_center()
                        .child(widgets::icon(icons::SEARCH, 15.0)),
                )
                .child(
                    input()
                        .flex_1()
                        .value(move || query.get())
                        .placeholder(move || t!("island.search"))
                        .placeholder_color(theme::TEXT_PLACEHOLDER)
                        .text_color(theme::TEXT_1)
                        .text_size(px(theme::BODY_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .on_focus(move || focus::set_input_focused(true))
                        .on_blur(move || focus::set_input_focused(false))
                        .on_change(move |text: &str| {
                            query.set(text.to_string());
                        }),
                )
                .child(when(move || !query.get().is_empty(), move || {
                    view()
                        .w(px(24.0))
                        .h(px(24.0))
                        .flex_shrink(0.0)
                        .items_center()
                        .justify_center()
                        .rounded(px(12.0))
                        .text_color(theme::TEXT_2)
                        .transition()
                        .duration(140.0)
                        .hover(|s| s.bg(theme::WHITE_A10).text_color(white()))
                        .on_press(move || query.set(String::new()))
                        .child(widgets::icon(icons::X, 14.0))
                })),
        )
        .child(
            view()
                .flex_col()
                .w_full()
                .min_w(px(0.0))
                .gap(px(theme::SPACE_SM))
                .pr(px(4.0))
                .child(when(
                    move || visible.get().is_empty() && !query.get().is_empty(),
                    move || no_results(dark),
                ))
                .child(when(move || items.get().is_empty(), move || empty_state(dark)))
                .child(each(visible, |item| item.id, move |item, _| {
                    history_row(item, items)
                })),
        )
}

/// One `.clipboard-item`: 44px tall, a 30px lead, a one-line preview, and the
/// actions that matter (a star when favorited, copy on hover), over a hairline.
fn history_row(item: ReadSignal<ClipItem>, items: Signal<Vec<ClipItem>>) -> impl IntoElement {
    let snapshot = item.get();
    let copy = snapshot.clone();
    let id = snapshot.id;
    let lead: AnyElement = if snapshot.kind == ClipKind::Image {
        match snapshot.image_url.clone() {
            Some(url) => view()
                .w(px(30.0))
                .h(px(30.0))
                .flex_shrink(0.0)
                .overflow_hidden()
                .rounded(px(theme::CORNER_XS))
                .bg(theme::WHITE_A04)
                .child(image(url).w(px(30.0)).h(px(30.0)).object_fit(ResizeMode::Cover))
                .into_element(),
            None => widgets::icon_chip(icons::IMAGE, 30.0, theme::TEXT_2, theme::WHITE_A04)
                .rounded(px(theme::CORNER_XS))
                .into_element(),
        }
    } else {
        view()
            .w(px(30.0))
            .h(px(30.0))
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .text_color(theme::TEXT_2)
            .child(widgets::icon(icons::CLIPBOARD, 14.0))
            .into_element()
    };
    view()
        .group()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_MD))
        .w_full()
        .min_w(px(0.0))
        .h(px(44.0))
        .px(px(theme::SPACE_MD))
        .border_b(px(1.0))
        .border_b_color(theme::WHITE_A08)
        .transition()
        .duration(150.0)
        .hover(|s| s.bg(theme::WHITE_A04))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_MD))
                .on_press(move || match copy_target(&copy) {
                    CopyTarget::Text(text) => {
                        let _ = set_clipboard(text);
                    }
                    CopyTarget::Image(url) => {
                        if !clipboard::write_image(&url) {
                            set_clipboard_image(url);
                        }
                    }
                    CopyTarget::None => {}
                })
                .child(lead)
                .child(
                    text(snapshot.text.chars().take(160).collect::<String>())
                        .truncate()
                        .text_size(px(theme::BODY_SIZE))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::TEXT_1),
                ),
        )
        // At rest a row shows only what it holds; copy appears on hover, as the
        // Tauri row does.
        .child(
            view()
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(px(13.0))
                .text_color(theme::TEXT_3)
                .opacity(0.0)
                .transition()
                .duration(150.0)
                .group_hover(|s| s.opacity(1.0))
                .hover(|s| s.bg(theme::WHITE_A16).text_color(white()))
                .on_press(move || match copy_target(&snapshot) {
                    CopyTarget::Text(text) => {
                        let _ = set_clipboard(text);
                    }
                    CopyTarget::Image(url) => {
                        if !clipboard::write_image(&url) {
                            set_clipboard_image(url);
                        }
                    }
                    CopyTarget::None => {}
                })
                .child(widgets::icon(icons::COPY, 14.0)),
        )
        .child(when(move || item.get().favorite, move || {
            view()
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(px(13.0))
                .text_color(theme::TEXT_1)
                .hover(|s| s.bg(theme::WHITE_A16))
                .on_press(move || clipboard::toggle_favorite(items, id))
                .child(widgets::icon(icons::STAR, 14.0))
        }))
        .child(when(move || !item.get().favorite, move || {
            view()
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(px(13.0))
                .text_color(theme::TEXT_3)
                .opacity(0.0)
                .transition()
                .duration(150.0)
                .group_hover(|s| s.opacity(1.0))
                .hover(|s| s.bg(theme::WHITE_A16).text_color(white()))
                .on_press(move || clipboard::toggle_favorite(items, id))
                .child(widgets::icon(icons::STAR, 14.0))
        }))
}
/// The pages of the settings window, in sidebar order (`categories.ts`); About last, on its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsPage {
    General,
    Appearance,
    Music,
    Translation,
    Clipboard,
    Screenshot,
    Launcher,
    Messages,
    Notifications,
    About,
}

impl SettingsPage {
    fn icon(self) -> &'static str {
        match self {
            SettingsPage::General => crate::ui::icons::SETTINGS,
            SettingsPage::Appearance => crate::ui::icons::SUN,
            SettingsPage::Music => crate::ui::icons::MUSIC,
            SettingsPage::Translation => crate::ui::icons::LANGUAGES,
            SettingsPage::Clipboard => crate::ui::icons::CLIPBOARD,
            SettingsPage::Screenshot => crate::ui::icons::IMAGE,
            SettingsPage::Launcher => crate::ui::icons::SEARCH,
            SettingsPage::Messages => crate::ui::icons::MESSAGE_CIRCLE,
            SettingsPage::Notifications => crate::ui::icons::BELL,
            SettingsPage::About => crate::ui::icons::INFO,
        }
    }

    fn label(self) -> String {
        match self {
            SettingsPage::General => t!("island.general"),
            SettingsPage::Appearance => t!("island.theme"),
            SettingsPage::Music => t!("island.music"),
            SettingsPage::Translation => t!("island.translation_title"),
            SettingsPage::Clipboard => t!("island.clipboard"),
            SettingsPage::Screenshot => t!("island.screenshot"),
            SettingsPage::Launcher => t!("island.launcher_title"),
            SettingsPage::Messages => t!("island.messages"),
            SettingsPage::Notifications => t!("island.ai"),
            SettingsPage::About => t!("island.update_title"),
        }
    }
}

fn settings_window(
    open: Signal<bool>,
    state: SettingsState,
    items: Signal<Vec<ClipItem>>,
    media_state: Signal<Option<MediaState>>,
    page: Signal<SettingsPage>,
) -> impl IntoElement {
    nsh_core::element::desktop::window()
        .id("settings")
        .kind(nsh_core::desktop::WindowKind::Normal)
        .title(t!("island.settings"))
        .default_size(size(px(520.0), px(820.0)))
        .open(move || open.get() && state.detached.get())
        .on_open_change(move |event| {
            if state.detached.get_untracked() {
                open.set(event.open);
            }
        })
        .content(move || settings_content(open, state, items, media_state, page))
}

fn settings_content(
    open: Signal<bool>,
    state: SettingsState,
    items: Signal<Vec<ClipItem>>,
    media_state: Signal<Option<MediaState>>,
    page: Signal<SettingsPage>,
) -> impl IntoElement {
    // `SettingsWindow.css`: a page list on the left, one page at a time on the right, the page
    // stopping at 600px so a row still reads as a label and its control.
    view()
        .flex_row()
        .w_full()
        .h_full()
        .min_h(px(0.0))
        .bg(move || palette(state.dark.get()).bg)
        .text_color(move || palette(state.dark.get()).fg)
        .child(settings_sidebar(state, page))
        .child(
            view().flex_1().min_w(px(0.0)).min_h(px(0.0)).child(
                scroll().flex_1().child(
                    view()
                        .flex_col()
                        .gap(px(theme::SPACE_LG * 2.0))
                        .pt(px(14.0))
                        .px(px(20.0))
                        .pb(px(20.0))
                        .max_w(px(theme::SETTINGS_PAGE_WIDTH))
                        .child(ui::motion::enter(
                            settings_page_body(open, state, items, media_state, page),
                            0.0,
                            4.0,
                            theme::PAGE_ENTER_MS,
                            0,
                        )),
                ),
            ),
        )
}

/// The one page `page` names. Each page keeps the section headings the island already used; this
/// only decides which sections belong together.
fn settings_page_body(
    open: Signal<bool>,
    state: SettingsState,
    items: Signal<Vec<ClipItem>>,
    media_state: Signal<Option<MediaState>>,
    page: Signal<SettingsPage>,
) -> impl IntoElement {
    let dark = state.dark;
    view()
        .flex_col()
        .gap(px(theme::SPACE_MD))
        .w_full()
        .child(when(move || page.get() == SettingsPage::General, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.general"), state))
                .child(section_label(move || t!("island.language"), state))
                .child(locale_row(state))
                .child(toggle_row(move || t!("island.detached_settings"), state.detached, state))
                .child(when(|| cfg!(feature = "embedded"), move || {
                    toggle_row(move || t!("island.auto_tuck"), state.auto_tuck, state)
                }))
                .child(when(diagnostics::configured(), move || {
                    toggle_row(move || t!("island.auto_error_reports"), state.auto_error_reports, state)
                }))
                .child(toggle_row(move || t!("island.shelf_show_count"), state.shelf_show_count, state))
        }))
        .child(when(move || page.get() == SettingsPage::Appearance, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.theme"), state))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(pill(
                            move || t!("island.dark"),
                            Rc::new(move || state.dark.get()),
                            move || {
                                state.dark.set(true);
                                save_settings(state);
                            },
                            dark,
                        ))
                        .child(pill(
                            move || t!("island.light"),
                            Rc::new(move || !state.dark.get()),
                            move || {
                                state.dark.set(false);
                                save_settings(state);
                            },
                            dark,
                        )),
                )
        }))
        .child(when(move || page.get() == SettingsPage::Clipboard, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.clipboard"), state))
                .child(toggle_row(move || t!("island.clipboard_enabled"), state.clipboard_enabled, state))
                .child(toggle_row(move || t!("island.capture_images"), state.capture_images, state))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            text(move || t!("island.max_items"))
                                .flex_1()
                                .text_size(px(13.0))
                                .text_color(move || palette(state.dark.get()).muted),
                        )
                        .child(max_pill(10, state, dark))
                        .child(max_pill(20, state, dark))
                        .child(max_pill(30, state, dark))
                        .child(max_pill(50, state, dark)),
                )
                .child(
                    view().flex_row().gap(px(8.0)).child(pill(
                        move || t!("island.clear"),
                        Rc::new(|| false),
                        move || clipboard::clear(items),
                        dark,
                    )),
                )
                .child(shelf_settings(state, dark))
        }))
        .child(when(move || page.get() == SettingsPage::Music, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.music"), state))
                .child(music_sources_section(state, media_state))
                .child(section_label(move || t!("island.lyrics"), state))
                .child(lyrics_folder_row(state))
                .child(toggle_row(move || t!("island.lyrics_online"), state.lyrics.online, state))
                .child(toggle_row(move || t!("island.lyrics_chinese"), state.lyrics.chinese, state))
        }))
        .child(when(move || page.get() == SettingsPage::Translation, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.translation_title"), state))
                .child(translation_ui::settings_section(state.translation, dark))
        }))
        .child(when(move || page.get() == SettingsPage::Launcher, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.launcher_title"), state))
                .child(launcher_ui::settings_section(state.launcher, state.translation.shortcut, dark))
        }))
        .child(when(move || page.get() == SettingsPage::Screenshot, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.screenshot"), state))
                .child(screenshot_ui::settings_section(state.screenshot, dark))
        }))
        .child(when(move || page.get() == SettingsPage::Messages, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.messages"), state))
                .child(qq_toggle_row(state))
                .child(wechat_toggle_row(state))
                .child(mail_ui::settings_section(state.mail, dark))
        }))
        .child(when(move || page.get() == SettingsPage::Notifications, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.ai"), state))
                .child(toggle_row(move || t!("island.ai_enabled"), state.ai.enabled, state))
                .child(toggle_row(move || t!("island.notify_done"), state.ai.kinds[0], state))
                .child(toggle_row(move || t!("island.notify_question"), state.ai.kinds[1], state))
                .child(toggle_row(move || t!("island.notify_scheduled"), state.ai.kinds[2], state))
                .child(toggle_row(move || t!("island.notify_error"), state.ai.kinds[3], state))
                .child(toggle_row(move || t!("island.sound"), state.sound_enabled, state))
                .child(
                    text(move || ai_source_label(state))
                        .text_size(px(10.0))
                        .text_color(move || palette(state.dark.get()).faint),
                )
        }))
        .child(when(move || page.get() == SettingsPage::About, move || {
            view()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(page_title(move || t!("island.update_title"), state))
                .child(update_settings(state, dark))
                .child(
                    text(move || t!("island.about", version = update::current_version()))
                        .text_size(px(11.0))
                        .text_color(move || palette(state.dark.get()).faint),
                )
                .child(
                    view().flex_row().gap(px(8.0)).child(pill(
                        move || t!("island.close"),
                        Rc::new(|| false),
                        move || open.set(false),
                        dark,
                    )),
                )
        }))
}

fn page_title(label: impl Fn() -> String + 'static, state: SettingsState) -> impl IntoElement {
    text(label)
        .flex_1()
        .text_size(px(18.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || palette(state.dark.get()).fg)
}

fn locale_row(state: SettingsState) -> impl IntoElement {
    view()
        .flex_row()
        .gap(px(8.0))
        .child(pill(
            move || "中文".to_string(),
            Rc::new(move || locale().as_str().starts_with("zh")),
            move || {
                if let Some(tag) = nsh_core::platform::Locale::parse("zh-CN") {
                    nsh_core::i18n::set_locale(Some(tag));
                }
                save_settings(state);
            },
            state.dark,
        ))
        .child(pill(
            move || "English".to_string(),
            Rc::new(move || !locale().as_str().starts_with("zh")),
            move || {
                if let Some(tag) = nsh_core::platform::Locale::parse("en") {
                    nsh_core::i18n::set_locale(Some(tag));
                }
                save_settings(state);
            },
            state.dark,
        ))
}

/// `SettingsSidebar.css`: 30px rows, icon and name, the open one tinted with the accent and
/// marked by a 3px bar on its left edge; groups sit apart by a gap rather than headings.
fn settings_sidebar(state: SettingsState, page: Signal<SettingsPage>) -> impl IntoElement {
    let rows = |entries: &'static [SettingsPage]| {
        view()
            .flex_col()
            .gap(px(1.0))
            .children(entries.iter().map(|entry| settings_sidebar_item(state, page, *entry)))
    };
    view()
        .w(px(theme::SIDEBAR_WIDTH))
        .flex_shrink(0.0)
        .flex_col()
        .gap(px(10.0))
        .pt(px(12.0))
        .px(px(8.0))
        .pb(px(8.0))
        .bg(move || {
            if state.dark.get() {
                Color::rgba(0x11, 0x13, 0x17, 255)
            } else {
                Color::rgba(0xef, 0xee, 0xeb, 255)
            }
        })
        .border_r(px(1.0))
        .border_color(move || {
            if state.dark.get() {
                theme::WHITE_A08
            } else {
                Color::rgba(0, 0, 0, 0x14)
            }
        })
        .child(
            scroll()
                .flex_1()
                .min_h(px(0.0))
                .child(
                    view()
                        .flex_col()
                        .gap(px(10.0))
                        .child(rows(&[
                            SettingsPage::General,
                            SettingsPage::Appearance,
                        ]))
                        .child(rows(&[
                            SettingsPage::Music,
                            SettingsPage::Translation,
                            SettingsPage::Clipboard,
                            SettingsPage::Screenshot,
                            SettingsPage::Launcher,
                            SettingsPage::Messages,
                            SettingsPage::Notifications,
                        ]))
                        .child(rows(&[SettingsPage::About])),
                ),
        )
}

fn settings_sidebar_item(
    _state: SettingsState,
    page: Signal<SettingsPage>,
    entry: SettingsPage,
) -> impl IntoElement {
    let active = move || page.get() == entry;
    view()
        .relative()
        .w_full()
        .h(px(theme::SIDEBAR_ROW_HEIGHT))
        .flex_row()
        .items_center()
        .gap(px(9.0))
        .px(px(10.0))
        .rounded(px(theme::CORNER_MD))
        .text_size(px(13.0))
        .transition_colors()
        .duration(140.0)
        .text_color(move || {
            if active() {
                Color::rgba(255, 255, 255, 255)
            } else {
                theme::TEXT_2
            }
        })
        .bg(move || {
            if active() {
                Color::rgba(116, 214, 255, 36)
            } else {
                Color::rgba(0, 0, 0, 0)
            }
        })
        .hover(move |s| {
            if active() {
                s
            } else {
                s.bg(theme::WHITE_A06).text_color(white())
            }
        })
        .on_press(move || page.set(entry))
        .child(
            view().w(px(16.0)).h(px(16.0)).items_center().justify_center().child(
                crate::ui::widgets::icon(entry.icon(), 16.0),
            ),
        )
        .child(text(entry.label()).flex_1().truncate())
        .child(when(active, move || {
            view()
                .absolute()
                .left(px(0.0))
                .top(px(7.0))
                .w(px(3.0))
                .h(px(16.0))
                .rounded(px(2.0))
                .bg(theme::ACCENT)
        }))
}

fn section_label(label: impl Fn() -> String + 'static, state: SettingsState) -> impl IntoElement {
    text(label)
        .text_size(px(12.0))
        .text_color(move || palette(state.dark.get()).muted)
        .mt(px(6.0))
}

fn toggle_row(
    label: impl Fn() -> String + 'static,
    value: Signal<bool>,
    state: SettingsState,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text(label)
                .flex_1()
                .text_size(px(13.0))
                .text_color(move || palette(state.dark.get()).muted),
        )
        .child(pill(
            move || t!("island.on"),
            Rc::new(move || value.get()),
            move || {
                value.set(true);
                save_settings(state);
            },
            state.dark,
        ))
        .child(pill(
            move || t!("island.off"),
            Rc::new(move || !value.get()),
            move || {
                value.set(false);
                save_settings(state);
            },
            state.dark,
        ))
}

fn music_sources_section(state: SettingsState, media_state: Signal<Option<MediaState>>) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(4.0))
        .child(section_label(move || t!("island.music_sources"), state))
        .child(
            text(move || t!("island.music_sources_hint"))
                .text_size(px(10.0))
                .text_color(move || palette(state.dark.get()).faint),
        )
        .child(when(move || state.music_sources.get().is_empty(), move || {
            text(move || t!("island.music_sources_empty"))
                .text_size(px(11.0))
                .text_color(move || palette(state.dark.get()).faint)
        }))
        .child(each(state.music_sources, |source| source.id.clone(), move |source, index| {
            music_source_row(state, media_state, source, index)
        }))
}

fn music_source_row(
    state: SettingsState,
    media_state: Signal<Option<MediaState>>,
    source: ReadSignal<media::KnownSource>,
    index: ReadSignal<usize>,
) -> impl IntoElement {
    let id = source.get().id;
    let playing_id = id.clone();
    let open_id = id.clone();
    let move_up = move || {
        let mut list = state.music_sources.get_untracked();
        let from = index.get_untracked();
        if from > 0 && from < list.len() {
            list.swap(from, from - 1);
            state.music_sources.set(list);
            save_settings(state);
        }
    };
    let move_down = move || {
        let mut list = state.music_sources.get_untracked();
        let from = index.get_untracked();
        if from + 1 < list.len() {
            list.swap(from, from + 1);
            state.music_sources.set(list);
            save_settings(state);
        }
    };
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .px(px(6.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .bg(move || palette(state.dark.get()).row)
        .child(
            view()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(move || {
                    let media = media_state.get();
                    let playing = media.as_ref().is_some_and(|media| media.sessions.iter().any(|session| session.id == playing_id && session.playing));
                    let open = media.as_ref().is_some_and(|media| media.sessions.iter().any(|session| session.id == open_id));
                    if playing {
                        palette(state.dark.get()).accent
                    } else if open {
                        palette(state.dark.get()).muted
                    } else {
                        palette(state.dark.get()).faint
                    }
                }),
        )
        .child(
            text(move || source.get().label)
                .flex_1()
                .truncate()
                .text_size(px(12.0))
                .text_color(move || palette(state.dark.get()).fg),
        )
        .child(
            text(move || {
                let media = media_state.get();
                let playing = media.as_ref().is_some_and(|media| media.sessions.iter().any(|session| session.id == id && session.playing));
                let open = media.as_ref().is_some_and(|media| media.sessions.iter().any(|session| session.id == id));
                if playing {
                    t!("island.music_source_playing")
                } else if open {
                    t!("island.music_source_open")
                } else {
                    t!("island.music_source_closed")
                }
            })
            .text_size(px(9.0))
            .text_color(move || palette(state.dark.get()).faint),
        )
        .child(
            text("↑")
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(move || palette(state.dark.get()).input)
                .text_size(px(10.0))
                .text_color(move || palette(state.dark.get()).muted)
                .on_press(move_up),
        )
        .child(
            text("↓")
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(move || palette(state.dark.get()).input)
                .text_size(px(10.0))
                .text_color(move || palette(state.dark.get()).muted)
                .on_press(move_down),
        )
}
fn update_settings(state: SettingsState, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .child(
            input()
                .value(move || state.update.endpoint.get())
                .placeholder(move || t!("island.update_endpoint_placeholder"))
                .placeholder_color(theme::TEXT_PLACEHOLDER)
                .text_color(move || palette(dark.get()).fg)
                .bg(theme::WHITE_A06)
                .h(px(30.0))
                .px(px(10.0))
                .rounded(px(theme::CORNER_MD))
                .text_size(px(12.0))
                .on_change(move |value: &str| {
                    state.update.endpoint.set(value.to_string());
                    save_settings(state);
                }),
        )
        // `.update-panel__row`: the whole row is the button, 12px/16px with a 20px icon.
        .child(update_row(
            move || crate::ui::icons::REFRESH_CW,
            move || t!("island.update_check"),
            move || state.update.status.get(),
            move || state.update.busy.get(),
            move || !state.update.error.get().is_empty(),
            dark,
            move || update_ui::check_now(state.update),
        ))
        .child(when(move || state.update.available.get().is_some(), move || {
            update_row(
                move || crate::ui::icons::DOWNLOAD,
                move || t!("island.update_install"),
                move || {
                    state
                        .update
                        .available
                        .get()
                        .map(|item| item.version)
                        .unwrap_or_default()
                },
                move || state.update.busy.get(),
                move || !state.update.error.get().is_empty(),
                dark,
                move || update_ui::install_now(state.update),
            )
        }))
        .child(when(move || !state.update.error.get().is_empty(), move || {
            text(move || state.update.error.get())
                .px(px(16.0))
                .text_size(px(11.0))
                .line_height(LineHeight::Multiple(1.5))
                .text_color(Color::rgba(0xff, 0xd8, 0xdf, 255))
        }))
        .child(when(move || state.update.available.get().is_some(), move || {
            view()
                .flex_col()
                .gap(px(2.0))
                .child(
                    text(move || {
                        state
                            .update
                            .available
                            .get()
                            .and_then(|item| item.notes)
                            .unwrap_or_default()
                    })
                    .px(px(16.0))
                    .text_size(px(10.0))
                    .line_height(LineHeight::Multiple(1.4))
                    .text_color(theme::TEXT_2),
                )
                .child(
                    text(move || {
                        state
                            .update
                            .available
                            .get()
                            .map(|item| update_ui::signature_note(&item))
                            .unwrap_or_default()
                    })
                    .px(px(16.0))
                    .text_size(px(10.0))
                    .line_height(LineHeight::Multiple(1.4))
                    .text_color(theme::TEXT_3),
                )
        }))
}

/// One `update-panel__row`: icon, title, and a 10px detail under it.
fn update_row(
    icon: impl Fn() -> &'static str + 'static,
    title: impl Fn() -> String + 'static,
    detail: impl Fn() -> String + Copy + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    failed: impl Fn() -> bool + Copy + 'static,
    dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .w_full()
        .px(px(16.0))
        .py(px(12.0))
        .text_left()
        .transition_colors()
        .duration(140.0)
        .hover(|s| s.bg(theme::WHITE_A06))
        .on_press(on_press)
        .child(
            view()
                .w(px(20.0))
                .h(px(20.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .text_color(move || {
                    if busy() {
                        theme::SKY
                    } else {
                        theme::TEXT_2
                    }
                })
                .child(crate::ui::widgets::icon(icon(), 18.0)),
        )
        .child(
            view()
                .flex_col()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(1.0))
                .child(
                    text(title)
                        .truncate()
                        .text_size(px(14.0))
                        .text_color(move || palette(dark.get()).fg),
                )
                .child(when(
                    move || !detail().is_empty(),
                    move || {
                        text(detail)
                            .truncate()
                            .text_size(px(10.0))
                            .line_height(LineHeight::Multiple(1.4))
                            .text_color(move || {
                                if failed() {
                                    Color::rgba(0xff, 0xd8, 0xdf, 255)
                                } else {
                                    theme::TEXT_3
                                }
                            })
                    },
                )),
        )
}

fn shelf_settings(state: SettingsState, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(section_label(move || t!("island.shelf_title"), state))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(text(move || t!("island.shelf_max")).flex_1().text_size(px(13.0)).text_color(move || palette(dark.get()).muted))
                .child(
                    input()
                        .w(px(70.0))
                        .h(px(28.0))
                        .px(px(8.0))
                        .rounded(px(7.0))
                        .bg(move || palette(dark.get()).input)
                        .text_color(move || palette(dark.get()).fg)
                        .value(move || state.shelf.max_items.get().to_string())
                        .on_change(move |text: &str| {
                            if let Ok(value) = text.trim().parse::<usize>() {
                                state.shelf.max_items.set(value.clamp(file_shelf::MIN_MAX_ITEMS, file_shelf::MAX_MAX_ITEMS));
                                file_shelf_ui::refresh(state.shelf);
                                save_settings(state);
                            }
                        }),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(text(move || t!("island.shelf_double_click")).flex_1().text_size(px(13.0)).text_color(move || palette(dark.get()).muted))
                .child(pill(move || t!("island.shelf_open"), Rc::new(move || state.shelf.double_click.get() == "open"), move || { state.shelf.double_click.set("open".into()); save_settings(state); }, dark))
                .child(pill(move || t!("island.shelf_reveal"), Rc::new(move || state.shelf.double_click.get() == "reveal"), move || { state.shelf.double_click.set("reveal".into()); save_settings(state); }, dark)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(text(move || t!("island.shelf_show_count")).flex_1().text_size(px(13.0)).text_color(move || palette(dark.get()).muted))
                .child(pill(move || t!("island.on"), Rc::new(move || state.shelf_show_count.get()), move || { state.shelf_show_count.set(true); save_settings(state); }, dark))
                .child(pill(move || t!("island.off"), Rc::new(move || !state.shelf_show_count.get()), move || { state.shelf_show_count.set(false); save_settings(state); }, dark)),
        )
        .child(pill(move || t!("island.shelf_clear"), Rc::new(|| false), move || file_shelf_ui::clear(state.shelf), dark))
}

fn lyrics_folder_row(state: SettingsState) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(4.0))
        .child(
            text(move || t!("island.lyrics_folder"))
                .text_size(px(13.0))
                .text_color(move || palette(state.dark.get()).muted),
        )
        .child(
            input()
                .value(move || state.lyrics.folder.get())
                .placeholder(move || t!("island.lyrics_folder_placeholder"))
                .placeholder_color(move || palette(state.dark.get()).faint)
                .text_color(move || palette(state.dark.get()).fg)
                .bg(move || palette(state.dark.get()).input)
                .h(px(30.0))
                .px(px(10.0))
                .rounded(px(8.0))
                .on_change(move |text: &str| {
                    state.lyrics.folder.set(text.to_string());
                    save_settings(state);
                }),
        )
}

fn ai_source_label(state: SettingsState) -> String {
    let snapshot = state.ai.snapshot.get();
    if let Some(error) = snapshot.error.as_deref() {
        return t!("island.ai_source_failed", error = error);
    }
    if snapshot.database_path.is_empty() {
        return t!("island.ai_source_missing");
    }
    t!("island.ai_source_ready", count = snapshot.sessions.len())
}

fn max_pill(value: usize, state: SettingsState, dark: Signal<bool>) -> impl IntoElement {
    pill(
        move || value.to_string(),
        Rc::new(move || state.max_items.get() == value),
        move || {
            state.max_items.set(value);
            save_settings(state);
        },
        dark,
    )
}
fn pill(
    label: impl Fn() -> String + 'static,
    active: Rc<dyn Fn() -> bool + 'static>,
    press: impl Fn() + 'static,
    dark: Signal<bool>,
) -> impl IntoElement {
    let bg_active = active.clone();
    let fg_active = active;
    view()
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(move || {
            if bg_active() {
                palette(dark.get()).accent
            } else {
                palette(dark.get()).input
            }
        })
        .on_press(press)
        .child(
            text(label)
                .text_size(px(12.0))
                .text_color(move || {
                    if fg_active() {
                        palette(dark.get()).bg
                    } else {
                        palette(dark.get()).fg
                    }
                }),
        )
}

// `.clipboard-empty`: a 118px-tall centred plate, 13px semibold in text-3.
fn empty_state(dark: Signal<bool>   ) -> impl IntoElement {
    clipboard_empty(t!("island.empty"), dark)
}

fn no_results(dark: Signal<bool>   ) -> impl IntoElement {
    clipboard_empty(t!("island.no_results"), dark)
}

fn clipboard_empty(label: String, dark: Signal<bool>) -> impl IntoElement {
    view().h(px(118.0)).w_full().items_center().justify_center().child(
        text(label)
            .text_size(px(theme::BODY_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || palette(dark.get()).muted),
    )
}

fn save_settings(state: SettingsState) {
    preferences::save(&preferences::Preferences {
        dark: state.dark.get_untracked(),
        detached_settings: state.detached.get_untracked(),
        auto_tuck: state.auto_tuck.get_untracked(),
        auto_error_reports: state.auto_error_reports.get_untracked(),
        locale: locale().as_str().to_string(),
        clipboard_enabled: state.clipboard_enabled.get_untracked(),
        capture_images: state.capture_images.get_untracked(),
        max_items: state.max_items.get_untracked(),
        ai_enabled: state.ai.enabled.get_untracked(),
        notify_done: state.ai.kinds[0].get_untracked(),
        notify_question: state.ai.kinds[1].get_untracked(),
        notify_scheduled: state.ai.kinds[2].get_untracked(),
        notify_error: state.ai.kinds[3].get_untracked(),
        wechat_enabled: state.wechat_enabled.get_untracked(),
        sound_enabled: state.sound_enabled.get_untracked(),
        lyrics_folder: state.lyrics.folder.get_untracked(),
        lyrics_online: state.lyrics.online.get_untracked(),
        lyrics_chinese: state.lyrics.chinese.get_untracked(),
        music_sources: state.music_sources.get_untracked(),
        translation_enabled: state.translation.enabled.get_untracked(),
        translation_shortcut: state.translation.shortcut.get_untracked(),
        translation_direction: state.translation.direction.get_untracked(),
        translation_provider: state.translation.provider.get_untracked(),
        translation_custom_base_url: state.translation.custom_base_url.get_untracked(),
        translation_auto: state.translation.auto.get_untracked(),
        translation_models: state.translation.models.get_untracked(),
        launcher_enabled: state.launcher.enabled.get_untracked(),
        launcher_shortcut: state.launcher.shortcut.get_untracked(),
        launcher_search_apps: state.launcher.search_apps.get_untracked(),
        launcher_search_files: state.launcher.search_files.get_untracked(),
        launcher_search_web: state.launcher.search_web.get_untracked(),
        launcher_engine: state.launcher.engine.get_untracked(),
        launcher_folder_mode: state.launcher.folder_mode.get_untracked(),
        launcher_folders: state.launcher.folders.get_untracked(),
        shelf_max_items: state.shelf.max_items.get_untracked(),
        shelf_show_count: state.shelf_show_count.get_untracked(),
        shelf_double_click: state.shelf.double_click.get_untracked(),
        update_endpoint: state.update.endpoint.get_untracked(),
        qq_enabled: state.qq_enabled.get_untracked(),
        mail_accounts: state.mail.accounts.get_untracked(),
    });
}

#[cfg(test)]
mod rust_only_tests {
    #[test]
    fn the_expanded_state_is_larger_than_the_collapsed_state() {
        let collapsed = std::hint::black_box((super::COLLAPSED_WIDTH, super::COLLAPSED_HEIGHT));
        let expanded = std::hint::black_box((super::EXPANDED_WIDTH, super::EXPANDED_HEIGHT));
        assert!(collapsed.0 < expanded.0);
        assert!(collapsed.1 < expanded.1);
    }

    #[test]
    fn a_clipboard_row_copies_text_and_image_sources() {
        let text = super::ClipItem {
            id: 1,
            kind: super::ClipKind::Text,
            text: "hello".into(),
            image_url: None,
            width: 0,
            height: 0,
            favorite: false,
        };
        assert!(matches!(super::copy_target(&text), super::CopyTarget::Text(value) if value == "hello"));
        let image = super::ClipItem {
            id: 2,
            kind: super::ClipKind::Image,
            text: String::new(),
            image_url: Some("data:image/png;base64,AA==".into()),
            width: 1,
            height: 1,
            favorite: false,
        };
        assert!(matches!(super::copy_target(&image), super::CopyTarget::Image(_)));
        let missing = super::ClipItem { image_url: None, ..image };
        assert!(matches!(super::copy_target(&missing), super::CopyTarget::None));
    }
}
