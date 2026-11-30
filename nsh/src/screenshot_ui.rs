//! Screenshot section in the settings window.

use std::{collections::BTreeMap, rc::Rc, sync::Mutex, time::Duration};

use nsh_core::{element::input, prelude::*, Color, LineHeight};

use crate::palette;
use crate::ui::theme;
use crate::screenshot::{self, ScreenshotSettings};

#[derive(Clone, Copy)]
pub struct ScreenshotSettingsState {
    pub enabled: Signal<bool>,
    pub shortcut: Signal<String>,
    pub save_format: Signal<String>,
    pub save_dir: Signal<String>,
    pub auto_save: Signal<bool>,
    pub ocr_language: Signal<String>,
    pub ocr_auto_copy: Signal<bool>,
    pub ocr_available: Signal<Vec<String>>,
    pub longshot_max_height: Signal<String>,
    pub colors: Signal<Vec<String>>,
    pub name_style: Signal<String>,
    pub ui_scale: Signal<String>,
    pub tool_keys: Signal<BTreeMap<String, String>>,
    pub hidden_toolbar: Signal<Vec<String>>,
    pub recording: Signal<bool>,
    pub error: Signal<String>,
}

impl ScreenshotSettingsState {
    pub fn new(settings: &ScreenshotSettings) -> Self {
        Self {
            enabled: signal(settings.enabled),
            shortcut: signal(settings.shortcut.clone()),
            save_format: signal(settings.save_format.clone()),
            save_dir: signal(settings.save_dir.clone()),
            auto_save: signal(settings.auto_save),
            ocr_language: signal(settings.ocr_language.clone()),
            ocr_auto_copy: signal(settings.ocr_auto_copy),
            ocr_available: signal(Vec::new()),
            longshot_max_height: signal(settings.longshot_max_height.to_string()),
            colors: signal(settings.colors.clone()),
            name_style: signal(settings.name_style.clone()),
            ui_scale: signal(settings.ui_scale.clone()),
            tool_keys: signal(settings.tool_keys.clone()),
            hidden_toolbar: signal(settings.hidden_toolbar.clone()),
            recording: signal(false),
            error: signal(screenshot::last_error().unwrap_or_default()),
        }
    }

    fn snapshot(self) -> ScreenshotSettings {
        ScreenshotSettings {
            enabled: self.enabled.get_untracked(),
            shortcut: self.shortcut.get_untracked(),
            save_format: self.save_format.get_untracked(),
            save_dir: self.save_dir.get_untracked(),
            auto_save: self.auto_save.get_untracked(),
            ocr_language: self.ocr_language.get_untracked(),
            ocr_auto_copy: self.ocr_auto_copy.get_untracked(),
            longshot_max_height: self.longshot_max_height.get_untracked().trim().parse().unwrap_or(screenshot::DEFAULT_LONGSHOT_MAX),
            colors: self.colors.get_untracked(),
            name_style: self.name_style.get_untracked(),
            ui_scale: self.ui_scale.get_untracked(),
            tool_keys: self.tool_keys.get_untracked(),
            hidden_toolbar: self.hidden_toolbar.get_untracked(),
        }
    }
}

static OCR_LANGS: Mutex<Option<Vec<String>>> = Mutex::new(None);

/// Ask WinRT for installed OCR packs once and publish them to the settings row.
pub fn load_ocr_languages(state: ScreenshotSettingsState) {
    std::thread::spawn(|| {
        let languages = airsnip::ocr::available_languages().unwrap_or_default();
        if let Ok(mut slot) = OCR_LANGS.lock() {
            *slot = Some(languages);
        }
    });
    spawn(async move {
        for _ in 0..40 {
            timer(Duration::from_millis(250)).await;
            let languages = OCR_LANGS.lock().ok().and_then(|mut slot| slot.take());
            if let Some(languages) = languages {
                state.ocr_available.set(languages);
                break;
            }
        }
    });
}

