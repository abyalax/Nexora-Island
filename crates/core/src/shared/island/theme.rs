//! Color themes, ported verbatim (same colors) from the original mod's theme preset table and its
//! default custom-color settings (`PillBgColor`, `TextPrimaryColor`, `TextSecondaryColor`,
//! `ContourBorderHex`, `CustomAccentHex`). The source hex string is kept in the doc comment on each
//! constant and checked against `Color::parse_hex` in the tests below, so the two stay in sync.

use super::settings::ThemePreset;

/// 8-bit RGBA, straight (not premultiplied) alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
  pub r: u8,
  pub g: u8,
  pub b: u8,
  pub a: u8,
}

impl Color {
  pub const fn opaque(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
  }

  pub fn with_alpha(self, a: u8) -> Color {
    Color { a, ..self }
  }

  /// Parses `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA` (the `#` is optional), matching the flexible
  /// forms the mod's own hex settings accept.
  pub fn parse_hex(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    let expand = |c: u8| c * 17; // "F" -> "FF"
    let hex = |slice: &str| u8::from_str_radix(slice, 16).ok();
    match s.len() {
      3 => Some(Color {
        r: expand(hex(&s[0..1])?),
        g: expand(hex(&s[1..2])?),
        b: expand(hex(&s[2..3])?),
        a: 255,
      }),
      4 => Some(Color {
        r: expand(hex(&s[0..1])?),
        g: expand(hex(&s[1..2])?),
        b: expand(hex(&s[2..3])?),
        a: expand(hex(&s[3..4])?),
      }),
      6 => Some(Color {
        r: hex(&s[0..2])?,
        g: hex(&s[2..4])?,
        b: hex(&s[4..6])?,
        a: 255,
      }),
      8 => Some(Color {
        r: hex(&s[0..2])?,
        g: hex(&s[2..4])?,
        b: hex(&s[4..6])?,
        a: hex(&s[6..8])?,
      }),
      _ => None,
    }
  }
}

/// Resolved colors for one theme: background, two text tones, border and accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
  pub background: Color,
  pub text_primary: Color,
  pub text_secondary: Color,
  pub border: Color,
  pub accent: Color,
}

/// Default accent (`#4cc9f0`), used by every preset.
const ACCENT: Color = Color::opaque(76, 201, 240);

impl Theme {
  pub fn for_preset(preset: ThemePreset) -> Theme {
    match preset {
      ThemePreset::Obsidian => OBSIDIAN,
      ThemePreset::Graphite => GRAPHITE,
      ThemePreset::Slate => SLATE,
      ThemePreset::Nord => NORD,
      ThemePreset::Evergreen => EVERGREEN,
      ThemePreset::Espresso => ESPRESSO,
      ThemePreset::Plum => PLUM,
      ThemePreset::Porcelain => PORCELAIN,
      // No custom-color UI yet (Phase 1 has no settings editor) - fall back to the default theme.
      ThemePreset::Custom => OBSIDIAN,
    }
  }
}

/// `#08080A` / `#FFFFFF` / `#9B9BA5` / `#1E1E22`
const OBSIDIAN: Theme = Theme {
  background: Color::opaque(8, 8, 10),
  text_primary: Color::opaque(255, 255, 255),
  text_secondary: Color::opaque(155, 155, 165),
  border: Color::opaque(30, 30, 34),
  accent: ACCENT,
};

/// `#1C1C1E` / `#FFFFFF` / `#A8A8AE` / `#323236`
const GRAPHITE: Theme = Theme {
  background: Color::opaque(28, 28, 30),
  text_primary: Color::opaque(255, 255, 255),
  text_secondary: Color::opaque(168, 168, 174),
  border: Color::opaque(50, 50, 54),
  accent: ACCENT,
};

/// `#111721` / `#E9EEF6` / `#92A2B8` / `#232C3A`
const SLATE: Theme = Theme {
  background: Color::opaque(17, 23, 33),
  text_primary: Color::opaque(233, 238, 246),
  text_secondary: Color::opaque(146, 162, 184),
  border: Color::opaque(35, 44, 58),
  accent: ACCENT,
};

/// `#2E3440` / `#ECEFF4` / `#A7B0C0` / `#3B4252`
const NORD: Theme = Theme {
  background: Color::opaque(46, 52, 64),
  text_primary: Color::opaque(236, 239, 244),
  text_secondary: Color::opaque(167, 176, 192),
  border: Color::opaque(59, 66, 82),
  accent: ACCENT,
};

