//! Material Design 3 theming system
//!
//! This module provides a comprehensive theming system for Material Design 3 components,
//! including support for build-time theme inclusion, runtime theme loading, and dynamic
//! theme switching with multiple modes and contrast levels.
//!
//! # Overview
//!
//! The theme system consists of several key components:
//!
//! - **Theme Preparation**: Load and parse Material Design theme JSON files
//! - **Theme Loading**: Apply prepared themes to the global context
//! - **Font Management**: Handle Google Fonts and local font loading
//! - **Background Updates**: Apply theme-appropriate background colors
//! - **Runtime Switching**: Change themes, modes, and contrast levels dynamically
//!
//! # Basic Usage
//!
//! ```rust,no_run
//! use egui_material3::theme::{
//!     setup_google_fonts, setup_local_fonts, setup_local_theme,
//!     load_fonts, load_themes, update_window_background
//! };
//!
//! // Setup fonts and themes (typically during app initialization)
//! setup_google_fonts(Some("Roboto"));
//! setup_local_fonts(Some("path/to/MaterialSymbols.ttf"));
//! setup_local_theme(None); // Use build-time included themes
//!
//! // Load prepared fonts and themes (accepts both &egui::Context and egui::Context)
//! # let egui_ctx = egui::Context::default();
//! load_fonts(&egui_ctx);  // With reference
//! # let egui_ctx2 = egui::Context::default();
//! load_fonts(egui_ctx2);   // With owned context
//! load_themes();
//!
//! // Apply theme background (also flexible with context types)
//! update_window_background(&egui_ctx);
//! ```
//!
//! # Build-time Theme Inclusion
//!
//! The build script automatically scans for theme JSON files in:
//! - `resources/` directory  
//! - `examples/` directory
//!
//! Files matching patterns like `*theme*.json` or `*material-theme*.json` are
//! included as string constants for optimal performance.
//!
//! # Theme JSON Format
//!
//! Themes should follow the Material Design Theme Builder export format:
//!
//! ```json
//! {
//!   "description": "My Custom Theme",
//!   "seed": "#6750A4",
//!   "coreColors": {
//!     "primary": "#6750A4"
//!   },
//!   "schemes": {
//!     "light": {
//!       "primary": "#6750A4",
//!       "onPrimary": "#FFFFFF",
//!       "surface": "#FEF7FF",
//!       // ... more colors
//!     },
//!     "dark": {
//!       "primary": "#D0BCFF",
//!       "onPrimary": "#381E72",
//!       "surface": "#141218",
//!       // ... more colors
//!     }
//!   }
//! }
//! ```

use crate::tokens::{ColorRole, ColorScheme};
use egui::{Color32, FontData, FontDefinitions, FontFamily};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[cfg(feature = "ondemand")]
use std::io::Read;

// Font runtime management system - replaced build-time font inclusion with runtime loading for better flexibility

// Runtime font management system with support for both local and on-demand font loading

/// Global collection of prepared fonts before loading to context
#[derive(Debug, Clone)]
pub struct PreparedFont {
    pub name: String,
    pub data: Arc<FontData>,
    pub families: Vec<FontFamily>,
}

static PREPARED_FONTS: Mutex<Vec<PreparedFont>> = Mutex::new(Vec::new());

/// The default text font: Roboto, bundled with the crate.
pub const DEFAULT_FONT: &str = "Roboto";

/// Contexts [`load_fonts`] was called with, reloaded when a background
/// font download finishes.
#[cfg(feature = "ondemand")]
static FONT_CONTEXTS: Mutex<Vec<egui::Context>> = Mutex::new(Vec::new());

/// Font downloads started by [`setup_google_fonts`] and not yet finished.
#[cfg(feature = "ondemand")]
static PENDING_DOWNLOADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Whether a font download started by [`setup_google_fonts`] is still
/// running. Always `false` without the `ondemand` feature.
pub fn fonts_downloading() -> bool {
    #[cfg(feature = "ondemand")]
    {
        PENDING_DOWNLOADS.load(std::sync::atomic::Ordering::SeqCst) > 0
    }
    #[cfg(not(feature = "ondemand"))]
    {
        false
    }
}

/// A prepared Material Design theme ready for loading
///
/// This struct represents a Material Design theme that has been loaded and parsed
/// from a JSON file, but not yet applied to the global theme context. Themes are
/// stored in this prepared state to allow multiple themes to be loaded and then
/// selectively applied.
///
/// # Fields
/// * `name` - Human-readable name for the theme (derived from filename or "default")
/// * `theme_data` - The complete Material Design theme specification parsed from JSON
///
/// # Usage
/// This struct is primarily used internally by the theme system. Themes are prepared
/// by `setup_local_theme()` and stored in the static `PREPARED_THEMES` collection,
/// then activated by `load_themes()`.
#[derive(Debug, Clone)]
pub struct PreparedTheme {
    pub name: String,
    pub theme_data: MaterialThemeFile,
}

static PREPARED_THEMES: Mutex<Vec<PreparedTheme>> = Mutex::new(Vec::new());

/// Material Design color scheme structure from JSON
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MaterialScheme {
    pub primary: String,
    #[serde(rename = "surfaceTint")]
    pub surface_tint: String,
    #[serde(rename = "onPrimary")]
    pub on_primary: String,
    #[serde(rename = "primaryContainer")]
    pub primary_container: String,
    #[serde(rename = "onPrimaryContainer")]
    pub on_primary_container: String,
    pub secondary: String,
    #[serde(rename = "onSecondary")]
    pub on_secondary: String,
    #[serde(rename = "secondaryContainer")]
    pub secondary_container: String,
    #[serde(rename = "onSecondaryContainer")]
    pub on_secondary_container: String,
    pub tertiary: String,
    #[serde(rename = "onTertiary")]
    pub on_tertiary: String,
    #[serde(rename = "tertiaryContainer")]
    pub tertiary_container: String,
    #[serde(rename = "onTertiaryContainer")]
    pub on_tertiary_container: String,
    pub error: String,
    #[serde(rename = "onError")]
    pub on_error: String,
    #[serde(rename = "errorContainer")]
    pub error_container: String,
    #[serde(rename = "onErrorContainer")]
    pub on_error_container: String,
    pub background: String,
    #[serde(rename = "onBackground")]
    pub on_background: String,
    pub surface: String,
    #[serde(rename = "onSurface")]
    pub on_surface: String,
    #[serde(rename = "surfaceVariant")]
    pub surface_variant: String,
    #[serde(rename = "onSurfaceVariant")]
    pub on_surface_variant: String,
    pub outline: String,
    #[serde(rename = "outlineVariant")]
    pub outline_variant: String,
    pub shadow: String,
    pub scrim: String,
    #[serde(rename = "inverseSurface")]
    pub inverse_surface: String,
    #[serde(rename = "inverseOnSurface")]
    pub inverse_on_surface: String,
    #[serde(rename = "inversePrimary")]
    pub inverse_primary: String,
    #[serde(rename = "primaryFixed")]
    pub primary_fixed: String,
    #[serde(rename = "onPrimaryFixed")]
    pub on_primary_fixed: String,
    #[serde(rename = "primaryFixedDim")]
    pub primary_fixed_dim: String,
    #[serde(rename = "onPrimaryFixedVariant")]
    pub on_primary_fixed_variant: String,
    #[serde(rename = "secondaryFixed")]
    pub secondary_fixed: String,
    #[serde(rename = "onSecondaryFixed")]
    pub on_secondary_fixed: String,
    #[serde(rename = "secondaryFixedDim")]
    pub secondary_fixed_dim: String,
    #[serde(rename = "onSecondaryFixedVariant")]
    pub on_secondary_fixed_variant: String,
    #[serde(rename = "tertiaryFixed")]
    pub tertiary_fixed: String,
    #[serde(rename = "onTertiaryFixed")]
    pub on_tertiary_fixed: String,
    #[serde(rename = "tertiaryFixedDim")]
    pub tertiary_fixed_dim: String,
    #[serde(rename = "onTertiaryFixedVariant")]
    pub on_tertiary_fixed_variant: String,
    #[serde(rename = "surfaceDim")]
    pub surface_dim: String,
    #[serde(rename = "surfaceBright")]
    pub surface_bright: String,
    #[serde(rename = "surfaceContainerLowest")]
    pub surface_container_lowest: String,
    #[serde(rename = "surfaceContainerLow")]
    pub surface_container_low: String,
    #[serde(rename = "surfaceContainer")]
    pub surface_container: String,
    #[serde(rename = "surfaceContainerHigh")]
    pub surface_container_high: String,
    #[serde(rename = "surfaceContainerHighest")]
    pub surface_container_highest: String,
}

