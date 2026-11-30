//! QQ notification panel backed by the fixture toast pipeline.

use std::{cell::RefCell, sync::mpsc, thread, time::Duration};

use nsh_core::{element::scroll, prelude::*, LineHeight};

use crate::ui::theme;
use crate::qq::{self, Notification, Snapshot, Status};

enum Command {
    Enabled(bool),
    Clear,
    Poll,
}

thread_local! {
    static COMMANDS: RefCell<Option<mpsc::Sender<Command>>> = const { RefCell::new(None) };
    static SNAPSHOTS: RefCell<Option<mpsc::Receiver<Snapshot>>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
pub struct QqState {
    pub snapshot: Signal<Snapshot>,
    pub items: Signal<Vec<Notification>>,
}

fn send(command: Command) {
    COMMANDS.with(|slot| {
        if let Some(sender) = slot.borrow().as_ref() {
            let _ = sender.send(command);
        }
    });
}

fn apply(state: QqState, snapshot: Snapshot) {
    state.items.set(snapshot.items.clone());
    state.snapshot.set(snapshot);
}

fn drain(state: QqState) {
    SNAPSHOTS.with(|slot| {
        if let Some(receiver) = slot.borrow().as_ref() {
            while let Ok(snapshot) = receiver.try_recv() {
                apply(state, snapshot);
            }
        }
    });
}

pub fn start(enabled: Signal<bool>) -> QqState {
    let snapshot = signal(Snapshot::default());
    let items = signal(Vec::new());
    let (command_tx, command_rx) = mpsc::channel();
    let (snapshot_tx, snapshot_rx) = mpsc::channel();
    COMMANDS.with(|slot| *slot.borrow_mut() = Some(command_tx));
    SNAPSHOTS.with(|slot| *slot.borrow_mut() = Some(snapshot_rx));
    let initial = enabled.get_untracked();
    thread::spawn(move || {
        let mut service = qq::Service::new(initial);
        let _ = snapshot_tx.send(service.snapshot());
        loop {
            match command_rx.recv_timeout(Duration::from_secs(1)) {
                Ok(Command::Enabled(on)) => {
                    service.set_enabled(on);
                    let _ = snapshot_tx.send(service.poll());
                }
                Ok(Command::Clear) => {
                    service.clear();
                    let _ = snapshot_tx.send(service.snapshot());
                }
                Ok(Command::Poll) => {
                    let _ = snapshot_tx.send(service.poll());
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let _ = snapshot_tx.send(service.poll());
                }
            }
        }
    });
    let state = QqState { snapshot, items };
    effect(move || send(Command::Enabled(enabled.get())));
    set_interval(Duration::from_millis(250), move || drain(state));
    state
}

fn open(state: QqState) {
    if let Err(error) = qq::open_qq() {
        let mut snapshot = state.snapshot.get_untracked();
        snapshot.error = Some(error);
        state.snapshot.set(snapshot);
    }
}

fn clear(_state: QqState) {
    send(Command::Clear);
}

fn retry(_state: QqState) {
    send(Command::Poll);
}

fn status_label(status: Status) -> String {
    match status {
        Status::Disabled => t!("island.qq_disabled"),
        Status::Waiting => t!("island.qq_waiting"),
        Status::NotRunning => t!("island.qq_not_running"),
        Status::Listening => t!("island.qq_listening"),
        Status::PermissionDenied => t!("island.qq_permission_denied"),
        Status::PermissionRequired => t!("island.qq_permission_required"),
        Status::Error => t!("island.qq_error"),
    }
}

/// `.qq-panel`: a 46px header over a hairline, then one row per notification — a 13px title over
/// its 12px body, a hairline between rows, and a quiet fill under the pointer.
pub fn panel(state: QqState, _dark: Signal<bool>) -> impl IntoElement {
    let needs_retry = move || {
        matches!(
            state.snapshot.get().status,
            Status::NotRunning | Status::Error | Status::PermissionDenied | Status::PermissionRequired
        )
    };
    view()
        .w_full()
        .min_w(px(0.0))
        .flex_col()
        .child(
            view()
                .w_full()
                .flex_shrink(0.0)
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
                            text(move || t!("island.qq_title"))
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::TEXT_1),
                        ),
                )
                .child(
                    text(move || status_label(state.snapshot.get().status))
                        .truncate()
                        .text_size(px(10.0))
                        .text_color(move || match state.snapshot.get().status {
                            Status::Listening => theme::SUCCESS,
                            Status::Error | Status::PermissionDenied | Status::PermissionRequired => theme::WARNING,
                            _ => theme::TEXT_3,
                        }),
                )
                .child(view().flex_1())
                .child(when(
                    move || matches!(
                        state.snapshot.get().status,
                        Status::PermissionDenied | Status::PermissionRequired
                    ),
                    move || header_button(crate::ui::icons::SETTINGS, move || qq::request_access()),
                ))
                .child(header_button(crate::ui::icons::EXTERNAL_LINK, move || open(state)))
                .child(when(needs_retry, move || {
                    header_button(crate::ui::icons::REFRESH_CW, move || retry(state))
                }))
                .child(header_button(crate::ui::icons::X, move || clear(state))),
        )
        .child(when(
            move || state.snapshot.get().error.is_some(),
            move || {
                text(move || state.snapshot.get().error.clone().unwrap_or_default())
                    .w_full()
                    .flex_shrink(0.0)
                    .truncate()
                    .pt(px(6.0))
                    .text_size(px(11.0))
                    .text_color(theme::WARNING)
            },
        ))
        .child(when(move || state.items.get().is_empty(), move || {
            // `.qq-panel__empty`: the mark, then one quiet line.
            view()
                .w_full()
                .min_h(px(120.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(theme::SPACE_MD))
                .p(px(16.0))
                .text_color(theme::TEXT_3)
                .child(crate::ui::widgets::icon(crate::ui::icons::MESSAGE_CIRCLE, 36.0))
                .child(
                    text(move || t!("island.qq_empty"))
                        .text_size(px(12.0))
                        .text_color(theme::TEXT_3),
                )
        }))
        .child(when(move || !state.items.get().is_empty(), move || {
            scroll().flex_1().min_h(px(0.0)).w_full().child(
                view()
                    .w_full()
                    .flex_col()
                    .child(each(state.items, |item| item.id.clone(), move |item, _| {
                        qq_row(state, item)
                    })),
            )
        }))
}

