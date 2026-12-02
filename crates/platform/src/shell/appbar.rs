use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::{ABE_BOTTOM, ABE_TOP, ABM_NEW, ABM_REMOVE, ABM_SETPOS, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
use windows::core::w;

static BOTTOM: AtomicIsize = AtomicIsize::new(0);
static TOP: AtomicIsize = AtomicIsize::new(0);

fn data(h: HWND) -> APPBARDATA {
  APPBARDATA {
    cbSize: std::mem::size_of::<APPBARDATA>() as u32,
    hWnd: h,
    ..Default::default()
  }
}

/// Rect of the strip that is anchored to the screen edge, in physical pixels.
///
/// The Dock and the menu bar are placed at absolute screen coordinates, so the reserved area must start at the same
/// edge. `ABM_QUERYPOS` is deliberately not used: it stacks the strip behind other appbars (for example a visible
/// Windows taskbar) and leaves a gap between the reserved area and the window.
fn edge_rect(top_edge: bool, screen_w: i32, screen_h: i32, strip_h: i32) -> RECT {
  if top_edge {
    RECT {
      left: 0,
      top: 0,
      right: screen_w,
      bottom: strip_h,
    }
  } else {
    RECT {
      left: 0,
      top: screen_h - strip_h,
      right: screen_w,
      bottom: screen_h,
    }
  }
}

fn reserve(slot: &AtomicIsize, hwnd: HWND, top_edge: bool, screen_w: i32, screen_h: i32, strip_h: i32) -> Option<i32> {
  unsafe {
    let mut abd = data(hwnd);
    abd.uCallbackMessage = RegisterWindowMessageW(w!("WinShellAppBar"));
    if slot.load(Ordering::Relaxed) != hwnd.0 as isize {
      let _ = SHAppBarMessage(ABM_REMOVE, &mut abd);
      if SHAppBarMessage(ABM_NEW, &mut abd) == 0 {
        return None;
      }
      slot.store(hwnd.0 as isize, Ordering::Relaxed);
    }
    abd.uEdge = if top_edge { ABE_TOP } else { ABE_BOTTOM };
    abd.rc = edge_rect(top_edge, screen_w, screen_h, strip_h);
    SHAppBarMessage(ABM_SETPOS, &mut abd);
    Some(if top_edge { abd.rc.bottom } else { abd.rc.top })
  }
}

pub fn reserve_bottom(hwnd: HWND, screen_w: i32, screen_h: i32, strip_h: i32) -> Option<i32> {
  reserve(&BOTTOM, hwnd, false, screen_w, screen_h, strip_h)
}

pub fn reserve_top(hwnd: HWND, screen_w: i32, strip_h: i32) -> Option<i32> {
  reserve(&TOP, hwnd, true, screen_w, 0, strip_h)
}

fn remove(slot: &AtomicIsize) {
  let h = slot.swap(0, Ordering::Relaxed);
  if h != 0 {
    unsafe {
      let mut abd = data(HWND(h as *mut _));
      SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
  }
}

pub fn release_top() {
  remove(&TOP);
}

pub fn release_bottom() {
  remove(&BOTTOM);
}

pub fn release() {
  remove(&BOTTOM);
  remove(&TOP);
}

#[cfg(test)]
mod tests {
  use super::edge_rect;

  #[test]
  fn bottom_strip_touches_screen_edge() {
    let r = edge_rect(false, 1920, 1080, 90);
    assert_eq!((r.top, r.bottom, r.left, r.right), (990, 1080, 0, 1920));
  }

  #[test]
  fn top_strip_touches_screen_edge() {
    let r = edge_rect(true, 1920, 1080, 30);
    assert_eq!((r.top, r.bottom), (0, 30));
  }
}