pub(crate) fn persist(state: ScreenshotSettingsState) {
    match screenshot::save(&state.snapshot()) {
        Ok(settings) => {
            state.shortcut.set(settings.shortcut);
            state.save_format.set(settings.save_format);
            state.save_dir.set(settings.save_dir);
            state.ocr_language.set(settings.ocr_language);
            state.longshot_max_height.set(settings.longshot_max_height.to_string());
            state.colors.set(settings.colors);
            state.name_style.set(settings.name_style);
            state.ui_scale.set(settings.ui_scale);
            state.tool_keys.set(settings.tool_keys);
            state.hidden_toolbar.set(settings.hidden_toolbar);
            state.error.set(String::new());
        }
        Err(error) => state.error.set(error),
    }
}

fn apply_shortcut(state: ScreenshotSettingsState, label: String) {
    state.shortcut.set(label);
    state.recording.set(false);
    persist(state);
}

fn record_shortcut(state: ScreenshotSettingsState, event: &KeyEvent) {
    if !state.recording.get_untracked() {
        return;
    }
    if event.key == "Escape" {
        state.recording.set(false);
        return;
    }
    if crate::translation_ui::is_modifier_key(&event.key) {
        return;
    }
    if let Some(label) = crate::translation_ui::shortcut_label(event) {
        apply_shortcut(state, label);
    }
}

fn reset_shortcut(state: ScreenshotSettingsState) {
    state.recording.set(false);
    apply_shortcut(state, screenshot::default_shortcut());
}

