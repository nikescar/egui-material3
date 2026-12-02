//! [`MaterialTheme`]: the active theme, stored per egui [`egui::Context`].
//!
//! The theme lives in the context's data (`ctx.data`), so two contexts (two
//! viewports, or two tests running in parallel) can hold different themes.
//! A context that has none set falls back to the process-wide theme that
//! [`crate::theme`] manages, so code written against the old global API
//! keeps working unchanged.
//!
//! # Success and warning colours
//!
//! Material 3 has no success or warning roles (Compose's `ColorScheme` and
//! `ColorSchemeKeyTokens` stop at `error`). Theme Builder adds them as
//! *extended colours*: a fixed design colour harmonised towards the
//! theme's source colour and expanded into a tonal palette
//! ([`crate::color::custom_color`], MCU's `customColor`). [`MaterialTheme::success`]
//! and [`MaterialTheme::warning`] do the same with [`SUCCESS_SEED`] and
//! [`WARNING_SEED`], harmonised towards the theme's `primary`, so status
//! colours follow the theme (and its light or dark mode) instead of being
//! fixed RGB values. [`MaterialTheme::extended`] does it for any colour.

use std::sync::Arc;

use egui::{Color32, Context, Id};

use crate::color::{custom_color, ColorGroup};
use crate::theme::{ContrastLevel, MaterialThemeContext, MaterialThemeFile, ThemeMode};
use crate::tokens::{ColorRole, ColorScheme, LayoutDirection, MotionScheme};

/// The resolved Material 3 theme a widget draws with.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialTheme {
    /// One colour per role.
    pub colors: ColorScheme,
    /// Whether `colors` is a dark scheme.
    pub is_dark: bool,
    /// Standard or Expressive springs.
    pub motion: MotionScheme,
    /// Left-to-right or right-to-left.
    pub layout_direction: LayoutDirection,
    /// The density widgets use when the caller set none: see [`Density`].
    /// Set it with [`MaterialTheme::with_density`].
    pub density: Density,
    /// Multiplies every type-scale size and line height (`1.0` is the
    /// Material scale). Set it with [`MaterialTheme::with_type_scale`], which
    /// clamps it to [`MIN_TYPE_SCALE`]..=[`MAX_TYPE_SCALE`].
    pub type_scale: f32,
}

/// The smallest [`MaterialTheme::type_scale`].
pub const MIN_TYPE_SCALE: f32 = 0.75;
/// The largest [`MaterialTheme::type_scale`].
pub const MAX_TYPE_SCALE: f32 = 1.25;

/// How tightly controls pack: the theme-wide counterpart of a widget's own
/// `.density(..)`, `.dense(..)`, `.compact(..)` or `.small()`.
///
/// A number of steps in `-5..=0`. `0` is Material's default size. Each step
/// below zero takes 4 dp off a control's container height (and its minimum
/// width where Compose does), as Compose's `VisualDensity` does (it stops at
/// `-3`; `-4` and `-5` are the desktop steps text fields already have), and
/// below zero the 48 dp minimum touch target no longer applies. Text
/// fields, number fields and selects keep their own 8 dp-per-step table
/// ([`container_height_for_density`](crate::input::container_height_for_density)).
///
/// A widget's own explicit setting always beats the theme's density.
///
/// ```
/// use egui_material3::Density;
///
/// assert_eq!(Density::new(-9).steps(), -5, "clamped");
/// assert_eq!(Density::new(3).steps(), 0, "never looser than the default");
/// assert_eq!(Density::new(-2).offset(), -8.0, "two steps, 4 dp each");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Density(i8);

impl Density {
    /// The default density, `0`.
    pub const DEFAULT: Density = Density(0);
    /// The densest step, `-5`.
    pub const MIN: i8 = -5;
    /// The least height, in dp, a control keeps however dense the theme is.
    pub const MIN_CONTROL_HEIGHT: f32 = 24.0;
    /// The size change per step, in dp.
    pub const STEP: f32 = 4.0;

    /// A density of `steps`, clamped to `-5..=0`.
    pub const fn new(steps: i8) -> Self {
        Self(if steps < Self::MIN {
            Self::MIN
        } else if steps > 0 {
            0
        } else {
            steps
        })
    }

    /// The number of steps, `-5..=0`.
    pub const fn steps(self) -> i8 {
        self.0
    }

    /// The size change in dp: `4 * steps`, zero or negative.
    pub fn offset(self) -> f32 {
        Self::STEP * f32::from(self.0)
    }

