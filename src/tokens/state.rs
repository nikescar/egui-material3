//! State layers: the translucent overlay that shows hover, focus, press
//! and drag.
//!
//! Opacities from Compose's `StateLayerTokens.kt` (hover 0.08, focus 0.10,
//! pressed 0.10, dragged 0.16) and the disabled opacities that every
//! component token file repeats (`FilledButtonTokens.DisabledContainerOpacity`
//! 0.1, `DisabledLabelTextOpacity` 0.38). The layer is painted over the
//! container and under the content, in the content colour.
//!
//! # Animation
//!
//! [`animate_state_layer`] fades the layer in and out as Compose's
//! `StateLayer` does (`material-ripple` `Ripple.kt` on androidx-main,
//! `incomingStateLayerAnimationSpecFor` and
//! `outgoingStateLayerAnimationSpecFor`, all `LinearEasing`): hover in
//! 15 ms and out 15 ms (`DefaultTweenSpec`), focus in 45 ms and out 15 ms,
//! drag in 45 ms and out 150 ms. Entering a state uses that state's
//! incoming spec, whether from no state or from another one; going back to
//! no state uses the old state's outgoing spec.
//!
//! Compose has no pressed state layer: a press is a ripple (see
//! [`crate::paint::paint_ripple`]). Where this crate shows a press as a
//! layer (widgets without a ripple, and every widget under reduced motion)
//! it fades on the ripple's own timings (`RippleAnimation.kt`
//! `FadeInDuration` 75 ms, `FadeOutDuration` 150 ms, `LinearEasing`).
//! With [reduced motion](super::motion#reduced-motion) the layer snaps.

use std::time::Duration;

/// `StateLayerTokens.HoverOpacity`.
pub const HOVER_OPACITY: f32 = 0.08;
/// `StateLayerTokens.FocusOpacity`.
pub const FOCUS_OPACITY: f32 = 0.10;
/// `StateLayerTokens.PressedOpacity`.
pub const PRESSED_OPACITY: f32 = 0.10;
/// `StateLayerTokens.DraggedOpacity`.
pub const DRAGGED_OPACITY: f32 = 0.16;
/// `DisabledLabelTextOpacity` / `DisabledIconOpacity`: disabled content.
pub const DISABLED_CONTENT_OPACITY: f32 = 0.38;
/// `DisabledContainerOpacity`: a disabled container.
pub const DISABLED_CONTAINER_OPACITY: f32 = 0.10;

/// The interaction state of a widget, for choosing a state-layer opacity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InteractionState {
    /// The pointer is over the widget.
    pub hovered: bool,
    /// The widget has keyboard focus.
    pub focused: bool,
    /// The widget is being pressed.
    pub pressed: bool,
    /// The widget is being dragged.
    pub dragged: bool,
}

impl InteractionState {
    /// Reads the state from a response. A disabled response has none.
    pub fn from_response(response: &egui::Response) -> Self {
        if !response.enabled() {
            return Self::default();
        }
        Self {
            hovered: response.hovered(),
            focused: response.has_focus(),
            pressed: response.is_pointer_button_down_on(),
            dragged: response.dragged() && response.drag_delta() != egui::Vec2::ZERO,
        }
    }

    /// The state-layer opacity: the strongest active state wins (dragged,
    /// then pressed, then focused, then hovered), or 0 when idle.
    pub fn opacity(self) -> f32 {
        if self.dragged {
            DRAGGED_OPACITY
        } else if self.pressed {
            PRESSED_OPACITY
        } else if self.focused {
            FOCUS_OPACITY
        } else if self.hovered {
            HOVER_OPACITY
        } else {
            0.0
        }
    }
}

impl InteractionState {
    /// This state without the press: what the state layer shows beside a
    /// ripple, which shows the press itself.
    pub fn without_press(self) -> Self {
        Self {
            pressed: false,
            ..self
        }
    }
}

/// Which state a state layer is showing: the strongest active one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Layer {
    #[default]
    None,
    Hovered,
    Focused,
    Pressed,
    Dragged,
}

impl Layer {
    fn of(state: InteractionState) -> Self {
        if state.dragged {
            Layer::Dragged
        } else if state.pressed {
            Layer::Pressed
        } else if state.focused {
            Layer::Focused
        } else if state.hovered {
            Layer::Hovered
        } else {
            Layer::None
        }
    }