/// `ScreenshotSettingsSection.css`: 46px rows of a 14px label and its control, key chips and
/// swatches sized by the CSS, and a 150px format control that does not stretch.
pub fn settings_section(state: ScreenshotSettingsState, dark: Signal<bool>) -> impl IntoElement {
    let capture = element_ref();
    view()
        .flex_col()
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.screenshot_enabled"))
                        .flex_1()
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(on_off(state, dark)),
            dark,
        ))
        // `.screenshot-shortcut-row`: the recorded key sits on the button itself.
        .child(
            view()
                .min_h(px(46.0))
                .grid()
                .grid_template_columns("minmax(0, 1fr) auto")
                .items_center()
                .gap(px(theme::SPACE_XL))
                .px(px(14.0))
                .py(px(theme::SPACE_LG))
                .child(
                    text(move || t!("island.screenshot_shortcut"))
                        .text_size(px(14.0))
                        .line_height(LineHeight::Multiple(1.35))
                        .text_color(move || text_color(dark)),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            view()
                                .relative()
                                .child(key_chip(
                                    move || {
                                        if state.recording.get() {
                                            t!("island.screenshot_recording")
                                        } else {
                                            state.shortcut.get()
                                        }
                                    },
                                    move || state.recording.get(),
                                    dark,
                                    move || {},
                                ))
                                .child(
                                    input()
                                        .readonly(true)
                                        .value(move || String::new())
                                        .opacity(0.0)
                                        .w(px(1.0))
                                        .h(px(1.0))
                                        .auto_focus(move || state.recording.get())
                                        .element_ref(&capture)
                                        .on_key_down(move |event: &KeyEvent| record_shortcut(state, event)),
                                ),
                        )
                        .child(try_button(
                            move || {
                                if state.recording.get() {
                                    t!("island.screenshot_cancel")
                                } else {
                                    t!("island.screenshot_record")
                                }
                            },
                            dark,
                            move || {
                                if state.recording.get_untracked() {
                                    state.recording.set(false);
                                } else {
                                    state.recording.set(true);
                                    capture.focus();
                                }
                            },
                        ))
                        .child(ghost_button(
                            move || t!("island.screenshot_reset"),
                            dark,
                            move || reset_shortcut(state),
                        )),
                ),
        )
        .child(when(move || !state.error.get().is_empty(), move || {
            text(move || state.error.get())
                .px(px(14.0))
                .pb(px(theme::SPACE_LG))
                .text_size(px(12.0))
                .line_height(LineHeight::Multiple(1.5))
                .text_color(theme::DANGER_TEXT)
        }))
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_XL))
                .child(
                    text(move || t!("island.screenshot_format"))
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(
                    view()
                        .w(px(150.0))
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(format_pill(state, "png", "PNG", dark))
                        .child(format_pill(state, "jpeg", "JPEG", dark))
                        .child(format_pill(state, "webp", "WebP", dark)),
                ),
            dark,
        ))
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_XL))
                .child(
                    text(move || t!("island.screenshot_dir"))
                        .flex_1()
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(
                    input()
                        .value(move || state.save_dir.get())
                        .placeholder(move || t!("island.screenshot_dir_placeholder"))
                        .placeholder_color(move || theme::TEXT_PLACEHOLDER)
                        .text_color(move || text_color(dark))
                        .bg(theme::WHITE_A06)
                        .h(px(30.0))
                        .w(px(240.0))
                        .px(px(10.0))
                        .rounded(px(theme::CORNER_MD))
                        .text_size(px(13.0))
                        .on_change(move |value: &str| {
                            state.save_dir.set(value.to_string());
                            persist(state);
                        }),
                ),
            dark,
        ))
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.screenshot_auto_save"))
                        .flex_1()
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(on_off(state, dark)),
            dark,
        ))
        .child(setting_row(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.screenshot_ocr_language"))
                        .mr(px(6.0))
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(pill(
                    move || t!("island.screenshot_ocr_auto"),
                    Rc::new(move || state.ocr_language.get() == "auto"),
                    move || {
                        state.ocr_language.set("auto".to_string());
                        persist(state);
                    },
                    dark,
                ))
                .child(language_pill(state, "zh", "中文", "zh-Hans-CN", dark))
                .child(language_pill(state, "en", "English", "en-US", dark)),
            dark,
        ))
        .child(
            text(move || {
                let languages = state.ocr_available.get();
                if languages.is_empty() {
                    t!("island.screenshot_ocr_missing")
                } else {
                    t!("island.screenshot_ocr_installed", langs = languages.join("、"))
                }
            })
            .px(px(14.0))
            .text_size(px(11.0))
            .text_color(move || theme::TEXT_3),
        )
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.screenshot_ocr_auto_copy"))
                        .flex_1()
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(on_off(state, dark)),
            dark,
        ))
        .child(setting_row(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(move || t!("island.screenshot_longshot_max"))
                        .flex_1()
                        .text_size(px(14.0))
                        .text_color(move || text_color(dark)),
                )
                .child(
                    input()
                        .value(move || state.longshot_max_height.get())
                        .text_color(move || text_color(dark))
                        .bg(theme::WHITE_A06)
                        .h(px(30.0))
                        .w(px(110.0))
                        .px(px(8.0))
                        .rounded(px(theme::CORNER_MD))
                        .text_size(px(13.0))
                        .on_change(move |value: &str| {
                            state.longshot_max_height.set(value.to_string());
                            persist(state);
                        }),
                ),
            dark,
        ))
        .child(crate::screenshot_advanced_ui::advanced_section(state, dark))
        .child(
            text(move || t!("island.screenshot_shortcut_hint"))
                .px(px(14.0))
                .py(px(6.0))
                .text_size(px(11.0))
                .text_color(move || theme::TEXT_3),
        )
}

fn text_color(dark: Signal<bool>) -> Color {
    if dark.get() {
        theme::TEXT_1
    } else {
        Color::rgba(0x1b, 0x1d, 0x24, 255)
    }
}

/// One 46px settings row: its own padding, so a group of rows reads as a block.
fn setting_row(control: impl IntoElement, _dark: Signal<bool>) -> impl IntoElement {
    view()
        .min_h(px(46.0))
        .w_full()
        .px(px(14.0))
        .py(px(theme::SPACE_LG))
        .child(control)
}

fn on_off(state: ScreenshotSettingsState, dark: Signal<bool>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(pill(
            move || t!("island.on"),
            Rc::new(move || state.enabled.get()),
            move || {
                state.enabled.set(true);
                persist(state);
            },
            dark,
        ))
        .child(pill(
            move || t!("island.off"),
            Rc::new(move || !state.enabled.get()),
            move || {
                state.enabled.set(false);
                persist(state);
            },
            dark,
        ))
}