    /// `base` shrunk by this density, never below `floor` (and never
    /// above `base` when `base` is already under `floor`).
    pub fn shrink(self, base: f32, floor: f32) -> f32 {
        (base + self.offset()).max(floor.min(base))
    }
}

impl Default for MaterialTheme {
    fn default() -> Self {
        Self::baseline(false)
    }
}

/// The design colour [`MaterialTheme::success`] harmonises: Material's
/// green 500 (`#4CAF50`). Not a Compose token; Material 3 has no success
/// role.
pub const SUCCESS_SEED: Color32 = Color32::from_rgb(0x4C, 0xAF, 0x50);
/// The design colour [`MaterialTheme::warning`] harmonises: Material's
/// amber 500 (`#FFC107`). Not a Compose token; Material 3 has no warning
/// role.
pub const WARNING_SEED: Color32 = Color32::from_rgb(0xFF, 0xC1, 0x07);

fn clamp_type_scale(scale: f32) -> f32 {
    if scale.is_nan() {
        1.0
    } else {
        scale.clamp(MIN_TYPE_SCALE, MAX_TYPE_SCALE)
    }
}

fn theme_id() -> Id {
    Id::unique("egui_material3::MaterialTheme")
}

impl MaterialTheme {
    /// Compose's baseline scheme, light or dark.
    pub fn baseline(dark: bool) -> Self {
        Self {
            colors: ColorScheme::baseline(dark),
            is_dark: dark,
            motion: MotionScheme::default(),
            layout_direction: LayoutDirection::default(),
            density: Density::DEFAULT,
            type_scale: 1.0,
        }
    }

    /// This theme with `density` as the density of every widget whose
    /// caller set none.
    ///
    /// ```
    /// use egui_material3::{Density, MaterialTheme};
    ///
    /// let ctx = egui::Context::default();
    /// MaterialTheme::set(&ctx, MaterialTheme::baseline(false).with_density(Density::new(-2)));
    /// assert_eq!(MaterialTheme::density_of(&ctx), Density::new(-2));
    /// ```
    #[must_use]
    pub fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// This theme with its type scale set to `scale`, clamped to
    /// [`MIN_TYPE_SCALE`]..=[`MAX_TYPE_SCALE`] (a NaN becomes `1.0`).
    #[must_use]
    pub fn with_type_scale(mut self, scale: f32) -> Self {
        self.type_scale = clamp_type_scale(scale);
        self
    }

    /// The density of `ctx`'s theme (`0` when none is set). Cheap enough
    /// for a widget to call every frame.
    pub fn density_of(ctx: &Context) -> Density {
        ctx.data(|d| d.get_temp::<Arc<MaterialTheme>>(theme_id()))
            .map_or(Density::DEFAULT, |theme| theme.density)
    }

    /// The type scale of `ctx`'s theme (`1.0` when none is set), clamped.
    pub fn type_scale_of(ctx: &Context) -> f32 {
        ctx.data(|d| d.get_temp::<Arc<MaterialTheme>>(theme_id()))
            .map_or(1.0, |theme| theme.scale())
    }

    /// This theme's type scale, clamped to the valid range.
    pub(crate) fn scale(&self) -> f32 {
        clamp_type_scale(self.type_scale)
    }

    /// The steps a widget lays out with: its own `explicit` setting when the
    /// caller made one, else the theme's [`density`](Self::density).
    pub(crate) fn resolve_density(ctx: &Context, explicit: Option<i8>) -> i8 {
        explicit.map_or_else(
            || Self::density_of(ctx).steps(),
            |d| d.clamp(Density::MIN, 0),
        )
    }

    /// A theme from a Theme Builder export, picking the light or dark scheme
    /// at `contrast`. Roles missing from the file keep their baseline value.
    pub fn from_theme_file(file: &MaterialThemeFile, dark: bool, contrast: ContrastLevel) -> Self {
        let context = MaterialThemeContext {
            theme_mode: if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            contrast_level: contrast,
            material_theme: Some(file.clone()),
            dark_mode: dark,
            ..Default::default()
        };
        Self::from_context(&context)
    }

