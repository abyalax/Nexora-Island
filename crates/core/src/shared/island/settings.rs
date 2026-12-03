//! Settings schema for the Dynamic Island surface.
//!
//! Ported from the original Windhawk mod's `==WindhawkModSettings==` block. Windhawk no longer owns these
//! values here; they are a plain JSON file (see `winshell_platform::config`). Phase 1 only carries the
//! settings the ported features (Idle View: clock, battery, pagination dots) actually use — see
//! `docs/island-port-roadmap.md` for the settings that still need a home once their feature lands.

use serde::{Deserialize, Serialize};

/// Where the island sits on its target monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
  TopCenter,
  TopLeft,
  TopRight,
  BottomCenter,
  BottomLeft,
  BottomRight,
}

impl Position {
  pub const ALL: [Position; 6] = [
    Position::TopCenter,
    Position::TopLeft,
    Position::TopRight,
    Position::BottomCenter,
    Position::BottomLeft,
    Position::BottomRight,
  ];

  /// `true` for the three positions pinned to the bottom edge.
  pub fn is_bottom(self) -> bool {
    matches!(self, Position::BottomCenter | Position::BottomLeft | Position::BottomRight)
  }
}

impl Default for Position {
  fn default() -> Self {
    Position::TopCenter
  }
}

/// Which connected display should host the island (`TargetMonitor` in the original mod).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetMonitor {
  Primary,
  /// 1-based display index ("Display 1" .. "Display 5" in the original settings UI).
  Index(u8),
  /// Follow whichever monitor the mouse cursor is currently over.
  Follow,
}

impl Default for TargetMonitor {
  fn default() -> Self {
    TargetMonitor::Primary
  }
}

/// Overall silhouette of the island's background.
///
/// `Notch` (flush to the top edge, square top corners) needs an asymmetric clip geometry that
/// `Windows.UI.Composition`'s `RoundedRectangleGeometry` cannot express on its own — see the roadmap doc.
/// Phase 1 implements `Pill` and `W11Box`; `Notch` is accepted and stored but renders as `W11Box` for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeStyle {
  Default,
  W11,
  Notch,
}

impl Default for ShapeStyle {
  fn default() -> Self {
    ShapeStyle::Default
  }
}

/// Curated color theme, or a user's own hex colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreset {
  Obsidian,
  Graphite,
  Slate,
  Nord,
  Evergreen,
  Espresso,
  Plum,
  Porcelain,
  Custom,
}

impl Default for ThemePreset {
  fn default() -> Self {
    ThemePreset::Obsidian
  }
}

/// 12-hour / 24-hour / follow the Windows locale setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockFormat {
  System,
  H12,
  H24,
}

impl Default for ClockFormat {
  fn default() -> Self {
    ClockFormat::System
  }
}

impl ClockFormat {
  /// Resolves this setting to a concrete 24-hour/12-hour choice for `clock::glyphs_for_time`.
  /// `H12`/`H24` are explicit overrides and ignore the OS entirely; `System` defers to
  /// `system_is_24h`, which the caller reads from the OS locale (see
  /// `winshell_platform::locale::system_uses_24_hour_clock`) — kept as a plain `bool` parameter here,
  /// rather than calling into `winshell-platform` directly, so this stays pure and unit-testable.
  pub fn resolve_is_24h(self, system_is_24h: bool) -> bool {
    match self {
      ClockFormat::System => system_is_24h,
      ClockFormat::H12 => false,
      ClockFormat::H24 => true,
    }
  }
}

/// Appearance & position settings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
  pub position: Position,
  pub target_monitor: TargetMonitor,
  pub offset_x: i32,
  pub offset_y: i32,
  pub border_merged_mode: bool,
  pub shape_style: ShapeStyle,
  /// 0.8 .. 2.5 in the original; stored as a float rather than the mod's quoted-string enum.
  pub size_scale: f32,
  pub auto_dpi_scale: bool,
}