/// `.screenshot-try-button`: 32px pill, 12px semibold on a 8% white fill.
pub(crate) fn try_button(
    label: impl Fn() -> String + 'static,
    _dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(32.0))
        .px(px(14.0))
        .flex_shrink(0.0)
        .rounded_full()
        .bg(theme::WHITE_A08)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::TEXT_2)
        .transition_colors()
        .duration(140.0)
        .hover(|s| s.bg(theme::WHITE_A16).text_color(theme::TEXT_1))
        .on_press(on_press)
        .child(text(label))
}

/// `.screenshot-ghost-button`: same pill, no fill until hovered.
pub(crate) fn ghost_button(
    label: impl Fn() -> String + 'static,
    _dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(32.0))
        .px(px(12.0))
        .flex_shrink(0.0)
        .rounded_full()
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::TEXT_2)
        .transition_colors()
        .duration(140.0)
        .hover(|s| s.bg(theme::WHITE_A10).text_color(theme::TEXT_1))
        .on_press(on_press)
        .child(text(label))
}

/// `.key-record-button`: a 30px chip showing the key, tinted while recording.
pub(crate) fn key_chip(
    label: impl Fn() -> String + 'static,
    recording: impl Fn() -> bool + Copy + 'static,
    _dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px(px(10.0))
        .min_w(px(64.0))
        .flex_shrink(0.0)
        .rounded(px(theme::CORNER_MD))
        .bg(move || {
            if recording() {
                Color::rgba(120, 170, 255, 71)
            } else {
                theme::WHITE_A08
            }
        })
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || {
            if recording() {
                Color::rgba(255, 255, 255, 255)
            } else {
                theme::TEXT_2
            }
        })
        .transition_colors()
        .duration(140.0)
        .hover(move |s| {
            if recording() {
                s
            } else {
                s.bg(theme::WHITE_A16).text_color(theme::TEXT_1)
            }
        })
        .on_press(on_press)
        .child(text(label))
}

/// `.screenshot-toolbar-chip`: 26px pill chip, dim until on.
pub(crate) fn chip(
    label: impl Fn() -> String + 'static,
    active: Rc<dyn Fn() -> bool + 'static>,
    press: impl Fn() + 'static,
    _dark: Signal<bool>,
) -> impl IntoElement {
    let bg_active = active.clone();
    let fg_active = active;
    view()
        .h(px(26.0))
        .px(px(11.0))
        .flex_row()
        .items_center()
        .rounded(px(7.0))
        .bg(move || {
            if bg_active() {
                theme::WHITE_A08
            } else {
                Color::rgba(255, 255, 255, 12)
            }
        })
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || {
            if fg_active() {
                Color::rgba(248, 246, 240, 230)
            } else {
                Color::rgba(248, 246, 240, 102)
            }
        })
        .transition_colors()
        .duration(140.0)
        .hover(|s| s.bg(Color::rgba(255, 255, 255, 41)).text_color(white()))
        .on_press(press)
        .child(text(label))
}

fn format_pill(
    state: ScreenshotSettingsState,
    value: &'static str,
    label: &'static str,
    dark: Signal<bool>,
) -> impl IntoElement {
    pill(
        move || label.to_string(),
        Rc::new(move || state.save_format.get() == value),
        move || {
            state.save_format.set(value.to_string());
            persist(state);
        },
        dark,
    )
}

fn language_pill(
    state: ScreenshotSettingsState,
    prefix: &'static str,
    label: &'static str,
    fallback: &'static str,
    dark: Signal<bool>,
) -> impl IntoElement {
    pill(
        move || label.to_string(),
        Rc::new(move || {
            state
                .ocr_language
                .get()
                .to_ascii_lowercase()
                .starts_with(prefix)
        }),
        move || {
            let tag = state
                .ocr_available
                .get_untracked()
                .into_iter()
                .find(|tag| tag.to_ascii_lowercase().starts_with(prefix))
                .unwrap_or_else(|| fallback.to_string());
            state.ocr_language.set(tag);
            persist(state);
        },
        dark,
    )
}

pub(crate) fn pill(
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

