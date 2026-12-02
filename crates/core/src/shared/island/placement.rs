//! Pure placement math: where the island sits on its target monitor, and which monitor that is.
//! `winshell-app`'s `features::island::layout` is the thin OS-aware wrapper that gets the live monitor
//! list and cursor position and calls into here.

use super::settings::{Position, TargetMonitor};
use crate::shared::geometry::Rect;
use crate::shared::monitors::Monitor;

/// Gap left between the island and the screen edge, unless `border_merged` is set.
pub const EDGE_MARGIN: f32 = 8.0;

/// Where the island's top-left corner should land inside `bounds` (the target monitor's rectangle, in
/// physical pixels), for a surface of `surface_size`. `offset` is `(OffsetX, OffsetY)` from settings,
/// applied after the base placement, same as the mod's own `Offset X` / `Offset Y`. `border_merged`
/// drops the edge gap entirely (`Border-Merged Mode`).
pub fn resolve_window_rect(bounds: Rect, surface_size: (f32, f32), position: Position, offset: (i32, i32), border_merged: bool) -> Rect {
  let (w, h) = surface_size;
  let margin = if border_merged { 0.0 } else { EDGE_MARGIN };

  let x = match position {
    Position::TopLeft | Position::BottomLeft => bounds.x + margin,
    Position::TopRight | Position::BottomRight => bounds.right() - w - margin,
    Position::TopCenter | Position::BottomCenter => bounds.x + (bounds.w - w) / 2.0,
  };
  let y = if position.is_bottom() {
    bounds.bottom() - h - margin
  } else {
    bounds.y + margin
  };

  Rect::new(x + offset.0 as f32, y + offset.1 as f32, w, h)
}

/// Resolves `TargetMonitor` against the live monitor list (and, for `Follow`, the current cursor
/// position in physical pixels). Returns `None` only when `monitors` is empty.
pub fn resolve_monitor_index(monitors: &[Monitor<'_>], target: TargetMonitor, cursor: Option<(f32, f32)>) -> Option<usize> {
  match target {
    TargetMonitor::Primary => crate::shared::monitors::pick(monitors, ""),
    TargetMonitor::Index(n) => match monitors.get(n.saturating_sub(1) as usize) {
      // 1-based in settings ("Display 1" .. "Display 5"); an unplugged display falls back to
      // primary, same as an unrecognized id does in `pick`.
      Some(_) if n >= 1 => Some((n - 1) as usize),
      _ => crate::shared::monitors::pick(monitors, ""),
    },
    TargetMonitor::Follow => {
      let hit = cursor.and_then(|(x, y)| monitors.iter().position(|m| m.bounds.contains(x, y)));
      hit.or_else(|| crate::shared::monitors::pick(monitors, ""))
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn mons() -> Vec<Monitor<'static>> {
    vec![
      Monitor {
        id: "\\\\.\\DISPLAY1",
        bounds: Rect::new(0.0, 0.0, 1920.0, 1080.0),
        primary: true,
      },
      Monitor {
        id: "\\\\.\\DISPLAY2",
        bounds: Rect::new(1920.0, 0.0, 1280.0, 1024.0),
        primary: false,
      },
    ]
  }

  #[test]
  fn six_positions_land_in_their_corner_with_the_default_margin() {
    let b = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let size = (200.0, 36.0);
    let cases = [
      (Position::TopCenter, Rect::new(860.0, 8.0, 200.0, 36.0)),
      (Position::TopLeft, Rect::new(8.0, 8.0, 200.0, 36.0)),
      (Position::TopRight, Rect::new(1920.0 - 200.0 - 8.0, 8.0, 200.0, 36.0)),
      (Position::BottomCenter, Rect::new(860.0, 1080.0 - 36.0 - 8.0, 200.0, 36.0)),
      (Position::BottomLeft, Rect::new(8.0, 1080.0 - 36.0 - 8.0, 200.0, 36.0)),
      (Position::BottomRight, Rect::new(1920.0 - 200.0 - 8.0, 1080.0 - 36.0 - 8.0, 200.0, 36.0)),
    ];
    for (pos, expected) in cases {
      assert_eq!(resolve_window_rect(b, size, pos, (0, 0), false), expected, "{pos:?}");
    }
  }

  #[test]
  fn border_merged_mode_removes_the_edge_gap() {
    let b = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let r = resolve_window_rect(b, (200.0, 36.0), Position::TopCenter, (0, 0), true);
    assert_eq!(r.y, 0.0);
    let r = resolve_window_rect(b, (200.0, 36.0), Position::BottomCenter, (0, 0), true);
    assert_eq!(r.y, 1080.0 - 36.0);
  }

  #[test]
  fn offset_shifts_the_resolved_rect() {
    let b = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let r = resolve_window_rect(b, (200.0, 36.0), Position::TopCenter, (15, -3), false);
    assert_eq!((r.x, r.y), (860.0 + 15.0, 8.0 - 3.0));
  }

  #[test]
  fn monitor_targeting_primary_index_and_follow() {
    let m = mons();
    assert_eq!(resolve_monitor_index(&m, TargetMonitor::Primary, None), Some(0));
    assert_eq!(resolve_monitor_index(&m, TargetMonitor::Index(2), None), Some(1));
    // Out-of-range index falls back to primary, same as an unplugged display id would.
    assert_eq!(resolve_monitor_index(&m, TargetMonitor::Index(5), None), Some(0));
    // Cursor over the second monitor -> follow picks it; no cursor -> falls back to primary.
    assert_eq!(resolve_monitor_index(&m, TargetMonitor::Follow, Some((2000.0, 10.0))), Some(1));
    assert_eq!(resolve_monitor_index(&m, TargetMonitor::Follow, None), Some(0));
  }

  #[test]
  fn empty_monitor_list_resolves_to_none() {
    assert_eq!(resolve_monitor_index(&[], TargetMonitor::Primary, None), None);
  }
}
