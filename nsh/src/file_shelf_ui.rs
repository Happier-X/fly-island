//! The island's file shelf page and its in-memory actions.


use nsh_core::{element::input, prelude::*};
use nsh_core::Color;

use crate::ui::theme;
use crate::{file_shelf, file_shelf_media};

#[derive(Clone, Copy)]
pub struct ShelfState {
    pub items: Signal<Vec<file_shelf::Item>>,
    pub visible: Signal<Vec<file_shelf::Item>>,
    pub query: Signal<String>,
    pub error: Signal<String>,
    retry_path: Signal<Option<String>>,
    pub selected: Signal<Vec<String>>,
    anchor: Signal<Option<String>>,
    drag_start: Signal<Option<(String, f32, f32)>>,
    pub max_items: Signal<usize>,
    pub double_click: Signal<String>,
    pub dropping: Signal<bool>,
    confirm_clear: Signal<bool>,
}

pub fn start(max_items: usize, double_click: String) -> ShelfState {
    let max_items = max_items.clamp(file_shelf::MIN_MAX_ITEMS, file_shelf::MAX_MAX_ITEMS);
    let max_items_signal = signal(max_items);
    let double_click_signal = signal(double_click);
    let items = file_shelf::load(max_items, 0, true);
    let visible = items.clone();
    ShelfState {
        items: signal(items),
        visible: signal(visible),
        query: signal(String::new()),
        error: signal(String::new()),
        retry_path: signal(None),
        selected: signal(Vec::new()),
        anchor: signal(None),
        drag_start: signal(None),
        max_items: max_items_signal,
        double_click: double_click_signal,
        dropping: signal(false),
        confirm_clear: signal(false),
    }
}

pub fn refresh(state: ShelfState) {
    let items = file_shelf::load(state.max_items.get_untracked(), 0, true);
    sync_visible(state, items);
}

/// Adds paths from the host's WM_DROPFILES; only existing absolute paths survive.
#[cfg(feature = "embedded")]
pub fn add_dropped(state: ShelfState, paths: Vec<String>) {
    let next = file_shelf::add_paths(state.items.get_untracked(), &paths, state.max_items.get_untracked());
    store(state, next);
}

fn filter_items(items: &[file_shelf::Item], query: &str) -> Vec<file_shelf::Item> {
    let needle = file_shelf::path_key(query.trim());
    if needle.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            file_shelf::path_key(&item.name).contains(&needle)
                || file_shelf::path_key(&item.path).contains(&needle)
        })
        .cloned()
        .collect()
}

fn sync_visible(state: ShelfState, items: Vec<file_shelf::Item>) {
    state.visible.set(filter_items(&items, &state.query.get_untracked()));
    state.items.set(items);
}

fn store(state: ShelfState, mut items: Vec<file_shelf::Item>) {
    file_shelf::refresh_presence(&mut items);
    match file_shelf::save(&items) {
        Ok(()) => {
            sync_visible(state, items);
            state.error.set(String::new());
        }
        Err(error) => state.error.set(error),
    }
}

pub fn set_query(state: ShelfState, query: String) {
    state.query.set(query);
    state
        .visible
        .set(filter_items(&state.items.get_untracked(), &state.query.get_untracked()));
}

fn copy_path(state: ShelfState, item: &file_shelf::Item) {
    match file_shelf::copy_text(&item.path) {
        Ok(()) => {
            state.error.set(String::new());
            state.retry_path.set(None);
        }
        Err(error) => {
            state.error.set(error);
            state.retry_path.set(Some(item.path.clone()));
        }
    }
}

fn retry_copy(state: ShelfState) {
    let Some(path) = state.retry_path.get_untracked() else {
        return;
    };
    match file_shelf::copy_text(&path) {
        Ok(()) => {
            state.error.set(String::new());
            state.retry_path.set(None);
        }
        Err(error) => state.error.set(error),
    }
}

