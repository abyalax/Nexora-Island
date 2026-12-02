//! Pure clock-face logic for the Idle View: which glyphs to show for a given time, and which of the
//! seven classic LCD segments (`a` top .. `g` middle) light up for each digit.
//!
//! Composition (`windows::UI::Composition`) has no native text layer, and standing up real text
//! (DirectWrite rendered through a GDI-interop composition surface) is real, non-trivial Win32/WinRT
//! plumbing that is out of scope for a first pass nobody can compile-check off of Windows - see
//! `docs/island-port-roadmap.md`. A seven-segment face is drawn entirely from the rounded-rect sprites
//! the rest of this codebase already uses, so this module only has to decide *which* segments are lit;
//! `winshell-app`'s `features::island::clock_face` turns that into sprites.

/// One of the seven segments of a classic LCD/LED digit, laid out like this:
/// ```text
///  _a_
/// f   b
///  _g_
/// e   c
///  _d_
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Segment {
  A,
  B,
  C,
  D,
  E,
  F,
  G,
}

impl Segment {
  pub const ALL: [Segment; 7] = [
    Segment::A,
    Segment::B,
    Segment::C,
    Segment::D,
    Segment::E,
    Segment::F,
    Segment::G,
  ];
}

/// Which segments are lit for each digit 0-9, indexed `[a, b, c, d, e, f, g]`.
const DIGIT_SEGMENTS: [[bool; 7]; 10] = [
  [true, true, true, true, true, true, false],    // 0
  [false, true, true, false, false, false, false], // 1
  [true, true, false, true, true, false, true],    // 2
  [true, true, true, true, false, false, true],    // 3
  [false, true, true, false, false, true, true],   // 4
  [true, false, true, true, false, true, true],    // 5
  [true, false, true, true, true, true, true],     // 6
  [true, true, true, false, false, false, false],  // 7
  [true, true, true, true, true, true, true],      // 8
  [true, true, true, true, false, true, true],     // 9
];

/// `true` when `segment` is lit for `digit` (0-9). Out-of-range digits light nothing (all segments off)
/// rather than panicking, so a caller formatting an already-validated time never has to handle an error
/// here too.
pub fn is_lit(digit: u8, segment: Segment) -> bool {
  let Some(row) = DIGIT_SEGMENTS.get(digit as usize) else {
    return false;
  };
  row[segment_index(segment)]
}

fn segment_index(segment: Segment) -> usize {
  match segment {
    Segment::A => 0,
    Segment::B => 1,
    Segment::C => 2,
    Segment::D => 3,
    Segment::E => 4,
    Segment::F => 5,
    Segment::G => 6,
  }
}

/// One character of the clock face: a digit, or the `:` separator (always drawn as two dots, not
/// segments - see `clock_face::build`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
  Digit(u8),
  Colon,
}

/// `hour24` is 0-23. Converts to the digit/colon sequence to render, honoring 12h/24h and
/// show-seconds, matching the original mod's `ClockFormat` / `ShowSeconds` settings. 12-hour mode never
/// shows a leading zero on the hour (`9:07`, not `09:07`), matching the mod's own clock rendering;
/// 24-hour mode always shows two hour digits.
pub fn glyphs_for_time(hour24: u8, minute: u8, second: Option<u8>, is_24h: bool) -> Vec<Glyph> {
  let mut out = Vec::with_capacity(8);
  if is_24h {
    push_digits(&mut out, hour24, true);
  } else {
    let h12 = to_12h(hour24);
    push_digits(&mut out, h12, false);
  }
  out.push(Glyph::Colon);
  push_digits(&mut out, minute, true);
  if let Some(s) = second {
    out.push(Glyph::Colon);
    push_digits(&mut out, s, true);
  }
  out
}

/// `0 -> 12`, `13 -> 1`, otherwise unchanged. `hour24` is assumed to already be in `0..=23`.
pub fn to_12h(hour24: u8) -> u8 {
  match hour24 % 12 {
    0 => 12,
    h => h,
  }
}

/// Whether `hour24` is in the AM or PM half of the day (for a future AM/PM indicator - see the
/// roadmap doc; nothing renders this yet since it needs real text).
pub fn is_pm(hour24: u8) -> bool {
  hour24 >= 12
}

fn push_digits(out: &mut Vec<Glyph>, value: u8, pad: bool) {
  if value >= 10 || pad {
    out.push(Glyph::Digit(value / 10));
  }
  out.push(Glyph::Digit(value % 10));
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn zero_and_eight_are_the_opposite_extremes() {
    assert_eq!(DIGIT_SEGMENTS[0], [true, true, true, true, true, true, false]);
    assert_eq!(DIGIT_SEGMENTS[8], [true; 7]);
    assert!(is_lit(0, Segment::A) && !is_lit(0, Segment::G));
    assert!(is_lit(1, Segment::B) && is_lit(1, Segment::C));
    for s in Segment::ALL {
      assert!(!is_lit(1, s) || matches!(s, Segment::B | Segment::C));
    }
  }

  #[test]
  fn out_of_range_digit_lights_nothing() {
    for s in Segment::ALL {
      assert!(!is_lit(10, s));
    }
  }

  #[test]
  fn twelve_hour_wrap_around() {
    assert_eq!(to_12h(0), 12);
    assert_eq!(to_12h(12), 12);
    assert_eq!(to_12h(13), 1);
    assert_eq!(to_12h(23), 11);
    assert_eq!(to_12h(9), 9);
  }

  #[test]
  fn am_pm_split_at_noon() {
    assert!(!is_pm(0));
    assert!(!is_pm(11));
    assert!(is_pm(12));
    assert!(is_pm(23));
  }

  #[test]
  fn glyphs_24h_always_pad_the_hour() {
    let g = glyphs_for_time(9, 7, None, true);
    assert_eq!(g, vec![Glyph::Digit(0), Glyph::Digit(9), Glyph::Colon, Glyph::Digit(0), Glyph::Digit(7)]);
  }

  #[test]
  fn glyphs_12h_do_not_pad_a_single_digit_hour() {
    let g = glyphs_for_time(21, 7, None, false); // 21:07 -> 9:07 PM
    assert_eq!(g, vec![Glyph::Digit(9), Glyph::Colon, Glyph::Digit(0), Glyph::Digit(7)]);
  }

  #[test]
  fn seconds_are_appended_when_requested() {
    let g = glyphs_for_time(0, 0, Some(5), true);
    assert_eq!(
      g,
      vec![
        Glyph::Digit(0),
        Glyph::Digit(0),
        Glyph::Colon,
        Glyph::Digit(0),
        Glyph::Digit(0),
        Glyph::Colon,
        Glyph::Digit(0),
        Glyph::Digit(5),
      ]
    );
  }
}
