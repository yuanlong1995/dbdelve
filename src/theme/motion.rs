//! App-layer motion durations shared by welcome, forms and short feedback.
//!
//! Kept in the 150–280ms band that reads as intentional without lingering.
//! Longer welcome entrance choreography (greeting hold, staged rises) stays
//! local to that surface and only borrows the short fades from here.
//! [`gpui::AnimationExt::with_animation`] already skips when the user has
//! reduce-motion on; callers that drive their own wall clock still check
//! `App::reduce_motion` before mounting decorative motion.
//!
//! Tab-strip chip glides stay on the scroller's own curve (`scroller::Shift`);
//! they do not read these durations. Sidebar show and status/toast notices
//! borrow the short fades below.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, ElementId, IntoElement, Styled, ease_out_quint, px};

/// Copy feedback, field logo fades, and other single-shot opacity ticks.
pub const DURATION_FAST: Duration = Duration::from_millis(150);

/// Library-aligned "normal" step (gpui-component's `duration_normal`).
pub const DURATION_NORMAL: Duration = Duration::from_millis(180);

/// Form row reveals and similar settle-ins.
pub const DURATION_SLOW: Duration = Duration::from_millis(220);

/// Upper bound for short feedback; sheet-scale motion stays with the library.
pub const DURATION_EMPHASIS: Duration = Duration::from_millis(280);

/// How far a settle-in row rises while it fades in.
pub const REVEAL_OFFSET_PX: f32 = 4.0;

/// Fade `row` in once over [`DURATION_FAST`]. Pass `animate: false` when the
/// caller has already seen `reduce_motion` (or wants a hard cut). Callers that
/// need a stateful id put `debug_selector` on the div instead of `.id`, so the
/// element stays a plain [`Div`].
pub fn fade_in(row: Div, id: impl Into<ElementId>, animate: bool) -> gpui::AnyElement {
    if !animate {
        return row.into_any_element();
    }
    row.with_animation(id, Animation::new(DURATION_FAST), |row, delta| {
        row.opacity(delta)
    })
    .into_any_element()
}

/// Fade and rise a few pixels, matching form tunnel reveals. Used for the
/// settings sheet and the sidebar when they mount.
pub fn settle_in(row: Div, id: impl Into<ElementId>, animate: bool) -> gpui::AnyElement {
    if !animate {
        return row.into_any_element();
    }
    let offset = REVEAL_OFFSET_PX;
    row.relative()
        .with_animation(
            id,
            Animation::new(DURATION_NORMAL).with_easing(ease_out_quint()),
            move |row, delta| row.opacity(delta).top(px(-offset * (1. - delta))),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_stay_in_the_restrained_band() {
        assert_eq!(DURATION_FAST.as_millis(), 150);
        assert_eq!(DURATION_NORMAL.as_millis(), 180);
        assert_eq!(DURATION_SLOW.as_millis(), 220);
        assert_eq!(DURATION_EMPHASIS.as_millis(), 280);
        assert!(DURATION_FAST < DURATION_NORMAL);
        assert!(DURATION_NORMAL < DURATION_SLOW);
        assert!(DURATION_SLOW < DURATION_EMPHASIS);
    }
}
