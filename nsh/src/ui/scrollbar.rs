//! The island's scroll bars.
//!
//! Tauri styles every list with the same rule (`ClipboardHistoryPanel.css`,
//! `FileShelfPanel.css`, `TranslationPanel.css`): `scrollbar-width: thin` plus
//! `::-webkit-scrollbar { width: 7px }`, a transparent track and a
//! `rgba(248, 246, 240, 0.28)` pill thumb. `nsh-base`'s built-in bar takes an
//! app-wide theme (`set_scrollbar_theme`), so one theme here serves every
//! scroll view in the island.

use nsh_base::{ScrollbarLook, ScrollbarMode, ScrollbarMotion, ScrollbarTheme};
use nsh_core::prelude::px;

/// Tauri's list scroll bar: 7px against the trailing edge, no track, a 28%-white
/// pill thumb, always on while there is more content.
pub fn island() -> ScrollbarTheme {
    let mut vertical = ScrollbarLook::default();
    vertical.class = Some("absolute inset-y-0 right-0 w-[7px] p-0".into());
    vertical.thumb_class = Some("rounded-full bg-[rgba(248,246,240,0.28)]".into());

    let mut horizontal = ScrollbarLook::default();
    horizontal.class = Some("absolute inset-x-0 bottom-0 h-[7px] p-0".into());
    horizontal.thumb_class = Some("rounded-full bg-[rgba(248,246,240,0.28)]".into());

    let mut theme = ScrollbarTheme::default();
    theme.mode = ScrollbarMode::Always;
    theme.motion = ScrollbarMotion::default();
    theme.min_thumb_length = px(48.0);
    theme.vertical = Some(vertical);
    theme.horizontal = Some(horizontal);
    theme
}

/// Installs the theme once; later calls do nothing.
pub fn install() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| nsh_base::set_scrollbar_theme(Some(island())));
}