fn open_item(state: ShelfState, item: &file_shelf::Item) {
    if item.missing || item.unreachable {
        state.error.set(nsh_core::t!("island.shelf_unavailable").to_string());
        return;
    }
    if let Err(error) = file_shelf::open(item) {
        state.error.set(error);
    }
}

fn reveal_item(state: ShelfState, item: &file_shelf::Item) {
    if item.missing || item.unreachable {
        state.error.set(nsh_core::t!("island.shelf_unavailable").to_string());
        return;
    }
    if let Err(error) = file_shelf::reveal(item) {
        state.error.set(error);
    }
}

#[cfg(feature = "embedded")]
pub fn drag_finished(state: ShelfState, result: Result<(), String>) {
    match result {
        Ok(()) => state.error.set(String::new()),
        Err(error) => state.error.set(error),
    }
}

fn start_drag(state: ShelfState, id: &str) {
    let selected = state.selected.get_untracked();
    let ids = if selected.iter().any(|selected| selected == id) {
        selected
    } else {
        vec![id.to_string()]
    };
    let paths: Vec<String> = state
        .items
        .get_untracked()
        .into_iter()
        .filter(|item| ids.contains(&item.id))
        .map(|item| item.path)
        .filter(|path| std::path::Path::new(path).exists())
        .collect();
    if paths.is_empty() {
        state.error.set(nsh_core::t!("island.shelf_unavailable").to_string());
        return;
    }
    if let Err(error) = crate::request_file_drag(paths) {
        state.error.set(error);
    }
}

fn remove_item(state: ShelfState, id: &str) {
    let mut items = state.items.get_untracked();
    file_shelf::remove(&mut items, id);
    store(state, items);
    state.selected.set(state.selected.get_untracked().into_iter().filter(|selected| selected != id).collect());
}

fn toggle_pin(state: ShelfState, id: &str) {
    let mut items = state.items.get_untracked();
    file_shelf::toggle_pin(&mut items, id);
    store(state, items);
}

pub(crate) fn clear(state: ShelfState) {
    let mut items = state.items.get_untracked();
    file_shelf::clear(&mut items);
    store(state, items);
    state.selected.set(Vec::new());
    state.anchor.set(None);
    state.confirm_clear.set(false);
}

fn is_selected(state: ShelfState, id: &str) -> bool {
    state.selected.get().iter().any(|selected| selected == id)
}

fn next_selection(
    visible: &[String],
    current: Vec<String>,
    anchor: Option<&str>,
    id: &str,
    ctrl: bool,
    shift: bool,
) -> Vec<String> {
    if shift
        && let Some(anchor) = anchor
        && let (Some(from), Some(to)) = (visible.iter().position(|value| value == anchor), visible.iter().position(|value| value == id))
    {
        let (start, end) = if from <= to { (from, to) } else { (to, from) };
        return visible[start..=end].to_vec();
    }
    if ctrl {
        let mut next = current;
        if next.iter().any(|selected| selected == id) {
            next.retain(|selected| selected != id);
        } else {
            next.push(id.to_string());
            next.sort_by_key(|selected| visible.iter().position(|value| value == selected).unwrap_or(usize::MAX));
        }
        return next;
    }
    vec![id.to_string()]
}

fn selection_for(state: ShelfState, id: &str, event: &nsh_core::PressEvent) -> Vec<String> {
    let visible: Vec<String> = state.visible.get_untracked().into_iter().map(|item| item.id).collect();
    next_selection(
        &visible,
        state.selected.get_untracked(),
        state.anchor.get_untracked().as_deref(),
        id,
        event.modifiers.ctrl,
        event.modifiers.shift,
    )
}
fn press(state: ShelfState, item: file_shelf::Item, event: &nsh_core::PressEvent) {
    if event.clicks >= 2 {
        if state.double_click.get_untracked() == "reveal" {
            reveal_item(state, &item);
        } else {
            open_item(state, &item);
        }
        return;
    }
    let next = selection_for(state, &item.id, event);
    state.selected.set(next);
    if !event.modifiers.shift {
        state.anchor.set(Some(item.id));
    }
}