impl MaterialScheme {
    /// The hex string this scheme holds for `role`.
    pub fn hex(&self, role: ColorRole) -> &str {
        match role {
            ColorRole::Primary => &self.primary,
            ColorRole::SurfaceTint => &self.surface_tint,
            ColorRole::OnPrimary => &self.on_primary,
            ColorRole::PrimaryContainer => &self.primary_container,
            ColorRole::OnPrimaryContainer => &self.on_primary_container,
            ColorRole::Secondary => &self.secondary,
            ColorRole::OnSecondary => &self.on_secondary,
            ColorRole::SecondaryContainer => &self.secondary_container,
            ColorRole::OnSecondaryContainer => &self.on_secondary_container,
            ColorRole::Tertiary => &self.tertiary,
            ColorRole::OnTertiary => &self.on_tertiary,
            ColorRole::TertiaryContainer => &self.tertiary_container,
            ColorRole::OnTertiaryContainer => &self.on_tertiary_container,
            ColorRole::Error => &self.error,
            ColorRole::OnError => &self.on_error,
            ColorRole::ErrorContainer => &self.error_container,
            ColorRole::OnErrorContainer => &self.on_error_container,
            ColorRole::Background => &self.background,
            ColorRole::OnBackground => &self.on_background,
            ColorRole::Surface => &self.surface,
            ColorRole::OnSurface => &self.on_surface,
            ColorRole::SurfaceVariant => &self.surface_variant,
            ColorRole::OnSurfaceVariant => &self.on_surface_variant,
            ColorRole::Outline => &self.outline,
            ColorRole::OutlineVariant => &self.outline_variant,
            ColorRole::Shadow => &self.shadow,
            ColorRole::Scrim => &self.scrim,
            ColorRole::InverseSurface => &self.inverse_surface,
            ColorRole::InverseOnSurface => &self.inverse_on_surface,
            ColorRole::InversePrimary => &self.inverse_primary,
            ColorRole::PrimaryFixed => &self.primary_fixed,
            ColorRole::OnPrimaryFixed => &self.on_primary_fixed,
            ColorRole::PrimaryFixedDim => &self.primary_fixed_dim,
            ColorRole::OnPrimaryFixedVariant => &self.on_primary_fixed_variant,
            ColorRole::SecondaryFixed => &self.secondary_fixed,
            ColorRole::OnSecondaryFixed => &self.on_secondary_fixed,
            ColorRole::SecondaryFixedDim => &self.secondary_fixed_dim,
            ColorRole::OnSecondaryFixedVariant => &self.on_secondary_fixed_variant,
            ColorRole::TertiaryFixed => &self.tertiary_fixed,
            ColorRole::OnTertiaryFixed => &self.on_tertiary_fixed,
            ColorRole::TertiaryFixedDim => &self.tertiary_fixed_dim,
            ColorRole::OnTertiaryFixedVariant => &self.on_tertiary_fixed_variant,
            ColorRole::SurfaceDim => &self.surface_dim,
            ColorRole::SurfaceBright => &self.surface_bright,
            ColorRole::SurfaceContainerLowest => &self.surface_container_lowest,
            ColorRole::SurfaceContainerLow => &self.surface_container_low,
            ColorRole::SurfaceContainer => &self.surface_container,
            ColorRole::SurfaceContainerHigh => &self.surface_container_high,
            ColorRole::SurfaceContainerHighest => &self.surface_container_highest,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MaterialThemeFile {
    pub description: String,
    pub seed: String,
    #[serde(rename = "coreColors")]
    pub core_colors: HashMap<String, String>,
    #[serde(rename = "extendedColors")]
    pub extended_colors: Vec<serde_json::Value>,
    pub schemes: HashMap<String, MaterialScheme>,
    pub palettes: HashMap<String, HashMap<String, String>>,
}

#[derive(Clone, Debug, Copy, PartialEq)]
pub enum ContrastLevel {
    Normal,
    Medium,
    High,
}

impl std::fmt::Display for ContrastLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContrastLevel::Normal => write!(f, "Normal"),
            ContrastLevel::Medium => write!(f, "Medium"),
            ContrastLevel::High => write!(f, "High"),
        }
    }
}

impl std::str::FromStr for ContrastLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Normal" => Ok(ContrastLevel::Normal),
            "Medium" => Ok(ContrastLevel::Medium),
            "High" => Ok(ContrastLevel::High),
            _ => Ok(ContrastLevel::Normal), // Default to Normal
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    Auto,
}

impl std::fmt::Display for ThemeMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeMode::Light => write!(f, "Light"),
            ThemeMode::Dark => write!(f, "Dark"),
            ThemeMode::Auto => write!(f, "Auto"),
        }
    }
}

impl std::str::FromStr for ThemeMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Light" => Ok(ThemeMode::Light),
            "Dark" => Ok(ThemeMode::Dark),
            "Auto" => Ok(ThemeMode::Auto),
            _ => Ok(ThemeMode::Auto), // Default to Auto
        }
    }
}

/// Global theme context that can be shared across all Material components
#[derive(Clone, Debug)]
pub struct MaterialThemeContext {
    pub theme_mode: ThemeMode,
    pub contrast_level: ContrastLevel,
    pub material_theme: Option<MaterialThemeFile>,
    pub selected_colors: HashMap<String, Color32>,
    pub dark_mode: bool,
}

impl Default for MaterialThemeContext {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Auto,
            contrast_level: ContrastLevel::Normal,
            material_theme: Some(get_default_material_theme()),
            selected_colors: HashMap::new(),
            dark_mode: false,
        }
    }
}