/// `.qq-panel__item`: a 13px title over a 12px body, a hairline under it, a quiet fill on hover.
fn qq_row(state: QqState, item: ReadSignal<Notification>) -> impl IntoElement {
    let title = item.clone();
    let body = item.clone();
    view()
        .w_full()
        .flex_col()
        .py(px(13.0))
        .px(px(8.0))
        .gap(px(2.0))
        .rounded(px(theme::CORNER_MD))
        .border_b(px(1.0))
        .border_color(theme::WHITE_A06)
        .hover(|s| s.bg(theme::WHITE_A04))
        .on_press(move || open(state))
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_MD))
                .child(
                    text(move || title.get().title)
                        .flex_1()
                        .truncate()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::TEXT_1),
                ),
        )
        .child(when(move || !body.get().body.is_empty(), move || {
            text(move || body.get().body)
                .w_full()
                .truncate()
                .text_size(px(12.0))
                .line_height(LineHeight::Multiple(1.45))
                .text_color(theme::TEXT_3)
        }))
}

/// `.qq-panel__actions .icon-button`: 28px, no fill until the pointer arrives.
fn header_button(markup: &'static str, press: impl Fn() + 'static) -> impl IntoElement {
    view()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(px(theme::CORNER_MD))
        .text_color(theme::TEXT_3)
        .hover(|s| s.bg(theme::WHITE_A08).text_color(white()))
        .on_press(press)
        .child(crate::ui::widgets::icon(markup, 15.0))
}
