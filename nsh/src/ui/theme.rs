//! The island's design tokens, ported from the Tauri shell.
//!
//! Every value here has one source in the Tauri app; the mapping (and what it
//! means for a screen) is written down in `docs/architecture/nsh-ui-parity.md`.
//! Restyle a screen by using these names, not by writing new literals.

use nsh_core::{prelude::*, Color};

/// The UI font stack (`--font-ui`, `src/styles/tokens.css`).
pub const FONT_UI: &str
    = "\"Segoe UI Variable Text\", \"Segoe UI\", \"Microsoft YaHei UI\", \"Microsoft YaHei\", system-ui, sans-serif";

// --- Geometry -----------------------------------------------------------------------

/// The collapsed bar's height (`.island__collapsed`, `IslandShell.css`).
/// The island's design widths, matching the host's window sizes. The surface is
/// always this many logical pixels, so a fixed size keeps rows from being
/// widened by their content.
pub const COLLAPSED_WIDTH: f32 = 320.0;
pub const EXPANDED_WIDTH: f32 = 620.0;
pub const EXPANDED_HEIGHT: f32 = 420.0;
/// The settings window's sidebar column width and 30px row (`.settings-sidebar`, its items).
pub const SIDEBAR_WIDTH: f32 = 178.0;
pub const SIDEBAR_ROW_HEIGHT: f32 = 30.0;
/// `SettingsWindow.css`: the editor column stops here so a row still reads as label and control.
pub const SETTINGS_PAGE_WIDTH: f32 = 600.0;
pub const COLLAPSED_HEIGHT: f32 = 38.0;
/// The collapsed capsule's corner radius (`.island--collapsed`).
pub const COLLAPSED_RADIUS: f32 = 19.0;
/// The expanded card's corner radius (`--island-shape-radius`).
pub const EXPANDED_RADIUS: f32 = 30.0;
/// The page panel inside the expanded card (`--island-radius` / 1.4 with the
/// default 42 corner radius, then minus the card's 20px padding).
pub const PANEL_RADIUS: f32 = 10.0;
/// How long a page panel takes to settle after it mounts (`.lyrics-view` uses 280ms for a line).
pub const PAGE_ENTER_MS: f32 = 180.0;
/// A lyric line rising into place (`@keyframes lyrics-line-in`).
pub const LYRIC_LINE_MS: f32 = 280.0;
/// A staged file arriving (`@keyframes shelf-item-arrive`, 520ms).
pub const SHELF_ARRIVE_MS: f32 = 520.0;
/// A box inside a panel, with the panel's usual 16px padding (`--island-card-radius`).
pub const CARD_RADIUS: f32 = 8.0;
/// `--corner-sm`: the 6px corner the Tauri search field and note pills use.
pub const CORNER_SM: f32 = 6.0;
/// `--corner-md`: the 8px corner the shelf search field and file pictures use.
pub const CORNER_MD: f32 = 8.0;
/// `--corner-xs`: the 4px corner under a clipboard thumbnail.
pub const CORNER_XS: f32 = 4.0;
/// `--corner-xl` (12px): the cover once the page has lyrics.
pub const CORNER_XL: f32 = 12.0;
/// `--corner-2xl` (16px): the cover of a page without lyrics.
pub const CORNER_2XL: f32 = 16.0;
/// The header strip's height (`.island__header` min-height).
pub const HEADER_HEIGHT: f32 = 34.0;
/// A round icon button (`.icon-button`).
pub const ICON_BUTTON: f32 = 34.0;
/// The page dot's hit box (`.dot-button`).
pub const DOT_WIDTH: f32 = 24.0;
/// The page dot's capsule: width, height and radius (`.dot-button::before`).
pub const DOT_CAPSULE_WIDTH: f32 = 18.0;
pub const DOT_CAPSULE_HEIGHT: f32 = 12.0;
/// The collapsed stage: 20px of padding each side, 8px between items.
pub const ISLAND_PADDING_X: f32 = 20.0;
/// Left inset that lands the header's action cluster on the island's right edge.
/// The layout engine positions a fixed-width cluster reliably only from a
/// leading margin, so the inset is derived from the 620px design width.
pub const ISLAND_ACTIONS_INSET: f32 = 462.0;
/// Width of the header's action cluster: search, settings, collapse (3 x 34)
/// plus its gaps and, when shown, the unseen badge.
pub const ISLAND_ACTIONS_WIDTH: f32 = 138.0;
pub const COLLAPSED_PADDING_X: f32 = 18.0;
/// The gap between the card's header, page panel and footer.
pub const ISLAND_GAP: f32 = 14.0;
/// The page panel's own padding.
pub const PANEL_PADDING: f32 = 16.0;

