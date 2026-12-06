//! Accessibility helpers — no-op stubs for egui 0.33 compatibility.
//!
//! egui 0.33 does not expose AccessKit types (Role, accesskit module).
//! Widgets still function visually; screen-reader annotations are skipped.

use egui::{Response, Sense};

/// Compat shim: egui 0.33 has no IdSalt; use egui::Id directly.
pub type IdSalt = egui::Id;

/// Compat shim: egui 0.33 has no AsIdSalt; any Hash + 'static qualifies.
pub trait AsIdSalt: std::hash::Hash + 'static {}
impl<T: std::hash::Hash + 'static> AsIdSalt for T {}

/// AccessKit role stub (egui 0.37 compat shim).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Role {
    Button,
    CheckBox,
    ComboBox,
    Dialog,
    Group,
    Label,
    List,
    ListBox,
    ListBoxOption,
    ListItem,
    Menu,
    MenuItem,
    MenuItemCheckBox,
    MenuItemRadio,
    Pane,
    ProgressIndicator,
    RadioButton,
    RadioGroup,
    Search,
    SearchInput,
    Slider,
    SpinButton,
    Status,
    Switch,
    Tab,
    Toolbar,
    Tree,
    TreeItem,
}

/// Returns `sense` when enabled; hover-only when disabled.
pub fn sense(enabled: bool, sense: Sense) -> Sense {
    if enabled {
        sense
    } else {
        Sense::hover()
    }
}

/// No-op: egui 0.33 has no AccessKit role reporting.
pub fn describe(
    _response: &Response,
    _role: Role,
    _enabled: bool,
    _label: &str,
    _selected: Option<bool>,
) {
}

/// No-op: egui 0.33 has no AccessKit role reporting.
pub fn button(_response: &Response, _enabled: bool, _label: &str) {}

/// No-op: egui 0.33 has no AccessKit role reporting.
pub fn toggle(_response: &Response, _role: Role, _enabled: bool, _label: &str, _selected: bool) {}

/// No-op: egui 0.33 has no AccessKit role reporting.
pub fn slider(_response: &Response, _enabled: bool, _label: &str, _value: f64) {}