fn get_default_material_theme() -> MaterialThemeFile {
    // Create default Material theme programmatically using colors from material-theme4.json
    let light_scheme = MaterialScheme {
        primary: "#48672F".to_string(),
        surface_tint: "#48672F".to_string(),
        on_primary: "#FFFFFF".to_string(),
        primary_container: "#C8EEA8".to_string(),
        on_primary_container: "#314F19".to_string(),
        secondary: "#56624B".to_string(),
        on_secondary: "#FFFFFF".to_string(),
        secondary_container: "#DAE7C9".to_string(),
        on_secondary_container: "#3F4A34".to_string(),
        tertiary: "#386665".to_string(),
        on_tertiary: "#FFFFFF".to_string(),
        tertiary_container: "#BBECEA".to_string(),
        on_tertiary_container: "#1E4E4D".to_string(),
        error: "#BA1A1A".to_string(),
        on_error: "#FFFFFF".to_string(),
        error_container: "#FFDAD6".to_string(),
        on_error_container: "#93000A".to_string(),
        background: "#F9FAEF".to_string(),
        on_background: "#191D16".to_string(),
        surface: "#F9FAEF".to_string(),
        on_surface: "#191D16".to_string(),
        surface_variant: "#E0E4D6".to_string(),
        on_surface_variant: "#44483E".to_string(),
        outline: "#74796D".to_string(),
        outline_variant: "#C4C8BA".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#2E312A".to_string(),
        inverse_on_surface: "#F0F2E7".to_string(),
        inverse_primary: "#ADD28E".to_string(),
        primary_fixed: "#C8EEA8".to_string(),
        on_primary_fixed: "#0B2000".to_string(),
        primary_fixed_dim: "#ADD28E".to_string(),
        on_primary_fixed_variant: "#314F19".to_string(),
        secondary_fixed: "#DAE7C9".to_string(),
        on_secondary_fixed: "#141E0C".to_string(),
        secondary_fixed_dim: "#BECBAE".to_string(),
        on_secondary_fixed_variant: "#3F4A34".to_string(),
        tertiary_fixed: "#BBECEA".to_string(),
        on_tertiary_fixed: "#00201F".to_string(),
        tertiary_fixed_dim: "#A0CFCE".to_string(),
        on_tertiary_fixed_variant: "#1E4E4D".to_string(),
        surface_dim: "#D9DBD1".to_string(),
        surface_bright: "#F9FAEF".to_string(),
        surface_container_lowest: "#FFFFFF".to_string(),
        surface_container_low: "#F3F5EA".to_string(),
        surface_container: "#EDEFE4".to_string(),
        surface_container_high: "#E7E9DE".to_string(),
        surface_container_highest: "#E2E3D9".to_string(),
    };

    let dark_scheme = MaterialScheme {
        primary: "#ADD28E".to_string(),
        surface_tint: "#ADD28E".to_string(),
        on_primary: "#1B3704".to_string(),
        primary_container: "#314F19".to_string(),
        on_primary_container: "#C8EEA8".to_string(),
        secondary: "#BECBAE".to_string(),
        on_secondary: "#29341F".to_string(),
        secondary_container: "#3F4A34".to_string(),
        on_secondary_container: "#DAE7C9".to_string(),
        tertiary: "#A0CFCE".to_string(),
        on_tertiary: "#003736".to_string(),
        tertiary_container: "#1E4E4D".to_string(),
        on_tertiary_container: "#BBECEA".to_string(),
        error: "#FFB4AB".to_string(),
        on_error: "#690005".to_string(),
        error_container: "#93000A".to_string(),
        on_error_container: "#FFDAD6".to_string(),
        background: "#11140E".to_string(),
        on_background: "#E2E3D9".to_string(),
        surface: "#11140E".to_string(),
        on_surface: "#E2E3D9".to_string(),
        surface_variant: "#44483E".to_string(),
        on_surface_variant: "#C4C8BA".to_string(),
        outline: "#8E9286".to_string(),
        outline_variant: "#44483E".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#E2E3D9".to_string(),
        inverse_on_surface: "#2E312A".to_string(),
        inverse_primary: "#48672F".to_string(),
        primary_fixed: "#C8EEA8".to_string(),
        on_primary_fixed: "#0B2000".to_string(),
        primary_fixed_dim: "#ADD28E".to_string(),
        on_primary_fixed_variant: "#314F19".to_string(),
        secondary_fixed: "#DAE7C9".to_string(),
        on_secondary_fixed: "#141E0C".to_string(),
        secondary_fixed_dim: "#BECBAE".to_string(),
        on_secondary_fixed_variant: "#3F4A34".to_string(),
        tertiary_fixed: "#BBECEA".to_string(),
        on_tertiary_fixed: "#00201F".to_string(),
        tertiary_fixed_dim: "#A0CFCE".to_string(),
        on_tertiary_fixed_variant: "#1E4E4D".to_string(),
        surface_dim: "#11140E".to_string(),
        surface_bright: "#373A33".to_string(),
        surface_container_lowest: "#0C0F09".to_string(),
        surface_container_low: "#191D16".to_string(),
        surface_container: "#1E211A".to_string(),
        surface_container_high: "#282B24".to_string(),
        surface_container_highest: "#33362F".to_string(),
    };

    let light_medium_contrast_scheme = MaterialScheme {
        primary: "#253D05".to_string(),
        surface_tint: "#4C662B".to_string(),
        on_primary: "#FFFFFF".to_string(),
        primary_container: "#5A7539".to_string(),
        on_primary_container: "#FFFFFF".to_string(),
        secondary: "#303924".to_string(),
        on_secondary: "#FFFFFF".to_string(),
        secondary_container: "#667157".to_string(),
        on_secondary_container: "#FFFFFF".to_string(),
        tertiary: "#083D3A".to_string(),
        on_tertiary: "#FFFFFF".to_string(),
        tertiary_container: "#477572".to_string(),
        on_tertiary_container: "#FFFFFF".to_string(),
        error: "#740006".to_string(),
        on_error: "#FFFFFF".to_string(),
        error_container: "#CF2C27".to_string(),
        on_error_container: "#FFFFFF".to_string(),
        background: "#F9FAEF".to_string(),
        on_background: "#1A1C16".to_string(),
        surface: "#F9FAEF".to_string(),
        on_surface: "#0F120C".to_string(),
        surface_variant: "#E1E4D5".to_string(),
        on_surface_variant: "#34382D".to_string(),
        outline: "#505449".to_string(),
        outline_variant: "#6B6F62".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#2F312A".to_string(),
        inverse_on_surface: "#F1F2E6".to_string(),
        inverse_primary: "#B1D18A".to_string(),
        primary_fixed: "#5A7539".to_string(),
        on_primary_fixed: "#FFFFFF".to_string(),
        primary_fixed_dim: "#425C23".to_string(),
        on_primary_fixed_variant: "#FFFFFF".to_string(),
        secondary_fixed: "#667157".to_string(),
        on_secondary_fixed: "#FFFFFF".to_string(),
        secondary_fixed_dim: "#4E5840".to_string(),
        on_secondary_fixed_variant: "#FFFFFF".to_string(),
        tertiary_fixed: "#477572".to_string(),
        on_tertiary_fixed: "#FFFFFF".to_string(),
        tertiary_fixed_dim: "#2E5C59".to_string(),
        on_tertiary_fixed_variant: "#FFFFFF".to_string(),
        surface_dim: "#C6C7BD".to_string(),
        surface_bright: "#F9FAEF".to_string(),
        surface_container_lowest: "#FFFFFF".to_string(),
        surface_container_low: "#F3F4E9".to_string(),
        surface_container: "#E8E9DE".to_string(),
        surface_container_high: "#DCDED3".to_string(),
        surface_container_highest: "#D1D3C8".to_string(),
    };

    let light_high_contrast_scheme = MaterialScheme {
        primary: "#1C3200".to_string(),
        surface_tint: "#4C662B".to_string(),
        on_primary: "#FFFFFF".to_string(),
        primary_container: "#375018".to_string(),
        on_primary_container: "#FFFFFF".to_string(),
        secondary: "#262F1A".to_string(),
        on_secondary: "#FFFFFF".to_string(),
        secondary_container: "#434C35".to_string(),
        on_secondary_container: "#FFFFFF".to_string(),
        tertiary: "#003230".to_string(),
        on_tertiary: "#FFFFFF".to_string(),
        tertiary_container: "#21504E".to_string(),
        on_tertiary_container: "#FFFFFF".to_string(),
        error: "#600004".to_string(),
        on_error: "#FFFFFF".to_string(),
        error_container: "#98000A".to_string(),
        on_error_container: "#FFFFFF".to_string(),
        background: "#F9FAEF".to_string(),
        on_background: "#1A1C16".to_string(),
        surface: "#F9FAEF".to_string(),
        on_surface: "#000000".to_string(),
        surface_variant: "#E1E4D5".to_string(),
        on_surface_variant: "#000000".to_string(),
        outline: "#2A2D24".to_string(),
        outline_variant: "#474B40".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#2F312A".to_string(),
        inverse_on_surface: "#FFFFFF".to_string(),
        inverse_primary: "#B1D18A".to_string(),
        primary_fixed: "#375018".to_string(),
        on_primary_fixed: "#FFFFFF".to_string(),
        primary_fixed_dim: "#213903".to_string(),
        on_primary_fixed_variant: "#FFFFFF".to_string(),
        secondary_fixed: "#434C35".to_string(),
        on_secondary_fixed: "#FFFFFF".to_string(),
        secondary_fixed_dim: "#2C3620".to_string(),
        on_secondary_fixed_variant: "#FFFFFF".to_string(),
        tertiary_fixed: "#21504E".to_string(),
        on_tertiary_fixed: "#FFFFFF".to_string(),
        tertiary_fixed_dim: "#033937".to_string(),
        on_tertiary_fixed_variant: "#FFFFFF".to_string(),
        surface_dim: "#B8BAAF".to_string(),
        surface_bright: "#F9FAEF".to_string(),
        surface_container_lowest: "#FFFFFF".to_string(),
        surface_container_low: "#F1F2E6".to_string(),
        surface_container: "#E2E3D8".to_string(),
        surface_container_high: "#D4D5CA".to_string(),
        surface_container_highest: "#C6C7BD".to_string(),
    };

    let dark_medium_contrast_scheme = MaterialScheme {
        primary: "#C7E79E".to_string(),
        surface_tint: "#B1D18A".to_string(),
        on_primary: "#172B00".to_string(),
        primary_container: "#7D9A59".to_string(),
        on_primary_container: "#000000".to_string(),
        secondary: "#D5E1C2".to_string(),
        on_secondary: "#1F2814".to_string(),
        secondary_container: "#8A9579".to_string(),
        on_secondary_container: "#000000".to_string(),
        tertiary: "#B5E6E1".to_string(),
        on_tertiary: "#002B29".to_string(),
        tertiary_container: "#6B9995".to_string(),
        on_tertiary_container: "#000000".to_string(),
        error: "#FFD2CC".to_string(),
        on_error: "#540003".to_string(),
        error_container: "#FF5449".to_string(),
        on_error_container: "#000000".to_string(),
        background: "#12140E".to_string(),
        on_background: "#E2E3D8".to_string(),
        surface: "#12140E".to_string(),
        on_surface: "#FFFFFF".to_string(),
        surface_variant: "#44483D".to_string(),
        on_surface_variant: "#DBDECF".to_string(),
        outline: "#B0B3A6".to_string(),
        outline_variant: "#8E9285".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#E2E3D8".to_string(),
        inverse_on_surface: "#282B24".to_string(),
        inverse_primary: "#364F17".to_string(),
        primary_fixed: "#CDEDA3".to_string(),
        on_primary_fixed: "#081400".to_string(),
        primary_fixed_dim: "#B1D18A".to_string(),
        on_primary_fixed_variant: "#253D05".to_string(),
        secondary_fixed: "#DCE7C8".to_string(),
        on_secondary_fixed: "#0B1403".to_string(),
        secondary_fixed_dim: "#BFCBAD".to_string(),
        on_secondary_fixed_variant: "#303924".to_string(),
        tertiary_fixed: "#BCECE7".to_string(),
        on_tertiary_fixed: "#001413".to_string(),
        tertiary_fixed_dim: "#A0D0CB".to_string(),
        on_tertiary_fixed_variant: "#083D3A".to_string(),
        surface_dim: "#12140E".to_string(),
        surface_bright: "#43453D".to_string(),
        surface_container_lowest: "#060804".to_string(),
        surface_container_low: "#1C1E18".to_string(),
        surface_container: "#262922".to_string(),
        surface_container_high: "#31342C".to_string(),
        surface_container_highest: "#3C3F37".to_string(),
    };

    let dark_high_contrast_scheme = MaterialScheme {
        primary: "#DAFBB0".to_string(),
        surface_tint: "#B1D18A".to_string(),
        on_primary: "#000000".to_string(),
        primary_container: "#ADCD86".to_string(),
        on_primary_container: "#050E00".to_string(),
        secondary: "#E9F4D5".to_string(),
        on_secondary: "#000000".to_string(),
        secondary_container: "#BCC7A9".to_string(),
        on_secondary_container: "#060D01".to_string(),
        tertiary: "#C9F9F5".to_string(),
        on_tertiary: "#000000".to_string(),
        tertiary_container: "#9CCCC7".to_string(),
        on_tertiary_container: "#000E0D".to_string(),
        error: "#FFECE9".to_string(),
        on_error: "#000000".to_string(),
        error_container: "#FFAEA4".to_string(),
        on_error_container: "#220001".to_string(),
        background: "#12140E".to_string(),
        on_background: "#E2E3D8".to_string(),
        surface: "#12140E".to_string(),
        on_surface: "#FFFFFF".to_string(),
        surface_variant: "#44483D".to_string(),
        on_surface_variant: "#FFFFFF".to_string(),
        outline: "#EEF2E2".to_string(),
        outline_variant: "#C1C4B6".to_string(),
        shadow: "#000000".to_string(),
        scrim: "#000000".to_string(),
        inverse_surface: "#E2E3D8".to_string(),
        inverse_on_surface: "#000000".to_string(),
        inverse_primary: "#364F17".to_string(),
        primary_fixed: "#CDEDA3".to_string(),
        on_primary_fixed: "#000000".to_string(),
        primary_fixed_dim: "#B1D18A".to_string(),
        on_primary_fixed_variant: "#081400".to_string(),
        secondary_fixed: "#DCE7C8".to_string(),
        on_secondary_fixed: "#000000".to_string(),
        secondary_fixed_dim: "#BFCBAD".to_string(),
        on_secondary_fixed_variant: "#0B1403".to_string(),
        tertiary_fixed: "#BCECE7".to_string(),
        on_tertiary_fixed: "#000000".to_string(),
        tertiary_fixed_dim: "#A0D0CB".to_string(),
        on_tertiary_fixed_variant: "#001413".to_string(),
        surface_dim: "#12140E".to_string(),
        surface_bright: "#4F5149".to_string(),
        surface_container_lowest: "#000000".to_string(),
        surface_container_low: "#1E201A".to_string(),
        surface_container: "#2F312A".to_string(),
        surface_container_high: "#3A3C35".to_string(),
        surface_container_highest: "#454840".to_string(),
    };

    let mut schemes = HashMap::new();
    schemes.insert("light".to_string(), light_scheme);
    schemes.insert(
        "light-medium-contrast".to_string(),
        light_medium_contrast_scheme,
    );
    schemes.insert(
        "light-high-contrast".to_string(),
        light_high_contrast_scheme,
    );
    schemes.insert("dark".to_string(), dark_scheme);
    schemes.insert(
        "dark-medium-contrast".to_string(),
        dark_medium_contrast_scheme,
    );
    schemes.insert("dark-high-contrast".to_string(), dark_high_contrast_scheme);

    let mut core_colors = HashMap::new();
    core_colors.insert("primary".to_string(), "#5C883A".to_string());

    MaterialThemeFile {
        description: "TYPE: CUSTOM Material Theme Builder export 2025-08-21 11:51:45".to_string(),
        seed: "#5C883A".to_string(),
        core_colors,
        extended_colors: Vec::new(),
        schemes,
        palettes: HashMap::new(),
    }
}