// Spacing scale (`--space-*`).
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 6.0;
pub const SPACE_MD: f32 = 8.0;
pub const SPACE_LG: f32 = 10.0;
pub const SPACE_XL: f32 = 12.0;
pub const SPACE_2XL: f32 = 14.0;

// --- Colors -------------------------------------------------------------------------

/// One hue, four alphas: `--text-1` … `--text-placeholder`.
pub const TEXT_1: Color = Color::rgba(248, 246, 240, 245);
/// Secondary text (`--text-2`), for labels beside a value.
pub const TEXT_2: Color = Color::rgba(248, 246, 240, 173);
/// Tertiary text (`--text-3`), for hints and counters.
pub const TEXT_3: Color = Color::rgba(248, 246, 240, 138);
/// Input hints only (`--text-placeholder`).
pub const TEXT_PLACEHOLDER: Color = Color::rgba(248, 246, 240, 107);

/// The island's default fill (`islandBackgroundColor`).
pub const ISLAND_BG: Color = Color::rgba(0, 0, 0, 255);
/// `#2F2F37`, the stage's fallback background before settings load.
pub const ISLAND_BG_FALLBACK: Color = Color::rgba(47, 47, 55, 255);

/// The collapsed bar's shading, over the fill: a light top, a dark bottom.
pub const COLLAPSED_TOP: Color = Color::rgba(255, 255, 255, 15);
pub const COLLAPSED_BOTTOM: Color = Color::rgba(0, 0, 0, 56);
/// The expanded card's top light, `rgba(255, 255, 255, 0.04)` fading to nothing.
pub const CARD_TOP: Color = Color::rgba(255, 255, 255, 10);
/// The expanded card's 1px rim (`--island-rim`).
pub const RIM: Color = Color::rgba(255, 255, 255, 20);

/// `--color-accent`.
pub const ACCENT: Color = Color::rgba(116, 214, 255, 255);
/// `--color-sky`.
pub const SKY: Color = Color::rgba(168, 216, 234, 255);
/// `--color-success`.
pub const SUCCESS: Color = Color::rgba(47, 140, 97, 255);
/// `--color-danger`.
pub const DANGER: Color = Color::rgba(199, 80, 101, 255);
/// `--color-warning`: the attention colour.
pub const WARNING: Color = Color::rgba(255, 209, 102, 255);
/// `--color-agent-idle`.
pub const AGENT_IDLE: Color = Color::rgba(53, 233, 133, 255);
/// `--color-focus-ring-soft`.
pub const FOCUS_RING: Color = Color::rgba(143, 216, 255, 184);
/// `--color-focus-ring-soft`: the 1px border a focused field draws.
pub const FOCUS_RING_SOFT: Color = Color::rgba(143, 216, 255, 184);
/// The default pulse dot (`pulseColor`).
pub const PULSE: Color = Color::rgba(58, 228, 137, 255);
/// The pulse dot's glow, `pulseColor` at 72%.
pub const PULSE_GLOW: Color = Color::rgba(58, 228, 137, 184);

