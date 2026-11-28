//! App-layer motion durations shared by welcome, forms and short feedback.
//!
//! Kept in the 150–280ms band that reads as intentional without lingering.
//! Longer welcome entrance choreography (greeting hold, staged rises) stays
//! local to that surface and only borrows the short fades from here.
//! [`gpui::AnimationExt::with_animation`] already skips when the user has
//! reduce-motion on; callers that drive their own wall clock still check
//! `App::reduce_motion` before mounting decorative motion.

use std::time::Duration;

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