impl MaterialThemeContext {
    /// Prepares `font_name` at weights 400, 500 and 700, so the Medium and
    /// Bold type styles render in a real Medium and Bold face.
    ///
    /// `None` and `"Roboto"` (the Material 3 typeface) use the Roboto faces
    /// bundled with the crate (see [`crate::fonts`]). Any other font is read
    /// from `resources/<font-name>.ttf` (400) and
    /// `resources/<font-name>-<weight>.ttf`. With the `ondemand` feature,
    /// weights missing locally are downloaded from Google Fonts on a
    /// background thread; this call does not wait for them. When they
    /// arrive they are saved under `resources/`, prepared, and every context
    /// [`load_fonts`] was called with gets them and a repaint
    /// ([`fonts_downloading`] reports whether any are still on the way).
    ///
    /// Weight 400 becomes the default proportional font; each weight is
    /// also registered as the family `plain-<weight>` that the type scale
    /// uses.
    pub fn setup_fonts(font_name: Option<&str>) {
        let font_name = font_name.unwrap_or(DEFAULT_FONT);
        if font_name == DEFAULT_FONT {
            for (weight, _, bytes) in crate::fonts::ROBOTO {
                Self::prepare_weight(DEFAULT_FONT, weight, bytes.to_vec());
            }
            return;
        }
        let slug = font_name.replace(" ", "-").to_lowercase();
        let path_for = move |weight: u16| {
            if weight == crate::tokens::typography::WEIGHT_REGULAR {
                format!("resources/{slug}.ttf")
            } else {
                format!("resources/{slug}-{weight}.ttf")
            }
        };

        let local: Vec<(u16, Vec<u8>)> = crate::tokens::typography::WEIGHTS
            .iter()
            .filter_map(|&w| Self::load_local_font(&path_for(w)).map(|d| (w, d)))
            .collect();

        let family_name = font_name.replace(" ", "");
        let have: Vec<u16> = local.iter().map(|(w, _)| *w).collect();
        for (weight, data) in local {
            Self::prepare_weight(&family_name, weight, data);
        }
        if have.len() == crate::tokens::typography::WEIGHTS.len() {
            return;
        }

        #[cfg(feature = "ondemand")]
        Self::download_in_background(font_name.to_owned(), family_name, have, path_for);
        #[cfg(not(feature = "ondemand"))]
        if have.is_empty() {
            eprintln!(
                "Font '{}' not found locally and ondemand feature is not enabled",
                font_name
            );
        }
    }

    /// Downloads the weights of `font_name` not in `have` on a new thread,
    /// then prepares them and reloads the fonts of every context
    /// [`load_fonts`] has seen.
    #[cfg(feature = "ondemand")]
    fn download_in_background(
        font_name: String,
        family_name: String,
        have: Vec<u16>,
        path_for: impl Fn(u16) -> String + Send + 'static,
    ) {
        use std::sync::atomic::Ordering;
        PENDING_DOWNLOADS.fetch_add(1, Ordering::SeqCst);
        let spawned = std::thread::Builder::new()
            .name(format!("egui-material3 font {font_name}"))
            .spawn(move || {
                let mut got_any = false;
                for (weight, data) in Self::download_google_font(&font_name) {
                    if have.contains(&weight) {
                        continue;
                    }
                    let target = path_for(weight);
                    if std::fs::write(&target, &data).is_ok() {
                        eprintln!("Font '{font_name}' {weight} saved to {target}");
                    }
                    Self::prepare_weight(&family_name, weight, data);
                    got_any = true;
                }
                PENDING_DOWNLOADS.fetch_sub(1, Ordering::SeqCst);
                if got_any {
                    let contexts = FONT_CONTEXTS.lock().map(|c| c.clone()).unwrap_or_default();
                    for ctx in contexts {
                        Self::load_fonts(&ctx);
                        ctx.request_repaint();
                    }
                }
            });
        if let Err(e) = spawned {
            PENDING_DOWNLOADS.fetch_sub(1, Ordering::SeqCst);
            eprintln!("Could not start the font download: {e}");
        }
    }

    /// Registers one weight of a font family; see [`Self::setup_fonts`].
    fn prepare_weight(family_name: &str, weight: u16, data: Vec<u8>) {
        let regular = weight == crate::tokens::typography::WEIGHT_REGULAR;
        let name = if regular {
            family_name.to_owned()
        } else {
            format!("{family_name}-{weight}")
        };
        let weight_family =
            FontFamily::Name(crate::tokens::typography::weight_family_name(weight).into());
        let families = if regular {
            vec![
                FontFamily::Proportional,
                FontFamily::Monospace,
                weight_family,
            ]
        } else {
            vec![weight_family]
        };
        let prepared_font = PreparedFont {
            name: name.clone(),
            data: Arc::new(FontData::from_owned(data)),
            families,
        };
        if let Ok(mut fonts) = PREPARED_FONTS.lock() {
            fonts.retain(|f| f.name != name);
            fonts.push(prepared_font);
        }
    }

    /// Prepares one weight (400, 500 or 700) of a font from bytes. Weight 400
    /// also becomes the default proportional font.
    pub fn setup_font_weight_from_bytes(font_name: &str, weight: u16, font_data: &[u8]) {
        Self::prepare_weight(font_name, weight, font_data.to_vec());
    }

    fn load_local_font(font_path: &str) -> Option<Vec<u8>> {
        std::fs::read(font_path).ok()
    }

    // On-demand font downloading feature - downloads Google Fonts at runtime when ondemand feature is enabled
    #[cfg(feature = "ondemand")]
    fn download_google_font(font_name: &str) -> Vec<(u16, Vec<u8>)> {
        let css_url = format!(
            "https://fonts.googleapis.com/css2?family={}:wght@400;500;700&display=swap",
            font_name.replace(" ", "+")
        );
        let css = match ureq::get(&css_url)
            .set(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            )
            .call()
        {
            Ok(response) => response.into_string().unwrap_or_default(),
            Err(e) => {
                eprintln!("Failed to fetch CSS for font '{}': {}", font_name, e);
                return Vec::new();
            }
        };
        let mut faces = Vec::new();
        for (weight, url) in Self::extract_font_urls_from_css(&css) {
            match ureq::get(&url).call() {
                Ok(font_response) => {
                    let mut data = Vec::new();
                    if font_response.into_reader().read_to_end(&mut data).is_ok() {
                        faces.push((weight, data));
                    }
                }
                Err(e) => eprintln!("Failed to download font '{}' {}: {}", font_name, weight, e),
            }
        }
        faces
    }

    /// The (weight, TTF URL) of each `@font-face` block in Google Fonts CSS.
    #[cfg(feature = "ondemand")]
    fn extract_font_urls_from_css(css_content: &str) -> Vec<(u16, String)> {
        css_content
            .split("@font-face")
            .filter_map(|block| {
                let weight = block
                    .split_once("font-weight:")
                    .and_then(|(_, rest)| rest.split(';').next())
                    .and_then(|w| w.trim().parse::<u16>().ok())?;
                let (_, rest) = block.split_once("url(")?;
                let (url, _) = rest.split_once(')')?;
                Some((weight, url.to_string()))
            })
            .collect()
    }

    pub fn setup_local_fonts(font_path: Option<&str>) {
        // let default_material_symbols_path =
        //     "resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf";

        // Load custom text font if provided
        if let Some(path) = font_path {
            if std::path::Path::new(path).exists() {
                if let Ok(data) = std::fs::read(path) {
                    // Derive font name from filename (e.g. "noto-sans-kr.ttf" -> "NotoSansKr")
                    let font_name = std::path::Path::new(path)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("CustomFont")
                        .split(['-', '_'])
                        .map(|part| {
                            let mut chars = part.chars();
                            match chars.next() {
                                Some(first) => {
                                    let upper: String = first.to_uppercase().collect();
                                    format!("{}{}", upper, chars.as_str())
                                }
                                None => String::new(),
                            }
                        })
                        .collect::<String>();

                    let prepared_font = PreparedFont {
                        name: font_name.clone(),
                        data: Arc::new(FontData::from_owned(data)),
                        families: vec![
                            FontFamily::Proportional,
                            FontFamily::Monospace,
                            FontFamily::Name(
                                crate::tokens::typography::weight_family_name(
                                    crate::tokens::typography::WEIGHT_REGULAR,
                                )
                                .into(),
                            ),
                        ],
                    };

                    if let Ok(mut fonts) = PREPARED_FONTS.lock() {
                        fonts.retain(|f| f.name != font_name);
                        fonts.push(prepared_font);
                    }
                }
            }
        }

        // Always load Material Symbols icon font
        // let icon_font_data = if std::path::Path::new(default_material_symbols_path).exists() {
        //     std::fs::read(default_material_symbols_path).ok()
        // } else {
        //     Self::get_embedded_material_symbols()
        // };

        // if let Some(data) = icon_font_data {
        //     let prepared_font = PreparedFont {
        //         name: "MaterialSymbolsOutlined".to_owned(),
        //         data: Arc::new(FontData::from_owned(data)),
        //         families: vec![FontFamily::Proportional, FontFamily::Monospace],
        //     };

        //     if let Ok(mut fonts) = PREPARED_FONTS.lock() {
        //         fonts.retain(|f| f.name != "MaterialSymbolsOutlined");
        //         fonts.push(prepared_font);
        //     }
        // }
    }