/// Translucent white overlays (`--color-white-aNN`).
pub const WHITE_A04: Color = Color::rgba(255, 255, 255, 10);
pub const WHITE_A06: Color = Color::rgba(255, 255, 255, 15);
pub const WHITE_A08: Color = Color::rgba(255, 255, 255, 20);
pub const WHITE_A09: Color = Color::rgba(255, 255, 255, 23);
pub const WHITE_A10: Color = Color::rgba(255, 255, 255, 26);
pub const WHITE_A12: Color = Color::rgba(255, 255, 255, 31);
pub const WHITE_A16: Color = Color::rgba(255, 255, 255, 41);
pub const WHITE_A18: Color = Color::rgba(255, 255, 255, 46);

/// The warm warning tone `#ffc7a1` the shelf's error line uses.
pub const WARNING_SOFT: Color = Color::rgba(255, 199, 161, 255);
/// An island page's own surface: `rgba(20, 20, 25, 0.88)` under a white 9% wash — the shelf and
/// the translation panel both sit straight on the card with it.
pub const PAGE_SURFACE: Color = Color::rgba(20, 20, 25, 224);
/// The translation panel's error line: `#ff9aa9`.
pub const DANGER_TEXT: Color = Color::rgba(255, 154, 169, 255);
/// The translation panel's primary button: `rgba(240, 240, 243, .92)` with dark text.
pub const PRIMARY_SOFT: Color = Color::rgba(240, 240, 243, 235);
pub const ON_PRIMARY: Color = Color::rgba(16, 16, 19, 255);
/// File-type tints the shelf's pictures use, straight from `FileShelfItem.css`.
pub const FILE_FOLDER: Color = Color::rgba(246, 195, 91, 255);
pub const FILE_DOCUMENT: Color = Color::rgba(127, 178, 255, 255);
pub const FILE_SHEET: Color = Color::rgba(95, 211, 141, 255);
pub const FILE_SLIDES: Color = Color::rgba(255, 159, 90, 255);
pub const FILE_ARCHIVE: Color = Color::rgba(233, 180, 76, 255);
pub const FILE_AUDIO: Color = Color::rgba(195, 162, 255, 255);
pub const FILE_VIDEO: Color = Color::rgba(255, 143, 184, 255);
pub const FILE_IMAGE: Color = Color::rgba(255, 179, 127, 255);
pub const FILE_CODE: Color = Color::rgba(95, 216, 224, 255);
pub const FILE_APP: Color = Color::rgba(154, 168, 255, 255);

/// The page dots' colors (`IslandHeader.css`, one capsule per page).
pub const DOT_TODO: Color = ACCENT;
pub const DOT_MUSIC: Color = Color::rgba(182, 156, 255, 255);
pub const DOT_CLIPBOARD: Color = Color::rgba(244, 167, 196, 255);
pub const DOT_SHELF: Color = Color::rgba(216, 214, 207, 255);
pub const DOT_TRANSLATION: Color = Color::rgba(255, 154, 118, 255);
pub const DOT_BATTERY: Color = Color::rgba(154, 226, 189, 255);
/// Messages has no dot in Tauri (it opens from the collapsed bar); the accent
/// marks it so the NSH page set stays reachable from the header.
pub const DOT_MESSAGES: Color = ACCENT;

// --- Type ---------------------------------------------------------------------------

/// The collapsed brand (`fly-island`): 15px bold.
pub const BRAND_SIZE: f32 = 15.0;
/// The collapsed summary: 13px semibold.
pub const SUMMARY_SIZE: f32 = 13.0;
/// Body text inside the pages.
pub const BODY_SIZE: f32 = 13.0;
/// Secondary text inside the pages.
pub const LABEL_SIZE: f32 = 12.0;
/// Hints, counters and badges.
pub const HINT_SIZE: f32 = 11.0;

// --- Materials ----------------------------------------------------------------------