/// Tauri's shelf page (`FileShelfPanel.css`): a 12px frame around one surface, files sitting
/// straight on it — four 118px tiles while there is room, two columns of 44px rows past four —
/// and one 28px bar under them (`FileShelfBar.css`).
pub fn panel(state: ShelfState) -> impl IntoElement {
    let tiles = move || state.items.get().len() <= 4;
    view()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .flex_col()
        .gap(px(theme::SPACE_MD))
        .p(px(12.0))
        .pb(px(10.0))
        .rounded(px(theme::PANEL_RADIUS))
        .border(px(1.0))
        .border_color(move || {
            if state.dropping.get() {
                Color::rgba(248, 246, 240, 128)
            } else {
                theme::WHITE_A09
            }
        })
        .bg(theme::PAGE_SURFACE)
        .child(when(move || !state.error.get().is_empty(), move || {
            view()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_SM))
                .child(
                    text(move || state.error.get())
                        .flex_1()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(theme::WARNING_SOFT),
                )
                .child(when(move || state.retry_path.get().is_some(), move || {
                    text(move || nsh_core::t!("island.shelf_retry"))
                        .text_size(px(12.0))
                        .text_color(theme::ACCENT)
                        .hover(|s| s.underline())
                        .on_press(move || retry_copy(state))
                }))
        }))
        .child(when(move || state.items.get().is_empty(), move || empty(state)))
        .child(when(
            move || !state.items.get().is_empty() && state.visible.get().is_empty(),
            move || {
                view().flex_1().min_h(px(0.0)).w_full().items_center().justify_center().child(
                    text(move || nsh_core::t!("island.shelf_no_match"))
                        .text_size(px(12.0))
                        .text_color(theme::TEXT_3),
                )
            },
        ))
        .child(when(move || !state.visible.get().is_empty(), move || {
            scroll()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .child(
                    view()
                        .grid()
                        .transition_opacity()
                        .duration(140.0)
                        .opacity(move || if state.dropping.get() { 0.12_f32 } else { 1.0_f32 })
                        .w_full()
                        .grid_template_columns(move || {
                            if tiles() {
                                "repeat(4, minmax(0, 1fr))"
                            } else {
                                "repeat(2, minmax(0, 1fr))"
                            }
                        })
                        .gap_x(px(theme::SPACE_XS))
                        .gap_y(move || px(if tiles() { theme::SPACE_XS } else { 6.0 }))
                        // `.shelf-item-arrive`: the files rise in one after another.
                        .child(each(state.visible, |item| item.id.clone(), move |item, index| {
                            let delay = (index.get().min(8) * 30) as u64;
                            crate::ui::motion::enter(
                                item_card(state, item.get(), tiles()),
                                0.0,
                                6.0,
                                theme::SHELF_ARRIVE_MS,
                                delay,
                            )
                        }))
                        .child(when(
                            move || tiles() && state.items.get().len() < 4 && state.query.get().is_empty(),
                            move || slot(),
                        )),
                )
        }))
        .child(bar(state))
}

/// The line under the files: search once there are many, what the page does, and clear.
fn bar(state: ShelfState) -> impl IntoElement {
    view()
        .flex_shrink(0.0)
        .h(px(28.0))
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_MD))
        .child(when(
            move || state.items.get().len() > 4 || !state.query.get().is_empty(),
            move || search_field(state),
        ))
        .child(
            text(move || nsh_core::t!("island.shelf_count", count = state.items.get().len()))
                .flex_1()
                .truncate()
                .text_size(px(11.0))
                .text_color(theme::TEXT_3),
        )
        .child(add_button())
        .child(when(move || !state.items.get().is_empty(), move || {
            view()
                .h(px(28.0))
                .px(px(6.0))
                .items_center()
                .justify_center()
                .rounded(px(theme::CORNER_MD))
                .text_size(px(11.0))
                .text_color(move || {
                    if state.confirm_clear.get() {
                        theme::WARNING_SOFT
                    } else {
                        theme::TEXT_2
                    }
                })
                .hover(|s| s.bg(theme::WHITE_A10).text_color(white()))
                .on_press(move || {
                    if state.confirm_clear.get_untracked() {
                        clear(state);
                    } else {
                        state.confirm_clear.set(true);
                    }
                })
                .child(text(move || {
                    if state.confirm_clear.get() {
                        nsh_core::t!("island.shelf_confirm_clear")
                    } else {
                        nsh_core::t!("island.shelf_clear")
                    }
                }))
        }))
}