    pub fn setup_local_fonts_from_bytes(font_name: &str, font_data: &[u8]) {
        let prepared_font = PreparedFont {
            name: font_name.to_owned(),
            data: Arc::new(FontData::from_owned(font_data.to_vec())),
            families: vec![
                FontFamily::Proportional,
                FontFamily::Monospace,
                FontFamily::Name(
                    crate::tokens::typography::weight_family_name(
                        crate::tokens::typography::WEIGHT_REGULAR,
                    )
                    .into(),
                ),
            ],
        };

        if let Ok(mut fonts) = PREPARED_FONTS.lock() {
            fonts.retain(|f| f.name != font_name);
            fonts.push(prepared_font);
        }
    }

    /// Internal implementation for preparing local themes from JSON files
    ///
    /// This function handles the loading and parsing of Material Design theme JSON files.
    /// It supports both runtime file loading and build-time constant inclusion.
    ///
    /// # Arguments
    /// * `theme_path` - Optional path to theme JSON file. If None, uses build-time constants.
    ///
    /// # Implementation Details
    /// - First attempts to load from specified file path (if provided)
    /// - Falls back to build-time included theme constants
    /// - Finally falls back to default built-in theme
    /// - Parses JSON and stores in static PREPARED_THEMES collection
    /// - Replaces any existing theme with the same name
    pub fn setup_local_theme(theme_path: Option<&str>) {
        let theme_data = if let Some(path) = theme_path {
            // Try to load custom theme from path
            if std::path::Path::new(path).exists() {
                std::fs::read_to_string(path).ok()
            } else {
                // Fall back to embedded theme files or default theme
                Self::get_embedded_theme_data(path).or_else(|| {
                    Some(serde_json::to_string(&get_default_material_theme()).unwrap_or_default())
                })
            }
        } else {
            // Use embedded theme data first, then fall back to default
            Self::get_embedded_theme_data("resources/material-theme1.json").or_else(|| {
                Some(serde_json::to_string(&get_default_material_theme()).unwrap_or_default())
            })
        };

        // Parse and prepare theme if available
        if let Some(data) = theme_data {
            if let Ok(theme_file) = serde_json::from_str::<MaterialThemeFile>(&data) {
                let theme_name = theme_path
                    .and_then(|p| {
                        std::path::Path::new(p)
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                    })
                    .unwrap_or_else(|| "default".to_string());

                let prepared_theme = PreparedTheme {
                    name: theme_name.clone(),
                    theme_data: theme_file,
                };

                if let Ok(mut themes) = PREPARED_THEMES.lock() {
                    // Remove any existing theme with the same name
                    themes.retain(|t| t.name != theme_name);
                    themes.push(prepared_theme);
                }
            }
        }
    }

    // Build-time theme embedding system - includes theme JSON files as string constants for optimal performance
    fn get_embedded_theme_data(theme_path: &str) -> Option<String> {
        // For published packages, theme files are not included so we fallback to runtime loading
        // Users should provide their own theme files or use the default programmatic theme
        std::fs::read_to_string(theme_path).ok()
    }

    /// Internal implementation for loading prepared themes to the global theme context
    ///
    /// This function applies the first prepared theme from the PREPARED_THEMES collection
    /// as the active global theme. It creates a new MaterialThemeContext with the theme
    /// data and updates the global theme state.
    ///
    /// # Behavior
    /// - Takes the first theme from prepared themes collection
    /// - Creates a MaterialThemeContext with default settings (Light mode, Normal contrast)
    /// - Updates the global GLOBAL_THEME with the new context
    /// - If no themes were prepared, the global theme remains unchanged
    pub fn load_themes() {
        if let Ok(prepared_themes) = PREPARED_THEMES.lock() {
            if let Some(theme) = prepared_themes.first() {
                // Load the first prepared theme as the active theme
                let theme_context = MaterialThemeContext {
                    material_theme: Some(theme.theme_data.clone()),
                    ..Default::default()
                };
                set_process_default(theme_context);
            }
        }
    }

    /// Load all prepared fonts to the egui context.
    ///
    /// The bundled Material Symbols are always loaded (see
    /// [`crate::fonts`]), and so is the bundled Roboto unless a text font
    /// was prepared, in which case that font is the default instead.
    pub fn load_fonts(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();

        if let Ok(prepared_fonts) = PREPARED_FONTS.lock() {
            let has_text_font = prepared_fonts.iter().any(|f| {
                !f.name.contains("MaterialSymbols")
                    && f.families.contains(&FontFamily::Proportional)
            });
            if !has_text_font {
                crate::fonts::add_roboto(&mut fonts);
            }
            crate::fonts::add_symbols(&mut fonts);

            for prepared_font in prepared_fonts.iter() {
                // Add font data
                fonts
                    .font_data
                    .insert(prepared_font.name.clone(), prepared_font.data.clone());

                // Text fonts go to the front of their families, icon fonts
                // and monospace fallbacks to the back.
                let is_icon_font = prepared_font.name.contains("MaterialSymbols");
                for family in &prepared_font.families {
                    let to_front = !is_icon_font && *family != FontFamily::Monospace;
                    let list = fonts.families.entry(family.clone()).or_default();
                    list.retain(|name| name != &prepared_font.name);
                    if to_front {
                        list.insert(0, prepared_font.name.clone());
                    } else {
                        list.push(prepared_font.name.clone());
                    }
                }
            }
        }

        // Every weight family exists, falling back to the proportional fonts
        // (and so to egui's defaults) for glyphs or weights not loaded.
        crate::fonts::complete_weight_families(&mut fonts);

        crate::tokens::typography::record_font_families(ctx, &fonts);
        #[cfg(feature = "ondemand")]
        if let Ok(mut contexts) = FONT_CONTEXTS.lock() {
            if !contexts.iter().any(|c| c == ctx) {
                contexts.push(ctx.clone());
            }
        }
        ctx.set_fonts(fonts);
    }

    /// Scheme for the current mode (Light/Dark, or `dark_mode` when Auto) and contrast level.
    pub fn get_current_scheme(&self) -> Option<&MaterialScheme> {
        self.get_scheme_for_mode(self.dark_mode)
    }

    /// Get scheme for a specific dark_mode state, respecting Auto mode
    pub fn get_scheme_for_mode(&self, dark_mode: bool) -> Option<&MaterialScheme> {
        if let Some(ref theme) = self.material_theme {
            let scheme_key = match (self.theme_mode, self.contrast_level) {
                (ThemeMode::Light, ContrastLevel::Normal) => "light",
                (ThemeMode::Light, ContrastLevel::Medium) => "light-medium-contrast",
                (ThemeMode::Light, ContrastLevel::High) => "light-high-contrast",
                (ThemeMode::Dark, ContrastLevel::Normal) => "dark",
                (ThemeMode::Dark, ContrastLevel::Medium) => "dark-medium-contrast",
                (ThemeMode::Dark, ContrastLevel::High) => "dark-high-contrast",
                (ThemeMode::Auto, contrast) => {
                    // Use provided dark_mode to select scheme
                    if dark_mode {
                        match contrast {
                            ContrastLevel::Normal => "dark",
                            ContrastLevel::Medium => "dark-medium-contrast",
                            ContrastLevel::High => "dark-high-contrast",
                        }
                    } else {
                        match contrast {
                            ContrastLevel::Normal => "light",
                            ContrastLevel::Medium => "light-medium-contrast",
                            ContrastLevel::High => "light-high-contrast",
                        }
                    }
                }
            };
            theme.schemes.get(scheme_key)
        } else {
            None
        }
    }

    pub fn hex_to_color32(hex: &str) -> Option<Color32> {
        let digits = hex.strip_prefix('#').filter(|d| d.len() == 6)?;
        let channel =
            |range: std::ops::Range<usize>| u8::from_str_radix(digits.get(range)?, 16).ok();
        Some(Color32::from_rgb(
            channel(0..2)?,
            channel(2..4)?,
            channel(4..6)?,
        ))
    }

    pub fn color32_to_hex(color: Color32) -> String {
        format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
    }

    /// Color of a role by its camelCase name, for the current light/dark state.
    ///
    /// Unknown names return `Color32::GRAY` (and log in debug builds);
    /// prefer the typed [`MaterialThemeContext::color`].
    pub fn get_color_by_name(&self, name: &str) -> Color32 {
        self.get_color_by_name_for_mode(name, self.dark_mode)
    }

    /// Set dark mode state for token swapping
    pub fn set_dark_mode(&mut self, dark: bool) {
        self.dark_mode = dark;
    }

    /// Get color by name for a specific dark_mode state (respects Auto mode)
    pub fn get_color_by_name_for_mode(&self, name: &str, dark_mode: bool) -> Color32 {
        if let Some(color) = self.selected_colors.get(name) {
            return *color;
        }
        match ColorRole::from_name(name) {
            Some(role) => self.color_for_mode(role, dark_mode),
            None => {
                #[cfg(debug_assertions)]
                eprintln!("egui-material3: unknown colour role {name:?}");
                Color32::GRAY
            }
        }
    }