/// The expanded card's shadow: `0 18px 46px rgba(0, 0, 0, 0.24)` at the default
/// glass strength, plus the rim drawn as an inset ring.
pub fn card_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        offset_x: 0.0.into(),
        offset_y: 18.0.into(),
        blur: 46.0.into(),
        spread: 0.0.into(),
        color: Color::rgba(0, 0, 0, 61),
        inset: false,
    }]
}

/// The collapsed capsule's inset shading and its soft drop shadow.
pub fn collapsed_shadow(focused: bool) -> Vec<BoxShadow> {
    let mut layers = vec![BoxShadow {
        offset_x: 0.0.into(),
        offset_y: 5.0.into(),
        blur: 16.0.into(),
        spread: 0.0.into(),
        color: Color::rgba(0, 0, 0, 31),
        inset: false,
    }];
    // Lit only for keyboard focus, as `.island--collapsed:has(:focus-visible)`.
    layers.push(BoxShadow {
        offset_x: 0.0.into(),
        offset_y: px(-1.0),
        blur: 0.0.into(),
        spread: 0.0.into(),
        color: if focused { Color::rgba(255, 255, 255, 66) } else { Color::TRANSPARENT },
        inset: true,
    });
    layers.push(BoxShadow {
        offset_x: 0.0.into(),
        offset_y: 0.0.into(),
        blur: 18.0.into(),
        spread: 0.0.into(),
        color: WHITE_A08,
        inset: true,
    });
    layers
}

/// A colored glow behind a dot or a ring: `box-shadow: 0 0 <blur> <color>`.
pub fn soft_glow(color: Color, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        offset_x: 0.0.into(),
        offset_y: 0.0.into(),
        blur: blur.into(),
        spread: 0.0.into(),
        color,
        inset: false,
    }]
}

/// Tauri's island-page panel shadow (`TranslationPanel.css`): 16px down, 32px blur, 24% black.
/// The 1px white ring is the panel's own border in NSH, so only the drop shadow lives here.
pub fn panel_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        offset_x: 0.0.into(),
        offset_y: 16.0.into(),
        blur: 32.0.into(),
        spread: 0.0.into(),
        color: Color::rgba(0, 0, 0, 61),
        inset: false,
    }]
}

/// `#ffb08a`: a device at 15% or under (`battery-device__value--low`).
pub const BATTERY_LOW: Color = Color::rgba(0xff, 0xb0, 0x8a, 0xff);
/// `#ffd479`: a device at 40% or under (`battery-device__value--medium`).
pub const BATTERY_MEDIUM_TONE: Color = Color::rgba(0xff, 0xd4, 0x79, 0xff);

/// `linear-gradient(150deg, #2c2c33, #19191d)` without a cover, read as its middle tone: the style
/// API has no linear gradient.
pub const ARTWORK_BG: Color = Color::rgba(0x24, 0x24, 0x29, 0xff);

/// The cover's own shadow (`MusicPlayerPanel.css`): 10px down, 28px blur, 45% black, plus a 1px
/// white-8% inner edge.
pub fn artwork_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            offset_x: 0.0.into(),
            offset_y: 10.0.into(),
            blur: 28.0.into(),
            spread: 0.0.into(),
            color: Color::rgba(0, 0, 0, 115),
            inset: false,
        },
        BoxShadow {
            offset_x: 0.0.into(),
            offset_y: 0.0.into(),
            blur: 0.0.into(),
            spread: 1.0.into(),
            color: WHITE_A08,
            inset: true,
        },
    ]
}

/// The glow behind a page dot, `color` at 46%.
pub fn dot_glow(color: Color) -> Vec<BoxShadow> {
    soft_glow(alpha(color, 118), 12.0)
}

/// The lit page dot: Tauri draws a 2px white ring on top of a wider glow.
pub fn dot_glow_active(color: Color) -> Vec<BoxShadow> {
    let mut shadows = soft_glow(WHITE_A18, 0.0);
    if let Some(ring) = shadows.first_mut() {
        ring.blur = 0.0.into();
        ring.spread = 2.0.into();
    }
    shadows.extend(soft_glow(alpha(color, 118), 14.0));
    shadows
}

