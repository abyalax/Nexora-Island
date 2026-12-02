//! The hidden main window: owns the tray icon, receives system broadcasts (`TaskbarCreated`, display
//! changes, session end) and the wake-up message from a second launch.

use crate::paths;
use crate::startup::single_instance;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
  NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};
use winshell_platform::{log, shell::taskbar, startup};

pub const WM_TRAY: u32 = WM_APP + 1;
const ID_TOGGLE_TASKBAR: usize = 1;
const ID_TOGGLE_AUTOSTART: usize = 2;
const ID_QUIT: usize = 3;
const TIMER_EXIT: usize = 1;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub fn create() -> windows::core::Result<HWND> {
  unsafe {
    let hi = GetModuleHandleW(None)?.into();
    let class = w!("WinShellMain");
    RegisterClassW(&WNDCLASSW {
      lpfnWndProc: Some(proc),
      hInstance: hi,
      lpszClassName: class,
      ..Default::default()
    });
    TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
    CreateWindowExW(
      WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
      class,
      w!("winshell"),
      WS_POPUP,
      0,
      0,
      0,
      0,
      None,
      None,
      Some(hi),
      None,
    )
  }
}

/// Quit by itself after `seconds` (`--exit-after`).
pub fn set_exit_timer(hwnd: HWND, seconds: u32) {
  unsafe {
    SetTimer(Some(hwnd), TIMER_EXIT, seconds * 1000, None);
  }
}

fn tray_icon() -> HICON {
  unsafe { LoadIconW(None, IDI_APPLICATION).unwrap_or_default() }
}

fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
  let mut nid = NOTIFYICONDATAW {
    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
    hWnd: hwnd,
    uID: 1,
    uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
    uCallbackMessage: WM_TRAY,
    hIcon: tray_icon(),
    ..Default::default()
  };
  for (i, c) in "winshell".encode_utf16().enumerate() {
    nid.szTip[i] = c;
  }
  nid
}

pub fn add_tray(hwnd: HWND) {
  let nid = tray_data(hwnd);
  unsafe {
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
  }
}

fn remove_tray(hwnd: HWND) {
  let nid = tray_data(hwnd);
  unsafe {
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
  }
}

pub fn set_taskbar_hidden(on: bool) {
  if on {
    if let Err(e) = taskbar::hide(&paths::marker()) {
      log::line("taskbar", &format!("hide failed: {e}"));
    }
  } else {
    taskbar::restore();
  }
}

fn toggle_autostart() {
  let Ok(exe) = std::env::current_exe() else { return };
  let result = startup::set(!startup::is_enabled(), &exe);
  log::line("startup", &format!("toggle -> {result:?}"));
}

fn show_menu(hwnd: HWND) {
  unsafe {
    let Ok(menu) = CreatePopupMenu() else { return };
    let checked = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
    let _ = AppendMenuW(
      menu,
      MF_STRING | checked(taskbar::is_hidden()),
      ID_TOGGLE_TASKBAR,
      w!("Hide Windows taskbar"),
    );
    let _ = AppendMenuW(
      menu,
      MF_STRING | checked(startup::is_enabled()),
      ID_TOGGLE_AUTOSTART,
      w!("Start with Windows"),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, w!("Quit"));
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    // Required so the menu closes when the user clicks elsewhere.
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, Some(0), hwnd, None);
    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
  }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
  unsafe {
    let tc = TASKBAR_CREATED.load(Ordering::Relaxed);
    if tc != 0 && msg == tc {
      // Explorer restarted: our tray icon is gone and the taskbar window is new.
      add_tray(hwnd);
      taskbar::reassert();
      log::line("shell", "TaskbarCreated");
      return LRESULT(0);
    }
    match msg {
      WM_TRAY => {
        let event = lp.0 as u32 & 0xFFFF;
        if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
          show_menu(hwnd);
        }
        LRESULT(0)
      }
      WM_COMMAND => {
        match wp.0 & 0xFFFF {
          ID_TOGGLE_TASKBAR => set_taskbar_hidden(!taskbar::is_hidden()),
          ID_TOGGLE_AUTOSTART => toggle_autostart(),
          ID_QUIT => {
            let _ = DestroyWindow(hwnd);
          }
          _ => {}
        }
        LRESULT(0)
      }
      WM_DISPLAYCHANGE => {
        crate::features::overlay::relayout();
        crate::topmost::request_raise();
        LRESULT(0)
      }
      single_instance::WM_WAKE => {
        log::line("instance", "second launch detected");
        LRESULT(0)
      }
      WM_TIMER if wp.0 == TIMER_EXIT => {
        let _ = DestroyWindow(hwnd);
        LRESULT(0)
      }
      WM_ENDSESSION => {
        if wp.0 != 0 {
          crate::lifecycle::release_all("end-session");
        }
        LRESULT(0)
      }
      WM_DESTROY => {
        taskbar::restore();
        remove_tray(hwnd);
        PostQuitMessage(0);
        LRESULT(0)
      }
      _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
  }
}