    /// The colour of `role` for the current light/dark state.
    pub fn color(&self, role: ColorRole) -> Color32 {
        self.color_for_mode(role, self.dark_mode)
    }

    /// The colour of `role` for a light/dark state (respects Auto mode).
    /// Overrides in `selected_colors` win; roles the theme file does not
    /// define fall back to Compose's baseline scheme.
    pub fn color_for_mode(&self, role: ColorRole, dark_mode: bool) -> Color32 {
        if let Some(color) = self.selected_colors.get(role.name()) {
            return *color;
        }
        self.get_scheme_for_mode(dark_mode)
            .and_then(|scheme| Self::hex_to_color32(scheme.hex(role)))
            .unwrap_or_else(|| ColorScheme::baseline(dark_mode).get(role))
    }

    /// Every role resolved for a light/dark state.
    pub fn color_scheme_for_mode(&self, dark_mode: bool) -> ColorScheme {
        let mut scheme = ColorScheme::baseline(dark_mode);
        for role in ColorRole::ALL {
            scheme.set(role, self.color_for_mode(role, dark_mode));
        }
        scheme
    }

    pub fn get_primary_color(&self) -> Color32 {
        self.get_color_by_name("primary")
    }

    pub fn get_secondary_color(&self) -> Color32 {
        self.get_color_by_name("secondary")
    }

    pub fn get_tertiary_color(&self) -> Color32 {
        self.get_color_by_name("tertiary")
    }

    pub fn get_surface_color(&self, _dark_mode: bool) -> Color32 {
        self.get_color_by_name("surface")
    }

    pub fn get_on_primary_color(&self) -> Color32 {
        self.get_color_by_name("onPrimary")
    }
}

// The process-wide default theme: what a context uses until a theme is set
// on it (see `MaterialTheme::of`). The `Arc` is only for the deprecated
// `get_global_theme`, which hands out the mutex itself.
static GLOBAL_THEME: std::sync::LazyLock<Arc<Mutex<MaterialThemeContext>>> =
    std::sync::LazyLock::new(|| Arc::new(Mutex::new(MaterialThemeContext::default())));

/// Locks the process-wide default, recovering from a poisoned lock (a
/// panic elsewhere must not take the theme down with it).
fn lock_process_default() -> std::sync::MutexGuard<'static, MaterialThemeContext> {
    GLOBAL_THEME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A copy of the process-wide default theme settings.
pub(crate) fn process_default() -> MaterialThemeContext {
    lock_process_default().clone()
}

/// Replaces the process-wide default theme settings.
pub(crate) fn set_process_default(theme: MaterialThemeContext) {
    *lock_process_default() = theme;
}

/// The process-wide default theme context.
///
/// Deprecated: the mutex is shared by every context in the process, so two
/// viewports or two parallel tests that change it race. Read a context's
/// theme with [`MaterialTheme::of`](crate::MaterialTheme::of) and its
/// settings with [`theme_context_of`]; set one with [`apply_theme_context`].
/// Changes made through the mutex still reach every context that has no
/// theme of its own.
#[deprecated(
    note = "process-wide state; use MaterialTheme::of(ctx), theme_context_of(ctx) or apply_theme_context(ctx, ..)"
)]
pub fn get_global_theme() -> Arc<Mutex<MaterialThemeContext>> {
    GLOBAL_THEME.clone()
}

/// Replaces the process-wide default theme settings.
///
/// Deprecated: every context without its own theme follows the default, so
/// this changes them all at once. Set a context's theme with
/// [`apply_theme_context`] instead.
///
/// # Example
/// ```rust
/// # use egui_material3::theme::{apply_theme_context, ContrastLevel, MaterialThemeContext, ThemeMode};
/// # egui::__run_test_ctx(|ctx| {
/// let settings = MaterialThemeContext {
///     theme_mode: ThemeMode::Dark,
///     contrast_level: ContrastLevel::High,
///     ..Default::default()
/// };
/// apply_theme_context(ctx, &settings, None::<fn() -> ThemeMode>);
/// # });
/// ```
#[deprecated(note = "process-wide state; use apply_theme_context(ctx, &settings, ..)")]
pub fn update_global_theme(theme: MaterialThemeContext) {
    set_process_default(theme);
}

/// Helper function to prepare Material Design fonts for the application.
/// The default, and `"Roboto"`, is the bundled Roboto; other fonts are read
/// from `resources/` or, with the `ondemand` feature, downloaded in the
/// background (see [`MaterialThemeContext::setup_fonts`]).
/// Note: Fonts are only prepared, call load_fonts() to actually load them
pub fn setup_google_fonts(font_name: Option<&str>) {
    MaterialThemeContext::setup_fonts(font_name);
}

/// Helper function to prepare local fonts from the resources directory
///
/// # Arguments
/// * `font_path` - Optional path to a TTF font file. If None, uses the default MaterialSymbolsOutlined font
///
///   Note: Fonts are only prepared, call load_fonts() to actually load them
pub fn setup_local_fonts(font_path: Option<&str>) {
    MaterialThemeContext::setup_local_fonts(font_path);
}

/// Prepare a local font from pre-loaded byte data
///
/// # Arguments
/// * `font_name` - Name to register the font under (must not contain "MaterialSymbols" for text fonts)
/// * `font_data` - Raw TTF/OTF font bytes (e.g. from `include_bytes!`)
///
/// Note: Fonts are only prepared, call load_fonts() to actually load them
pub fn setup_local_fonts_from_bytes(font_name: &str, font_data: &[u8]) {
    MaterialThemeContext::setup_local_fonts_from_bytes(font_name, font_data);
}

/// Prepare local Material Design themes for the application from JSON files
///
/// This function loads Material Design theme data from JSON files and prepares them for use.
/// Theme data is included at build-time when using the default behavior (None path), or loaded
/// at runtime when a specific path is provided.
///
/// # Arguments
/// * `theme_path` - Optional path to a Material Design theme JSON file:
///   - `Some(path)` - Load theme from the specified file path at runtime
///   - `None` - Use themes that were included at build-time from the build script scan
///
/// # Build-time Theme Inclusion
/// When `theme_path` is `None`, the build script automatically scans for JSON files in:
/// - `resources/` directory
/// - `examples/` directory
///
/// Files matching `*theme*.json` or `*material-theme*.json` patterns are included as constants.
///
/// # Example
/// ```rust
/// # use egui_material3::theme::setup_local_theme;
/// // Use build-time included themes (recommended for production)
/// setup_local_theme(None);
///
/// // Load specific theme file at runtime (useful for development/testing)
/// setup_local_theme(Some("resources/my-custom-theme.json"));
/// setup_local_theme(Some("examples/material-theme6.json"));
/// ```
///
/// # Note
/// Themes are only prepared by this function. Call `load_themes()` after this to actually
/// apply the prepared themes to the global theme context.
pub fn setup_local_theme(theme_path: Option<&str>) {
    MaterialThemeContext::setup_local_theme(theme_path);
}

/// Load all prepared themes to the global theme context
///
/// This function takes themes that were prepared by `setup_local_theme()` and applies
/// the first prepared theme as the active global theme. This makes the theme available
/// to all Material Design components throughout the application.
///
/// # Usage
/// This should be called after all `setup_local_theme()` calls and typically during
/// application initialization.
///
/// # Example
/// ```rust
/// # use egui_material3::theme::{setup_local_theme, load_themes};
/// // Setup and load themes during app initialization
/// setup_local_theme(Some("resources/my-theme.json"));
/// load_themes();  // Apply the prepared theme globally
/// ```
///
/// # Behavior
/// - If multiple themes were prepared, only the first one becomes active
/// - If no themes were prepared, the default built-in theme is used
/// - The active theme becomes the process-wide default: every context without a
///   theme of its own draws with it (see [`MaterialTheme::of`](crate::MaterialTheme::of))
pub fn load_themes() {
    MaterialThemeContext::load_themes();
}

/// Load a Material Design theme directly from a JSON string
///
/// This function parses a Material Design theme JSON string and makes it the process-wide default (the theme of
/// every context that has none of its own).
/// This is useful for loading embedded theme data or dynamically generated themes.
///
/// # Parameters
/// - `json_data`: A JSON string containing the Material Design theme data
///
/// # Returns
/// - `Ok(())` if the theme was successfully loaded
/// - `Err(String)` with an error message if parsing or loading failed
///
/// # Example
/// ```rust,ignore
/// use egui_material3::theme::load_theme_from_json_str;
///
/// const MY_THEME: &str = include_str!("../resources/my-theme.json");
///
/// // Load the theme
/// if let Err(e) = load_theme_from_json_str(MY_THEME) {
///     eprintln!("Failed to load theme: {}", e);
/// }
/// ```
pub fn load_theme_from_json_str(json_data: &str) -> Result<(), String> {
    let theme_file = serde_json::from_str::<MaterialThemeFile>(json_data)
        .map_err(|e| format!("Failed to parse theme JSON: {}", e))?;

    let mut default = lock_process_default();
    default.material_theme = Some(theme_file);
    default.selected_colors.clear();
    Ok(())
}

/// Trait to provide a unified interface for accessing egui Context
pub trait ContextRef {
    fn context_ref(&self) -> &egui::Context;
}

impl ContextRef for egui::Context {
    fn context_ref(&self) -> &egui::Context {
        self
    }
}

impl ContextRef for &egui::Context {
    fn context_ref(&self) -> &egui::Context {
        self
    }
}

/// Load all prepared fonts to the egui context
/// Call this after all setup_*_fonts functions to actually load the fonts
pub fn load_fonts<C: ContextRef>(ctx: C) {
    MaterialThemeContext::load_fonts(ctx.context_ref());
}