/// `.shelf-search`: 168×28 over a white-4% fill, a 14px mark column, 12px text.
fn search_field(state: ShelfState) -> impl IntoElement {
    view()
        .w(px(168.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_SM))
        .pl(px(10.0))
        .pr(px(6.0))
        .rounded(px(theme::CORNER_MD))
        .bg(theme::WHITE_A04)
        .border(px(1.0))
        .border_color(theme::WHITE_A08)
        .focus_within(|s| s.border_color(Color::rgba(248, 246, 240, 72)))
        .child(
            view()
                .w(px(14.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .text_color(theme::TEXT_3)
                .child(crate::ui::widgets::icon(crate::ui::icons::SEARCH, 14.0)),
        )
        .child(
            input()
                .flex_1()
                .value(move || state.query.get())
                .placeholder(move || nsh_core::t!("island.shelf_search"))
                .placeholder_color(theme::TEXT_PLACEHOLDER)
                .text_color(theme::TEXT_1)
                .text_size(px(12.0))
                .on_change(move |text: &str| set_query(state, text.to_string())),
        )
        .child(when(move || !state.query.get().is_empty(), move || {
            view()
                .w(px(20.0))
                .h(px(20.0))
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(px(10.0))
                .text_color(theme::TEXT_2)
                .hover(|s| s.bg(theme::WHITE_A10).text_color(white()))
                .on_press(move || set_query(state, String::new()))
                .child(crate::ui::widgets::icon(crate::ui::icons::X, 12.0))
        }))
}

/// The open place the picker button gives the bar: no label, just the plus.
fn add_button() -> impl IntoElement {
    view()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .text_color(theme::TEXT_2)
        .hover(|s| s.bg(theme::WHITE_A10).text_color(white()))
        .on_press(crate::request_file_pick)
        .child(crate::ui::widgets::icon(crate::ui::icons::PLUS, 14.0))
}

/// `.shelf-empty`: three files fanned out beside two lines, straight on the panel.
fn empty(state: ShelfState) -> impl IntoElement {
    view()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(22.0))
        .px(px(24.0))
        .child(
            view()
                .w(px(88.0))
                .h(px(56.0))
                .flex_shrink(0.0)
                .child(
                    view()
                        .absolute()
                        .left(px(28.0))
                        .top(px(6.0))
                        .w(px(32.0))
                        .h(px(40.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::CORNER_XS))
                        .bg(Color::rgba(42, 42, 48, 255))
                        .border(px(1.0))
                        .border_color(theme::WHITE_A10)
                        .rotate(Radians(-std::f32::consts::FRAC_PI_8))
                        .translate_x(px(-22.0))
                        .translate_y(px(5.0))
                        .text_color(theme::FILE_IMAGE)
                        .child(crate::ui::widgets::icon(crate::ui::icons::FILE_TEXT, 14.0)),
                )
                .child(
                    view()
                        .absolute()
                        .left(px(28.0))
                        .top(px(6.0))
                        .w(px(32.0))
                        .h(px(40.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::CORNER_XS))
                        .bg(Color::rgba(42, 42, 48, 255))
                        .border(px(1.0))
                        .border_color(theme::WHITE_A10)
                        .rotate(Radians(std::f32::consts::FRAC_PI_8))
                        .translate_x(px(22.0))
                        .translate_y(px(5.0))
                        .text_color(theme::FILE_DOCUMENT)
                        .child(crate::ui::widgets::icon(crate::ui::icons::FILE_TEXT, 14.0)),
                )
                .child(
                    view()
                        .absolute()
                        .left(px(28.0))
                        .top(px(6.0))
                        .w(px(32.0))
                        .h(px(40.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::CORNER_XS))
                        .bg(Color::rgba(51, 51, 58, 255))
                        .border(px(1.0))
                        .border_color(theme::WHITE_A10)
                        .text_color(theme::TEXT_2)
                        .child(crate::ui::widgets::icon(crate::ui::icons::FILE_TEXT, 14.0)),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap(px(5.0))
                .child(
                    text(move || {
                        if state.dropping.get() {
                            nsh_core::t!("island.shelf_drop_hint")
                        } else {
                            nsh_core::t!("island.shelf_empty")
                        }
                    })
                    .text_size(px(theme::BODY_SIZE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::TEXT_1),
                )
                .child(
                    text(move || nsh_core::t!("island.shelf_empty_note"))
                        .text_size(px(11.5))
                        .text_color(theme::TEXT_3),
                ),
        )
}

/// `.shelf-slot`: an open place on the shelf — no frame, just a quiet plus.
fn slot() -> impl IntoElement {
    view()
        .w_full()
        .h(px(118.0))
        .items_center()
        .justify_center()
        .gap(px(theme::SPACE_SM))
        .flex_col()
        .text_color(Color::rgba(248, 246, 240, 77))
        .child(crate::ui::widgets::icon(crate::ui::icons::PLUS, 16.0))
        .child(
            text(move || nsh_core::t!("island.shelf_slot"))
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .on_press(crate::request_file_pick)
}

/// One file. A tile is 118px tall with a 48px picture over the name; a row is 44px with a 28px
/// picture beside the name over its size. Neither draws a card of its own.
fn item_card(state: ShelfState, item: file_shelf::Item, tile: bool) -> impl IntoElement {
    let press_item = item.clone();
    let badge_text = file_shelf::badge(&item);
    let selected_bg = item.id.clone();
    let selected_hover = item.id.clone();
    let meta = if item.missing {
        nsh_core::t!("island.shelf_missing").to_string()
    } else if item.unreachable {
        nsh_core::t!("island.shelf_unreachable").to_string()
    } else if item.is_dir {
        nsh_core::t!("island.shelf_folder").to_string()
    } else {
        file_shelf::format_size(item.size)
    };
    let is_dir = item.is_dir;
    let bad = item.missing || item.unreachable;
    let preview = file_shelf_media::thumbnail(&item.path)
        .or_else(|| file_shelf_media::icon(&item.path, item.is_dir, !bad));
    let drag_id = item.id.clone();
    let drag_id2 = drag_id.clone();
    let picture = if let Some(url) = preview {
        view()
            .w(if tile { px(48.0) } else { px(28.0) })
            .h(if tile { px(48.0) } else { px(28.0) })
            .flex_shrink(0.0)
            .overflow_hidden()
            .rounded(px(if tile { theme::CORNER_MD } else { theme::CORNER_SM }))
            .bg(theme::WHITE_A06)
            .child(
                image(url)
                    .w(if tile { px(48.0) } else { px(28.0) })
                    .h(if tile { px(48.0) } else { px(28.0) })
                    .object_fit(ResizeMode::Cover),
            )
    } else {
        view()
            .w(if tile { px(48.0) } else { px(28.0) })
            .h(if tile { px(48.0) } else { px(28.0) })
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .rounded(px(if tile { theme::CORNER_MD } else { theme::CORNER_SM }))
            .bg(file_tint(&item))
            .child(
                text(badge_text)
                    .text_size(px(if tile { 11.0 } else { 9.0 }))
                    .font_weight(FontWeight::BOLD)
                    .text_color(move || {
                        if is_dir {
                            theme::FILE_FOLDER
                        } else {
                            theme::FILE_DOCUMENT
                        }
                    }),
            )
    };
    let (stem, ext) = split_name(&item.name);
    let name = stem;
    let name_ext = ext;
    let picture = view()
        .flex_shrink(0.0)
        .group_hover(|s| s.translate_y(px(if tile { -2.0 } else { -1.0 })))
        .transition_transform()
        .duration(160.0)
        .opacity(if bad { 0.5_f32 } else { 1.0_f32 })
        .grayscale(if bad { 1.0_f32 } else { 0.0_f32 })
        .child(picture);
    let press_wrap = view()
        .w_full()
        .h_full()
        .min_w(px(0.0))
        .on_press(move |event: &nsh_core::PressEvent| press(state, press_item.clone(), event))
        .on_press_down(move |event: &nsh_core::PressEvent| {
            state.drag_start.set(Some((drag_id.clone(), event.position.x.0, event.position.y.0)));
        })
        .on_mouse_move(move |event: &nsh_core::MouseEvent| {
            if event.pressed_button.is_none() {
                return;
            }
            let Some((id, x, y)) = state.drag_start.get_untracked() else {
                return;
            };
            if id != drag_id2 {
                return;
            }
            if (event.position.x.0 - x).hypot(event.position.y.0 - y) < 6.0 {
                return;
            }
            state.drag_start.set(None);
            start_drag(state, &drag_id2);
        })
        .on_press_up(move |_event: &nsh_core::PressEvent| {
            state.drag_start.set(None);
        });
    let press_wrap = if tile {
        press_wrap
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .pt(px(16.0))
            .px(px(10.0))
            .child(picture)
            .child(name_line(name, name_ext, 12.0, bad, false))
            .child(
                view()
                    .relative()
                    .w_full()
                    .h(px(16.0))
                    .items_center()
                    .justify_center()
                    .child(
                        text(meta)
                            .truncate()
                            .text_size(px(11.0))
                            .text_color(if bad { theme::WARNING_SOFT } else { theme::TEXT_3 })
                            .group_hover(|s| s.opacity(0.0)),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .justify_center()
                            .opacity(0.0)
                            .group_hover(|s| s.opacity(1.0))
                            .child(action_row(state, item.clone())),
                    ),
            )
            .into_element()
    } else {
        press_wrap
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .pl(px(8.0))
            .pr(px(10.0))
            .child(picture)
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_col()
                    .gap(px(1.0))
                    .child(name_line(name, name_ext, 12.5, bad, true))
                    .child(
                        text(meta)
                            .truncate()
                            .text_size(px(11.0))
                            .text_color(if bad { theme::WARNING_SOFT } else { theme::TEXT_3 }),
                    ),
            )
            .into_element()
    };
    let card = view()
        .w_full()
        .min_w(px(0.0))
        .h(if tile { px(118.0) } else { px(44.0) })
        .group()
        .rounded(px(theme::CORNER_XS))
        .bg(move || {
            if is_selected(state, &selected_bg) {
                theme::WHITE_A10
            } else {
                Color::rgba(0, 0, 0, 0)
            }
        })
        .transition()
        .duration(140.0)
        .hover(move |s| {
            s.bg(if is_selected(state, &selected_hover) {
                theme::WHITE_A10
            } else {
                theme::WHITE_A06
            })
        })
        .child(press_wrap);
    if tile {
        card.into_element()
    } else {
        card.child(
            view()
                .pr(px(10.0))
                .opacity(0.0)
                .group_hover(|s| s.opacity(1.0))
                .child(action_row(state, item)),
        )
        .into_element()
    }
}

/// The file-type tint behind a name when there is no thumbnail or Explorer icon.
fn file_tint(item: &file_shelf::Item) -> Color {
    let ext = item
        .path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "doc" | "docx" | "pdf" | "txt" | "md" => Color::rgba(127, 178, 255, 36),
        "xls" | "xlsx" | "csv" => Color::rgba(95, 211, 141, 36),
        "ppt" | "pptx" => Color::rgba(255, 159, 90, 36),
        "zip" | "7z" | "rar" => Color::rgba(233, 180, 76, 36),
        "mp3" | "wav" | "flac" => Color::rgba(195, 162, 255, 36),
        "mp4" | "mov" | "mkv" => Color::rgba(255, 143, 184, 36),
        "png" | "jpg" | "jpeg" | "gif" | "webp" => Color::rgba(255, 179, 127, 36),
        "rs" | "ts" | "tsx" | "js" | "py" | "json" => Color::rgba(95, 216, 224, 36),
        "exe" | "lnk" => Color::rgba(154, 168, 255, 36),
        _ => theme::WHITE_A06,
    }
}

fn action_row(state: ShelfState, item: file_shelf::Item) -> impl IntoElement {
    let pin_id = item.id.clone();
    let pinned = item.pinned;
    let open_target = item.clone();
    let reveal_target = item.clone();
    let copy_target = item.clone();
    let remove_id = item.id.clone();
    let button = move |markup: &'static str| {
        view()
            .w(px(22.0))
            .h(px(22.0))
            .items_center()
            .justify_center()
            .rounded(px(11.0))
            .text_color(theme::TEXT_3)
            .hover(|s| s.bg(theme::WHITE_A16).text_color(white()))
            .child(crate::ui::widgets::icon(markup, 13.0))
    };
    view()
        .flex_shrink(0.0)
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .child(
            button(crate::ui::icons::PIN)
                .text_color(if pinned { theme::ACCENT } else { theme::TEXT_3 })
                .on_press(move || toggle_pin(state, &pin_id)),
        )
        .child(button(crate::ui::icons::EXTERNAL_LINK).on_press(move || open_item(state, &open_target)))
        .child(button(crate::ui::icons::FOLDER_OPEN).on_press(move || reveal_item(state, &reveal_target)))
        .child(button(crate::ui::icons::COPY).on_press(move || copy_path(state, &copy_target)))
        .child(
            button(crate::ui::icons::X)
                .hover(|s| s.bg(theme::WHITE_A16).text_color(theme::DANGER_TEXT))
                .on_press(move || remove_item(state, &remove_id)),
        )
}

/// The name as Tauri draws it: the stem cuts with an ellipsis, the extension always shows, in
/// `--text-2` on the tiles and `--text-3` on the rows.
fn name_line(
    stem: String,
    ext: String,
    size: f32,
    missing: bool,
    inline: bool,
) -> impl IntoElement {
    let row = view()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .gap(px(1.0))
        .child(
            text(stem)
                .truncate()
                .text_size(px(size))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if missing { theme::TEXT_3 } else { theme::TEXT_1 })
                .when(missing, |s| s.line_through()),
        );
    let row = if ext.is_empty() {
        row
    } else {
        row.child(
            text(ext)
                .flex_shrink(0.0)
                .text_size(px(size))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::TEXT_2),
        )
    };
    if inline {
        row
    } else {
        row.justify_center()
    }
}