/// `#0C1512` / `#E4F1EA` / `#8CAE9D` / `#1A2A23`
const EVERGREEN: Theme = Theme {
  background: Color::opaque(12, 21, 18),
  text_primary: Color::opaque(228, 241, 234),
  text_secondary: Color::opaque(140, 174, 157),
  border: Color::opaque(26, 42, 35),
  accent: ACCENT,
};

/// `#1A1512` / `#F6EEE7` / `#B7A395` / `#2E2420`
const ESPRESSO: Theme = Theme {
  background: Color::opaque(26, 21, 18),
  text_primary: Color::opaque(246, 238, 231),
  text_secondary: Color::opaque(183, 163, 149),
  border: Color::opaque(46, 36, 32),
  accent: ACCENT,
};

/// `#16111C` / `#F1EAF6` / `#AC9BB9` / `#281F33`
const PLUM: Theme = Theme {
  background: Color::opaque(22, 17, 28),
  text_primary: Color::opaque(241, 234, 246),
  text_secondary: Color::opaque(172, 155, 185),
  border: Color::opaque(40, 31, 51),
  accent: ACCENT,
};

/// `#F5F6F8` / `#14161A` / `#5B6270` / `#D8DBE1` (the one light theme)
const PORCELAIN: Theme = Theme {
  background: Color::opaque(245, 246, 248),
  text_primary: Color::opaque(20, 22, 26),
  text_secondary: Color::opaque(91, 98, 112),
  border: Color::opaque(216, 219, 225),
  accent: ACCENT,
};

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_every_hex_digit_count() {
    assert_eq!(Color::parse_hex("#fff"), Some(Color::opaque(255, 255, 255)));
    assert_eq!(Color::parse_hex("08f3"), Some(Color { r: 0, g: 136, b: 255, a: 51 }));
    assert_eq!(Color::parse_hex("#08080A"), Some(Color::opaque(8, 8, 10)));
    assert_eq!(Color::parse_hex("0D0D0FB0"), Some(Color { r: 13, g: 13, b: 15, a: 176 }));
    assert_eq!(Color::parse_hex("#12"), None);
  }

  /// Keeps the hardcoded preset literals above honest against the same hex strings documented on
  /// each constant (and in the mod's own theme table), parsed independently by `Color::parse_hex`.
  #[test]
  fn theme_table_matches_hex_strings_from_the_mod_source() {
    let cases: [(ThemePreset, &str, &str, &str, &str); 8] = [
      (ThemePreset::Obsidian, "#08080A", "#FFFFFF", "#9B9BA5", "#1E1E22"),
      (ThemePreset::Graphite, "#1C1C1E", "#FFFFFF", "#A8A8AE", "#323236"),
      (ThemePreset::Slate, "#111721", "#E9EEF6", "#92A2B8", "#232C3A"),
      (ThemePreset::Nord, "#2E3440", "#ECEFF4", "#A7B0C0", "#3B4252"),
      (ThemePreset::Evergreen, "#0C1512", "#E4F1EA", "#8CAE9D", "#1A2A23"),
      (ThemePreset::Espresso, "#1A1512", "#F6EEE7", "#B7A395", "#2E2420"),
      (ThemePreset::Plum, "#16111C", "#F1EAF6", "#AC9BB9", "#281F33"),
      (ThemePreset::Porcelain, "#F5F6F8", "#14161A", "#5B6270", "#D8DBE1"),
    ];
    for (p, bg, text, text2, border) in cases {
      let t = Theme::for_preset(p);
      assert_eq!(t.background, Color::parse_hex(bg).unwrap(), "{bg}");
      assert_eq!(t.text_primary, Color::parse_hex(text).unwrap(), "{text}");
      assert_eq!(t.text_secondary, Color::parse_hex(text2).unwrap(), "{text2}");
      assert_eq!(t.border, Color::parse_hex(border).unwrap(), "{border}");
      assert_eq!(t.accent, Color::parse_hex("#4cc9f0").unwrap());
    }
  }

  #[test]
  fn with_alpha_only_changes_the_alpha_channel() {
    let c = Color::opaque(10, 20, 30).with_alpha(128);
    assert_eq!(c, Color { r: 10, g: 20, b: 30, a: 128 });
  }
}
