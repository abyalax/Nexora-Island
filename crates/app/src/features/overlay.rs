//! Example feature: a small topmost, non-activating pill at the top centre of the primary monitor.
//!
//! It exists to show the whole pipeline once: register a window class, create a layered-free
//! (`WS_EX_NOREDIRECTIONBITMAP`) popup, bind it to the shared compositor with [`Host::attach`], draw with
//! composition visuals, react to mouse input and to display changes. Replace it with your own surface.

use std::sync::atomic::{AtomicIsize, Ordering};
use windows::UI::Color;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;
use windows_numerics::Vector2;
use winshell_core::shared::geometry::Rect;
use winshell_platform::{log, monitors};
use winshell_ui::host::{Host, Surface};

/// Window class name; also listed in `topmost::BASE_LAYERS`.
pub const CLASS: &str = "WinShellOverlay";

const SIZE: (i32, i32) = (200, 36);
const TOP_MARGIN: i32 = 8;

static HWND_SLOT: AtomicIsize = AtomicIsize::new(0);

/// Keeps the composition surface alive for as long as the window should render.
pub struct Overlay {
  _surface: Surface,
}

/// Top-centre placement inside `bounds` (physical pixels, the monitor rectangle).
fn placement(bounds: Rect) -> (i32, i32) {
  let x = bounds.x + (bounds.w - SIZE.0 as f32) / 2.0;
  (x as i32, bounds.y as i32 + TOP_MARGIN)
}

fn primary_bounds() -> Rect {
  let list = monitors::list();
  let m = list.iter().find(|m| m.primary).or(list.first());
  match m {
    Some(m) => Rect::new(
      m.bounds.0 as f32,
      m.bounds.1 as f32,
      (m.bounds.2 - m.bounds.0) as f32,
      (m.bounds.3 - m.bounds.1) as f32,
    ),
    None => Rect::new(0.0, 0.0, 1920.0, 1080.0),
  }
}

pub fn create(host: &Host) -> windows::core::Result<Overlay> {
  unsafe {
    let hi: HINSTANCE = GetModuleHandleW(None)?.into();
    let class = w!("WinShellOverlay");
    RegisterClassW(&WNDCLASSW {
      lpfnWndProc: Some(proc),
      hInstance: hi,
      lpszClassName: class,
      hCursor: LoadCursorW(None, IDC_ARROW)?,
      ..Default::default()
    });
    let (x, y) = placement(primary_bounds());
    let hwnd = CreateWindowExW(
      WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
      class,
      w!("winshell-overlay"),
      WS_POPUP | WS_VISIBLE,
      x,
      y,
      SIZE.0,
      SIZE.1,
      None,
      None,
      Some(hi),
      None,
    )?;
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let surface = host.attach(hwnd, size)?;
    build_visuals(host, &surface, size)?;
    HWND_SLOT.store(hwnd.0 as isize, Ordering::Relaxed);
    Ok(Overlay { _surface: surface })
  }
}

/// A solid pill: one sprite visual clipped to a fully rounded rectangle.
fn build_visuals(host: &Host, surface: &Surface, (w, h): (f32, f32)) -> windows::core::Result<()> {
  let c = &host.compositor;
  let sprite = c.CreateSpriteVisual()?;
  sprite.SetSize(Vector2 { X: w, Y: h })?;
  sprite.SetBrush(&c.CreateColorBrushWithColor(Color {
    A: 255,
    R: 20,
    G: 20,
    B: 22,
  })?)?;
  let shape = c.CreateRoundedRectangleGeometry()?;
  shape.SetSize(Vector2 { X: w, Y: h })?;
  shape.SetCornerRadius(Vector2 { X: h / 2.0, Y: h / 2.0 })?;
  sprite.SetClip(&c.CreateGeometricClipWithGeometry(&shape)?)?;
  surface.root.Children()?.InsertAtTop(&sprite)?;
  Ok(())
}

/// Re-centre the overlay after a resolution / monitor change (`WM_DISPLAYCHANGE`).
pub fn relayout() {
  let h = HWND_SLOT.load(Ordering::Relaxed);
  if h == 0 {
    return;
  }
  let (x, y) = placement(primary_bounds());
  unsafe {
    let _ = SetWindowPos(
      HWND(h as *mut _),
      None,
      x,
      y,
      SIZE.0,
      SIZE.1,
      SWP_NOZORDER | SWP_NOACTIVATE,
    );
  }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
  unsafe {
    match msg {
      // Never steal focus from the app the user is working in.
      WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
      WM_LBUTTONDOWN => {
        log::line("overlay", "clicked");
        LRESULT(0)
      }
      _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
  }
}