    /// Fading in to this state (`incomingStateLayerAnimationSpecFor`).
    fn incoming(self) -> Duration {
        match self {
            Layer::None | Layer::Hovered => DEFAULT_TWEEN,
            Layer::Focused | Layer::Dragged => FOCUS_DRAG_IN,
            Layer::Pressed => RIPPLE_FADE_IN,
        }
    }

    /// Fading out of this state to none (`outgoingStateLayerAnimationSpecFor`).
    fn outgoing(self) -> Duration {
        match self {
            Layer::None | Layer::Hovered | Layer::Focused => DEFAULT_TWEEN,
            Layer::Dragged => DRAG_OUT,
            Layer::Pressed => RIPPLE_FADE_OUT,
        }
    }
}

/// `Ripple.kt` `DefaultTweenSpec`: `TweenSpec(durationMillis = 15)`, linear.
/// Hover in and out, focus out.
const DEFAULT_TWEEN: Duration = Duration::from_millis(15);
/// `Ripple.kt` `incomingStateLayerAnimationSpecFor`: focus and drag fade in
/// over `TweenSpec(durationMillis = 45)`, linear.
const FOCUS_DRAG_IN: Duration = Duration::from_millis(45);
/// `Ripple.kt` `outgoingStateLayerAnimationSpecFor`: a drag fades out over
/// `TweenSpec(durationMillis = 150)`, linear.
const DRAG_OUT: Duration = Duration::from_millis(150);
/// `RippleAnimation.kt` `FadeInDuration`: 75 ms.
pub(crate) const RIPPLE_FADE_IN: Duration = Duration::from_millis(75);
/// `RippleAnimation.kt` `FadeOutDuration`: 150 ms.
pub(crate) const RIPPLE_FADE_OUT: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug)]
struct LayerTween {
    layer: Layer,
    from: f32,
    to: f32,
    start: f64,
    duration: Duration,
}

impl LayerTween {
    fn value(&self, ctx: &egui::Context, now: f64) -> f32 {
        let fraction = super::motion::progress_since(ctx, self.start, now, self.duration);
        self.from + (self.to - self.from) * fraction
    }
}

/// The state-layer opacity of the widget `id` in `state`, fading between
/// states on Compose's timings (see the [module docs](self#animation)).
/// The first call for an `id` returns `state`'s opacity at once, as does
/// every call with [reduced motion](super::motion#reduced-motion).
/// Requests repaints while it fades.
///
/// ```
/// use egui_material3::tokens::state::{animate_state_layer, InteractionState};
///
/// let ctx = egui::Context::default();
/// let id = egui::Id::unique("button");
/// let hovered = InteractionState { hovered: true, ..Default::default() };
/// assert_eq!(animate_state_layer(&ctx, id, hovered), 0.08);
/// ```
pub fn animate_state_layer(ctx: &egui::Context, id: egui::Id, state: InteractionState) -> f32 {
    animate_state_layer_to(ctx, id, state, state.opacity())
}

/// [`animate_state_layer`] towards `opacity` instead of `state`'s own
/// opacity: for layers that are not the standard one (a selected row, a
/// custom overlay opacity). The timing still follows `state`.
pub fn animate_state_layer_to(
    ctx: &egui::Context,
    id: egui::Id,
    state: InteractionState,
    opacity: f32,
) -> f32 {
    let now = ctx.input(|i| i.time);
    let id = id.with("egui_material3::state_layer");
    let layer = Layer::of(state);
    let previous = ctx.data(|d| d.get_temp::<LayerTween>(id));
    let tween = match previous {
        Some(t) if t.layer == layer && (t.to - opacity).abs() <= f32::EPSILON => t,
        Some(t) => {
            let duration = match layer {
                Layer::None => t.layer.outgoing(),
                Layer::Hovered | Layer::Focused | Layer::Pressed | Layer::Dragged => {
                    layer.incoming()
                }
            };
            LayerTween {
                layer,
                from: t.value(ctx, now),
                to: opacity,
                start: now,
                duration,
            }
        }
        None => LayerTween {
            layer,
            from: opacity,
            to: opacity,
            start: now,
            duration: Duration::ZERO,
        },
    };
    ctx.data_mut(|d| d.insert_temp(id, tween));
    tween.value(ctx, now)
}