/// Update the window/panel background colors based on the current theme
///
/// This function automatically applies the appropriate background colors from the current
/// Material Design theme to the egui context. The background color is selected based on
/// the current theme mode (Light/Dark/Auto) and contrast level (Normal/Medium/High).
///
/// # Arguments
/// * `ctx` - The egui context to update with new background colors
///
/// # Background Color Selection
/// The function selects background colors according to Material Design guidelines:
///
/// **Dark Theme:**
/// - High contrast: `surfaceContainerHighest`
/// - Medium contrast: `surfaceContainerHigh`
/// - Normal contrast: `surface`
///
/// **Light Theme:**
/// - High contrast: `surfaceContainerLowest`
/// - Medium contrast: `surfaceContainerLow`
/// - Normal contrast: `surface`
///
/// **Auto Theme:** Uses `surface` as default
///
/// # Usage
/// This function should be called:
/// - Once during application initialization (after `load_themes()`)
/// - Whenever theme settings change (mode or contrast level)
///
/// # Example
/// ```rust,ignore
/// // During app initialization in eframe::run_native
/// setup_local_theme(Some("my-theme.json"));
/// load_themes();
/// update_window_background(&cc.egui_ctx);  // Apply initial background
///
/// // When theme settings change at runtime
/// fn change_theme_mode(&mut self, ctx: &egui::Context) {
///     // Update theme mode in global context...
///     update_window_background(ctx);  // Apply new background
/// }
/// ```
///
/// # Effects
/// This function updates the following egui visual properties:
/// - `window_fill` - Background color for floating windows
/// - `panel_fill` - Background color for side panels and central panel  
/// - `extreme_bg_color` - Background color for extreme contrast areas
pub fn update_window_background<C: ContextRef>(ctx: C) {
    let ctx = ctx.context_ref();
    if let Ok(theme) = GLOBAL_THEME.lock() {
        // Resolve Auto mode to actual mode based on context
        let mut resolved_theme = theme.clone();
        if resolved_theme.theme_mode == ThemeMode::Auto {
            if ctx.style().visuals.dark_mode {
                resolved_theme.theme_mode = ThemeMode::Dark;
            } else {
                resolved_theme.theme_mode = ThemeMode::Light;
            }
        }
        resolved_theme.dark_mode = resolved_theme.theme_mode == ThemeMode::Dark;

        // Get the appropriate background color from the material theme
        let background_color = match (resolved_theme.theme_mode, resolved_theme.contrast_level) {
            (ThemeMode::Dark, ContrastLevel::High) => {
                resolved_theme.get_color_by_name("surfaceContainerHighest")
            }
            (ThemeMode::Dark, ContrastLevel::Medium) => {
                resolved_theme.get_color_by_name("surfaceContainerHigh")
            }
            (ThemeMode::Dark, _) => resolved_theme.get_color_by_name("surface"),
            (ThemeMode::Light, ContrastLevel::High) => {
                resolved_theme.get_color_by_name("surfaceContainerLowest")
            }
            (ThemeMode::Light, ContrastLevel::Medium) => {
                resolved_theme.get_color_by_name("surfaceContainerLow")
            }
            (ThemeMode::Light, _) => resolved_theme.get_color_by_name("surface"),
            (ThemeMode::Auto, _) => resolved_theme.get_color_by_name("surface"), // Should be unreachable
        };

        // Apply the background color to the context
        let mut visuals = ctx.style().visuals.clone();
        visuals.window_fill = background_color;
        visuals.panel_fill = background_color;
        visuals.extreme_bg_color = background_color;

        let mut style = (*ctx.style()).clone();
        style.visuals = visuals;
        ctx.set_style(style);
    }
    resolved_theme.dark_mode = resolved_theme.theme_mode == ThemeMode::Dark;

    // Get the appropriate background color from the material theme
    let background_color = match (resolved_theme.theme_mode, resolved_theme.contrast_level) {
        (ThemeMode::Dark, ContrastLevel::High) => {
            resolved_theme.get_color_by_name("surfaceContainerHighest")
        }
        (ThemeMode::Dark, ContrastLevel::Medium) => {
            resolved_theme.get_color_by_name("surfaceContainerHigh")
        }
        (ThemeMode::Dark, _) => resolved_theme.get_color_by_name("surface"),
        (ThemeMode::Light, ContrastLevel::High) => {
            resolved_theme.get_color_by_name("surfaceContainerLowest")
        }
        (ThemeMode::Light, ContrastLevel::Medium) => {
            resolved_theme.get_color_by_name("surfaceContainerLow")
        }
        (ThemeMode::Light, _) => resolved_theme.get_color_by_name("surface"),
        (ThemeMode::Auto, _) => resolved_theme.get_color_by_name("surface"), // Should be unreachable
    };

    // Apply the background color to the context
    let mut visuals = ctx.global_style().visuals.clone();
    visuals.window_fill = background_color;
    visuals.panel_fill = background_color;
    visuals.extreme_bg_color = background_color;

    let mut style = (*ctx.global_style()).clone();
    style.visuals = visuals;
    ctx.set_global_style(style);
}

/// The colour named `name` in the process-wide default theme, for its
/// current light/dark state.
///
/// Deprecated: it ignores the theme set on a context, so a widget drawn in
/// a context with its own theme gets another context's colours. Use
/// `MaterialTheme::of(ctx).color(ColorRole::..)`. The shim still reads the
/// default that every context without its own theme follows.
#[deprecated(
    note = "reads the process-wide theme; use MaterialTheme::of(ctx).color(ColorRole::..)"
)]
pub fn get_global_color(name: &str) -> Color32 {
    let theme = lock_process_default();
    theme.get_color_by_name_for_mode(name, theme.dark_mode)
}

/// The colour of a typed role in the process-wide default theme, for its
/// current light/dark state.
///
/// Deprecated for the same reason as [`get_global_color`]: use
/// `MaterialTheme::of(ctx).color(role)`.
#[deprecated(note = "reads the process-wide theme; use MaterialTheme::of(ctx).color(role)")]
pub fn get_global_color_role(role: ColorRole) -> Color32 {
    lock_process_default().color(role)
}

/// Detect OS theme preference using the dark-light crate (desktop platforms only)
///
/// The detection needs the `system-theme` cargo feature. Without it, and on
/// Android, this function returns `ThemeMode::Light`: an app that wants to
/// follow the OS without the feature reads the preference itself (egui's
/// `ctx.system_theme()`, or JNI on Android) and sets the mode it chose.
///
/// # Returns
/// - `ThemeMode::Dark` if OS dark mode is detected
/// - `ThemeMode::Light` if OS light mode is detected, on unsupported
///   platforms, or without the `system-theme` feature
pub fn detect_os_theme() -> ThemeMode {
    #[cfg(all(feature = "system-theme", not(target_os = "android")))]
    {
        match dark_light::detect() {
            Ok(dark_light::Mode::Dark) => ThemeMode::Dark,
            Ok(dark_light::Mode::Light) => ThemeMode::Light,
            Ok(dark_light::Mode::Unspecified) => ThemeMode::Light, // Default to Light when unspecified
            Err(_) => ThemeMode::Light, // Default to Light on detection error
        }
    }

    #[cfg(any(not(feature = "system-theme"), target_os = "android"))]
    {
        // Default to Light on Android and without the `system-theme`
        // feature - apps should provide their own detector
        ThemeMode::Light
    }
}

/// Apply the Material Design 3 theme to the egui context
///
/// This function applies the current global theme to the egui visual system,
/// comprehensively mapping Material Design 3 color roles to egui visuals.
///
/// # Material Design 3 Color Mappings
///
/// ## Widget States
/// - **Noninteractive** (disabled): surface, surfaceVariant, outlineVariant, onSurfaceVariant
/// - **Inactive** (default): primary with low opacity, outline, onSurface
/// - **Hovered**: primary with medium opacity, outline, onSurface
/// - **Active** (pressed/selected): primary, onPrimary, primaryContainer
/// - **Open** (menus/dropdowns): primaryContainer, onPrimaryContainer, outline
///
/// ## Backgrounds
/// - **window_fill**: surface
/// - **panel_fill**: surface
/// - **faint_bg_color**: surfaceContainerLow
/// - **extreme_bg_color**: surfaceContainerLowest
/// - **code_bg_color**: surfaceContainerHighest
///
/// ## Text & Interaction
/// - **override_text_color**: onSurface
/// - **text_cursor**: primary
/// - **hyperlink_color**: primary
/// - **selection**: primary
///
/// ## Feedback Colors
/// - **error_fg_color**: error
/// - **warn_fg_color**: tertiary
///
/// ## Strokes & Shadows
/// - **window_stroke**: outlineVariant
/// - **window_shadow**: shadow
/// - **popup_shadow**: shadow
///
/// # Parameters
/// - `ctx`: The egui context to apply the theme to
/// - `os_theme_detector`: Optional function to detect OS theme mode when `ThemeMode::Auto` is set.
///   If not provided, uses the default `detect_os_theme()` function.
///
/// # Example
/// ```rust,no_run
/// use egui_material3::theme::{apply_theme, ThemeMode};
/// # let egui_ctx = egui::Context::default();
///
/// // Use default OS theme detection
/// apply_theme::<_, fn() -> ThemeMode>(&egui_ctx, None);
///
/// // Provide custom theme detection (e.g., for Android)
/// apply_theme(&egui_ctx, Some(|| {
///     // Custom Android theme detection logic
///     ThemeMode::Dark
/// }));
/// ```
pub fn apply_theme<C, F>(ctx: C, os_theme_detector: Option<F>)
where
    C: ContextRef,
    F: FnOnce() -> ThemeMode,
{
    let ctx = ctx.context_ref();
    let theme = resolve_mode(process_default(), os_theme_detector);
    // Keep the default's resolved dark state in sync, so contexts that follow
    // the default (and the deprecated `get_global_color`) pick the same
    // light/dark scheme as the visuals, including in Auto mode.
    lock_process_default().dark_mode = theme.dark_mode;
    install_visuals(ctx, &theme);
}