impl Default for Appearance {
  fn default() -> Self {
    Appearance {
      position: Position::TopCenter,
      target_monitor: TargetMonitor::Primary,
      offset_x: 0,
      offset_y: 0,
      border_merged_mode: false,
      shape_style: ShapeStyle::Default,
      size_scale: 1.0,
      auto_dpi_scale: true,
    }
  }
}

/// Behavior & visibility settings.
///
/// `expand_on_hover`, the two auto-hide fields and `unhide_on_hover` are all about the expanded
/// dashboard (Phase 2+); they are carried here so the config file format is stable, but Phase 1's Idle
/// View ignores them (it never expands or auto-hides yet).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
  pub always_on_top: bool,
  pub expand_on_hover: bool,
  /// Seconds of inactivity before auto-hide; 0 = never, -1 = instantly. See the original mod's
  /// `AutoHideIdleSeconds` options.
  pub auto_hide_idle_seconds: i32,
  pub auto_hide_fullscreen: bool,
  pub unhide_on_hover: bool,
}

impl Default for Behavior {
  fn default() -> Self {
    Behavior {
      always_on_top: true,
      expand_on_hover: true,
      auto_hide_idle_seconds: 0,
      auto_hide_fullscreen: true,
      unhide_on_hover: true,
    }
  }
}

/// Clock-face settings used by the Idle View.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clock {
  pub format: ClockFormat,
  pub show_seconds: bool,
}

impl Default for Clock {
  fn default() -> Self {
    Clock {
      format: ClockFormat::System,
      show_seconds: false,
    }
  }
}

/// Everything the Phase-1 Idle View (and the window/placement code around it) reads.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IslandSettings {
  pub appearance: Appearance,
  pub behavior: Behavior,
  pub clock: Clock,
  pub theme_preset: ThemePreset,
  /// 35 .. 100; applied as the background sprite's alpha.
  pub pill_opacity: u8,
}

impl Default for IslandSettings {
  fn default() -> Self {
    IslandSettings {
      appearance: Appearance::default(),
      behavior: Behavior::default(),
      clock: Clock::default(),
      theme_preset: ThemePreset::default(),
      pill_opacity: 96,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_match_the_original_mod_documented_defaults() {
    let s = IslandSettings::default();
    assert_eq!(s.appearance.position, Position::TopCenter);
    assert_eq!(s.appearance.target_monitor, TargetMonitor::Primary);
    assert_eq!(s.appearance.size_scale, 1.0);
    assert!(s.behavior.always_on_top);
    assert_eq!(s.behavior.auto_hide_idle_seconds, 0);
    assert_eq!(s.theme_preset, ThemePreset::Obsidian);
    assert_eq!(s.pill_opacity, 96);
  }

  #[test]
  fn round_trips_through_json() {
    let mut s = IslandSettings::default();
    s.appearance.position = Position::BottomLeft;
    s.appearance.target_monitor = TargetMonitor::Index(2);
    s.theme_preset = ThemePreset::Nord;
    let json = serde_json::to_string(&s).expect("serialize");
    let back: IslandSettings = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, s);
  }

  #[test]
  fn a_partial_or_empty_document_falls_back_to_defaults_field_by_field() {
    // `#[serde(default)]` on every struct means an old/partial config file (or a config written
    // by a future version with new fields) never fails to load; missing fields just take their
    // default rather than the whole file being rejected.
    let s: IslandSettings = serde_json::from_str("{}").expect("empty object uses all defaults");
    assert_eq!(s, IslandSettings::default());
  }

  #[test]
  fn bottom_positions_are_identified() {
    for p in Position::ALL {
      assert_eq!(p.is_bottom(), matches!(p, Position::BottomCenter | Position::BottomLeft | Position::BottomRight));
    }
  }

  #[test]
  fn explicit_overrides_ignore_the_system_reading() {
    assert!(!ClockFormat::H12.resolve_is_24h(true));
    assert!(ClockFormat::H24.resolve_is_24h(false));
  }

  #[test]
  fn system_format_follows_the_os_reading() {
    assert!(ClockFormat::System.resolve_is_24h(true));
    assert!(!ClockFormat::System.resolve_is_24h(false));
  }
}
