//! Entrance and exit motion.
//!
//! `nsh-core` has no keyframes, but a transition still runs on a node that is *mounted* in its
//! start state and switched to its end state afterwards. Mount time is the element's first
//! `on_layout` — a timer started when the element is *built* would have expired long before the
//! page is ever shown, so the flip has to hang off the layout event.
//!
//! Exit is the same run backwards plus a delayed unmount: set the signal to its start state, wait
//! out the duration, then drop the node.

use std::time::Duration;

use nsh_core::prelude::*;

/// `false` while the node sits in its start state, `true` once the transition should run.
fn mounted_signal() -> (Signal<bool>, std::rc::Rc<std::cell::Cell<bool>>) {
    (signal(false), std::rc::Rc::new(std::cell::Cell::new(false)))
}

/// Mount `content` faded/slid in, then settle it: the `@keyframes` entrance of the Tauri pages.
pub fn enter(
    content: impl IntoElement + 'static,
    from_opacity: f32,
    from_y: f32,
    duration_ms: f32,
    delay_ms: u64,
) -> impl IntoElement {
    let (shown, scheduled) = mounted_signal();
    view()
        .w_full()
        .min_w(px(0.0))
        .opacity(move || if shown.get() { 1.0 } else { from_opacity })
        .translate_y(move || if shown.get() { px(0.0) } else { px(from_y) })
        .transition_opacity()
        .transition_transform()
        .duration(duration_ms)
        // The first layout is the element appearing; the flip happens after it, so the transition
        // has a start state to run from.
        .on_layout(move |_: &nsh_core::Bounds<nsh_core::Points>| {
            if scheduled.replace(true) {
                return;
            }
            spawn(async move {
                if delay_ms > 0 {
                    timer(Duration::from_millis(delay_ms)).await;
                }
                shown.set(true);
            });
        })
        .child(content)
}