    /// The theme a [`MaterialThemeContext`] describes, at its current
    /// light/dark state.
    pub fn from_context(context: &MaterialThemeContext) -> Self {
        let dark = match context.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::Auto => context.dark_mode,
        };
        Self {
            colors: context.color_scheme_for_mode(dark),
            ..Self::baseline(dark)
        }
    }

    /// The theme for `ctx`: the one set with [`MaterialTheme::set`], or else
    /// the process-wide theme from [`crate::theme`].
    pub fn of(ctx: &Context) -> Arc<MaterialTheme> {
        if let Some(theme) = ctx.data(|d| d.get_temp::<Arc<MaterialTheme>>(theme_id())) {
            return theme;
        }
        Arc::new(Self::process_default())
    }

    /// The theme of the process-wide default, for code that has no context
    /// at hand (the deprecated shims).
    pub(crate) fn process_default() -> MaterialTheme {
        Self::from_context(&crate::theme::process_default())
    }

    /// Sets the theme for `ctx`. Widgets drawn in that context use it from
    /// then on; other contexts are not affected.
    ///
    /// When the theme's [`type_scale`](Self::type_scale) differs from the
    /// one it replaces, the context's egui text styles are rebuilt to match
    /// ([`apply_text_styles`](crate::tokens::typography::apply_text_styles)).
    pub fn set(ctx: &Context, theme: MaterialTheme) {
        let before = Self::type_scale_of(ctx);
        let after = clamp_type_scale(theme.type_scale);
        ctx.data_mut(|d| d.insert_temp(theme_id(), Arc::new(theme)));
        if (before - after).abs() > f32::EPSILON {
            crate::tokens::typography::apply_text_styles(ctx);
        }
    }

    /// Removes the theme set for `ctx` (and the settings
    /// [`apply_theme_context`](crate::theme::apply_theme_context) stored with
    /// it), going back to the process-wide one.
    pub fn clear(ctx: &Context) {
        ctx.data_mut(|d| d.remove::<Arc<MaterialTheme>>(theme_id()));
        crate::theme::clear_context_settings(ctx);
    }

    /// Whether motion is reduced in `ctx`: see
    /// [`tokens::motion`](crate::tokens::motion#reduced-motion).
    pub fn reduce_motion(ctx: &Context) -> bool {
        crate::tokens::motion::reduce_motion(ctx)
    }

    /// Turns reduced motion on or off for `ctx`: every animation in the
    /// crate then jumps to its end state. Independent of the theme set with
    /// [`MaterialTheme::set`], and kept by [`MaterialTheme::clear`].
    ///
    /// ```
    /// use egui_material3::MaterialTheme;
    ///
    /// let ctx = egui::Context::default();
    /// MaterialTheme::set_reduce_motion(&ctx, true);
    /// assert!(MaterialTheme::reduce_motion(&ctx));
    /// ```
    pub fn set_reduce_motion(ctx: &Context, reduce: bool) {
        crate::tokens::motion::set_reduce_motion(ctx, reduce);
    }

    /// The colour of `role`.
    #[inline]
    pub fn color(&self, role: ColorRole) -> Color32 {
        self.colors.get(role)
    }

    /// `color` as an extended colour of this theme: harmonised towards the
    /// theme's `primary` (MCU's `Blend.harmonize`) and resolved to its four
    /// roles in this theme's light or dark mode (tones 40/100/90/10 light,
    /// 80/20/30/90 dark, as Theme Builder exports them). The contrast level
    /// does not change extended colours, as in Theme Builder.
    ///
    /// ```
    /// use egui_material3::MaterialTheme;
    ///
    /// let theme = MaterialTheme::baseline(false);
    /// let brand = theme.extended(egui::Color32::from_rgb(0x00, 0x96, 0x88));
    /// assert_ne!(brand.color_container, brand.on_color_container);
    /// ```
    pub fn extended(&self, color: Color32) -> ColorGroup {
        let group = custom_color("", self.color(ColorRole::Primary), color, true);
        if self.is_dark {
            group.dark
        } else {
            group.light
        }
    }

    /// The success colour group: [`SUCCESS_SEED`] as an extended colour of
    /// this theme ([`extended`](Self::extended)). Use `color`/`on_color`
    /// for strong indicators (a badge), `color_container` /
    /// `on_color_container` for tinted surfaces (a banner).
    pub fn success(&self) -> ColorGroup {
        self.extended(SUCCESS_SEED)
    }

    /// The warning colour group: [`WARNING_SEED`] as an extended colour of
    /// this theme ([`extended`](Self::extended)).
    pub fn warning(&self) -> ColorGroup {
        self.extended(WARNING_SEED)
    }
}