/// `report.final.pdf` → (`report.final`, `.pdf`); a dotfile keeps its whole name.
fn split_name(name: &str) -> (String, String) {
    match name.rfind('.') {
        Some(index) if index > 0 => (name[..index].to_string(), name[index..].to_string()),
        _ => (name.to_string(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::split_name;
    use super::next_selection;

    #[test]
    fn ctrl_toggles_and_shift_selects_a_visible_range() {
        let visible = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(next_selection(&visible, Vec::new(), None, "a", true, false), vec!["a"]);
        assert_eq!(next_selection(&visible, vec!["a".to_string()], Some("a"), "a", true, false), Vec::<String>::new());
        assert_eq!(next_selection(&visible, Vec::new(), Some("a"), "c", false, true), vec!["a", "b", "c"]);
    }

    /// Tauri draws the stem with an ellipsis and always shows the extension, so the split has to
    /// keep a dotfile whole and leave a trailing dot with the stem.
    #[test]
    fn names_split_into_stem_and_extension() {
        assert_eq!(split_name("report.final.pdf"), ("report.final".into(), ".pdf".into()));
        assert_eq!(split_name("notes.md"), ("notes".into(), ".md".into()));
        assert_eq!(split_name(".env"), (".env".into(), String::new()));
        assert_eq!(split_name("README"), ("README".into(), String::new()));
    }
}