/// `base` with its alpha replaced, for hover and pressed states.
pub fn alpha(base: Color, alpha: u8) -> Color {
    let (r, g, b, _) = base.to_f64();
    Color::rgba((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, alpha)
}

#[cfg(test)]
mod tests {
    //! These pin the tokens to the Tauri stylesheets they were read from, so a value cannot drift
    //! away from the reference without a test saying so.

    use super::*;

    #[test]
    fn radii_match_the_tauri_tokens() {
        // styles/tokens.css: --island-panel-radius 10, --corner-md 8, --corner-sm 6,
        // --corner-xl 12, --corner-2xl 16, --corner-xs 4.
        assert_eq!(PANEL_RADIUS, 10.0);
        assert_eq!(CORNER_MD, 8.0);
        assert_eq!(CORNER_SM, 6.0);
        assert_eq!(CORNER_XL, 12.0);
        assert_eq!(CORNER_2XL, 16.0);
        assert_eq!(CORNER_XS, 4.0);
    }

    #[test]
    fn fonts_and_whitespace_match() {
        assert_eq!(BODY_SIZE, 13.0);
        assert_eq!(EXPANDED_WIDTH, 620.0);
        assert_eq!(ISLAND_PADDING_X, 20.0);
    }

    #[test]
    fn whites_and_tones_match_the_stylesheets() {
        // tokens.css: --text-1 rgba(248,246,240,.96); TranslationPanel.css #ff9aa9 for the error
        // line, rgba(240,240,243,.92) for the primary button and #101013 for its label.
        assert_eq!(TEXT_1, Color::rgba(248, 246, 240, 245));
        assert_eq!(DANGER_TEXT, Color::rgba(0xff, 0x9a, 0xa9, 255));
        assert_eq!(PRIMARY_SOFT, Color::rgba(240, 240, 243, 235));
        assert_eq!(ON_PRIMARY, Color::rgba(0x10, 0x10, 0x13, 255));
        // PeripheralBatteryPanel.css: --value--low #ffb08a, --value--medium #ffd479.
        assert_eq!(BATTERY_LOW, Color::rgba(0xff, 0xb0, 0x8a, 255));
        assert_eq!(BATTERY_MEDIUM_TONE, Color::rgba(0xff, 0xd4, 0x79, 255));
        // MusicPlayerPanel.css: the artwork's gradient from #2c2c33 to #19191d, read as its middle.
        assert_eq!(ARTWORK_BG, Color::rgba(0x24, 0x24, 0x29, 255));
        // tokens.css: --color-white-a09 and --color-white-a08.
        assert_eq!(WHITE_A09, Color::rgba(255, 255, 255, 23));
        assert_eq!(WHITE_A08, Color::rgba(255, 255, 255, 20));
    }

    #[test]
    fn panel_shadow_matches_the_translation_panel() {
        // TranslationPanel.css: box-shadow 0 16px 32px rgba(0,0,0,.24).
        let layers = panel_shadow();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].offset_y, px(16.0));
        assert_eq!(layers[0].blur, px(32.0));
        assert_eq!(layers[0].color, Color::rgba(0, 0, 0, 61));
        assert!(!layers[0].inset);
    }

    #[test]
    fn settings_sidebar_matches_its_stylesheet() {
        // `.settings-sidebar` padding 12px 8px 8px, 30px items, and a 600px editor column.
        assert_eq!(SIDEBAR_WIDTH, 178.0);
        assert_eq!(SIDEBAR_ROW_HEIGHT, 30.0);
        assert_eq!(SETTINGS_PAGE_WIDTH, 600.0);
        assert_eq!(PAGE_ENTER_MS, 180.0);
        assert_eq!(LYRIC_LINE_MS, 280.0);
        assert_eq!(SHELF_ARRIVE_MS, 520.0);
    }
}