/// Applies `settings` to `ctx` alone: egui's visuals, the Material type
/// scale, and the [`MaterialTheme`](crate::MaterialTheme) every widget in
/// `ctx` draws with. Other contexts, and the process-wide default, are not
/// touched, so two viewports (or two parallel tests) can use different
/// themes. `os_theme_detector` resolves [`ThemeMode::Auto`] as in
/// [`apply_theme`].
///
/// Read the settings back with [`theme_context_of`]; undo with
/// [`MaterialTheme::clear`](crate::MaterialTheme::clear).
///
/// # Example
/// ```rust
/// use egui_material3::theme::{apply_theme_context, MaterialThemeContext, ThemeMode};
/// use egui_material3::{ColorRole, MaterialTheme};
///
/// let ctx = egui::Context::default();
/// let settings = MaterialThemeContext {
///     theme_mode: ThemeMode::Dark,
///     ..Default::default()
/// };
/// apply_theme_context(&ctx, &settings, None::<fn() -> ThemeMode>);
/// assert!(MaterialTheme::of(&ctx).is_dark, "the context is dark");
/// let _surface = MaterialTheme::of(&ctx).color(ColorRole::Surface);
/// ```
pub fn apply_theme_context<F>(
    ctx: &egui::Context,
    settings: &MaterialThemeContext,
    os_theme_detector: Option<F>,
) where
    F: FnOnce() -> ThemeMode,
{
    let resolved = resolve_mode(settings.clone(), os_theme_detector);
    install_visuals(ctx, &resolved);
    // The density and type scale are not part of the settings: keep the ones
    // the context already has.
    let theme = crate::MaterialTheme::from_context(&resolved)
        .with_density(crate::MaterialTheme::density_of(ctx))
        .with_type_scale(crate::MaterialTheme::type_scale_of(ctx));
    crate::MaterialTheme::set(ctx, theme);
    // Keep the requested mode (Auto stays Auto) with its resolved dark state.
    let stored = MaterialThemeContext {
        dark_mode: resolved.dark_mode,
        ..settings.clone()
    };
    ctx.data_mut(|d| d.insert_temp(settings_id(), Arc::new(stored)));
}

fn settings_id() -> egui::Id {
    egui::Id::unique("egui_material3::MaterialThemeContext")
}

/// The theme settings of `ctx`: the ones last given to
/// [`apply_theme_context`] for it, or else a copy of the process-wide
/// default. The per-context replacement for [`get_theme_mode`],
/// [`get_contrast_level`] and reading [`get_global_theme`].
pub fn theme_context_of(ctx: &egui::Context) -> MaterialThemeContext {
    ctx.data(|d| d.get_temp::<Arc<MaterialThemeContext>>(settings_id()))
        .map_or_else(process_default, |settings| (*settings).clone())
}

/// Forgets the settings [`apply_theme_context`] stored for `ctx`.
pub(crate) fn clear_context_settings(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<Arc<MaterialThemeContext>>(settings_id()));
}

/// `theme` with Auto resolved through `os_theme_detector` (or
/// [`detect_os_theme`]) and `dark_mode` set to match.
fn resolve_mode<F>(
    mut theme: MaterialThemeContext,
    os_theme_detector: Option<F>,
) -> MaterialThemeContext
where
    F: FnOnce() -> ThemeMode,
{
    let dark = match theme.theme_mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::Auto => {
            let detected_mode = if let Some(detector) = os_theme_detector {
                detector()
            } else {
                detect_os_theme()
            };
            theme.theme_mode = detected_mode; // Resolve Auto to detected OS theme
            match detected_mode {
                ThemeMode::Dark => true,
                ThemeMode::Light | ThemeMode::Auto => false,
            }
        }
    };
    theme.dark_mode = dark;
    theme
}

/// Sets egui's visuals and the Material type scale on `ctx` from a theme
/// whose mode [`resolve_mode`] has resolved.
fn install_visuals(ctx: &egui::Context, theme: &MaterialThemeContext) {
    let mut visuals = if theme.dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    // Extract Material Design 3 color roles
    let primary = theme.get_primary_color();
    let on_primary = theme.get_on_primary_color();
    let primary_container = theme.get_color_by_name("primaryContainer");
    let on_primary_container = theme.get_color_by_name("onPrimaryContainer");

    let tertiary = theme.get_color_by_name("tertiary");

    let error = theme.get_color_by_name("error");

    let surface = theme.get_surface_color(visuals.dark_mode);
    let on_surface = theme.get_color_by_name("onSurface");
    let surface_variant = theme.get_color_by_name("surfaceVariant");
    let on_surface_variant = theme.get_color_by_name("onSurfaceVariant");

    let surface_container_high = theme.get_color_by_name("surfaceContainerHigh");
    let surface_container_highest = theme.get_color_by_name("surfaceContainerHighest");
    let surface_container_low = theme.get_color_by_name("surfaceContainerLow");
    let surface_container_lowest = theme.get_color_by_name("surfaceContainerLowest");

    let outline = theme.get_color_by_name("outline");
    let outline_variant = theme.get_color_by_name("outlineVariant");

    let inverse_surface = theme.get_color_by_name("inverseSurface");
    let inverse_primary = theme.get_color_by_name("inversePrimary");

    let shadow = theme.get_color_by_name("shadow");

    // === Selection colors ===
    visuals.selection.bg_fill = inverse_surface;
    visuals.selection.stroke.color = inverse_primary;

    // === Hyperlink ===
    visuals.hyperlink_color = primary;

    // === Widget colors (noninteractive, inactive, hovered, active, open) ===

    // Noninteractive widgets (disabled state)
    visuals.widgets.noninteractive.bg_fill = surface;
    visuals.widgets.noninteractive.weak_bg_fill = surface_variant;
    visuals.widgets.noninteractive.bg_stroke.color = outline_variant;
    visuals.widgets.noninteractive.fg_stroke.color = on_surface_variant;

    // Inactive widgets (default state)
    visuals.widgets.inactive.weak_bg_fill = surface_container_highest;
    visuals.widgets.inactive.bg_fill =
        egui::Color32::from_rgba_unmultiplied(primary.r(), primary.g(), primary.b(), 20);
    visuals.widgets.inactive.bg_stroke.color = outline;
    visuals.widgets.inactive.fg_stroke.color = on_surface;

    // Hovered widgets
    visuals.widgets.hovered.weak_bg_fill = surface_container_high;
    visuals.widgets.hovered.bg_fill =
        egui::Color32::from_rgba_unmultiplied(primary.r(), primary.g(), primary.b(), 40);
    visuals.widgets.hovered.bg_stroke.color = outline;
    visuals.widgets.hovered.fg_stroke.color = on_surface;

    // Active widgets (pressed/selected state)
    visuals.widgets.active.weak_bg_fill = primary_container;
    visuals.widgets.active.bg_fill = primary;
    visuals.widgets.active.bg_stroke.color = primary;
    visuals.widgets.active.fg_stroke.color = on_primary;

    // Open widgets (menus, dropdowns)
    visuals.widgets.open.weak_bg_fill = surface_container_low;
    visuals.widgets.open.bg_fill = primary_container;
    visuals.widgets.open.bg_stroke.color = outline;
    visuals.widgets.open.fg_stroke.color = on_primary_container;

    // === Background colors ===
    visuals.window_fill = surface;
    visuals.panel_fill = surface;
    visuals.faint_bg_color = surface_container_low;
    visuals.extreme_bg_color = surface_container_lowest;
    visuals.code_bg_color = surface_container_highest;

    // === Text colors ===
    visuals.override_text_color = Some(on_surface);
    visuals.text_cursor.stroke.color = primary;

    // === Error and warning colors ===
    visuals.error_fg_color = error;
    visuals.warn_fg_color = tertiary;

    // === Window stroke ===
    visuals.window_stroke.color = outline_variant;
    visuals.window_stroke.width = 1.0;

    // === Window shadow ===
    visuals.window_shadow.color = shadow;
    visuals.popup_shadow.color = shadow;

    ctx.set_visuals(visuals);
    crate::tokens::typography::apply_text_styles(ctx);
}

// ============================================================================
// Theme Management Utilities
// ============================================================================

/// The theme mode of the process-wide default.
///
/// Deprecated: use `theme_context_of(ctx).theme_mode`, which honours the
/// settings applied to that context.
#[deprecated(note = "reads the process-wide theme; use theme_context_of(ctx).theme_mode")]
pub fn get_theme_mode() -> ThemeMode {
    lock_process_default().theme_mode
}

/// Sets the theme mode of the process-wide default. Contexts without a
/// theme of their own follow it; call [`apply_theme`] to update their
/// visuals too.
///
/// Deprecated: use [`apply_theme_context`] with the mode in its settings.
#[deprecated(note = "changes the process-wide theme; use apply_theme_context(ctx, &settings, ..)")]
pub fn set_theme_mode(mode: ThemeMode) {
    lock_process_default().theme_mode = mode;
}

/// The contrast level of the process-wide default.
///
/// Deprecated: use `theme_context_of(ctx).contrast_level`.
#[deprecated(note = "reads the process-wide theme; use theme_context_of(ctx).contrast_level")]
pub fn get_contrast_level() -> ContrastLevel {
    lock_process_default().contrast_level
}

/// Sets the contrast level of the process-wide default. Contexts without a
/// theme of their own follow it.
///
/// Deprecated: use [`apply_theme_context`] with the level in its settings.
#[deprecated(note = "changes the process-wide theme; use apply_theme_context(ctx, &settings, ..)")]
pub fn set_contrast_level(level: ContrastLevel) {
    lock_process_default().contrast_level = level;
}
