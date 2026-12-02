//! The running application: owns what must stay alive for the whole session and pumps messages.

use crate::features::overlay::Overlay;
use crate::lifecycle;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage};
use winshell_ui::host::Host;

pub struct Application {
  // Field order is drop order: release system surfaces first.
  pub(crate) _exit: lifecycle::ExitGuard,
  pub(crate) _instance: HANDLE,
  pub(crate) _overlay: Option<Overlay>,
  pub(crate) _host: Host,
  pub(crate) _main_hwnd: HWND,
}

impl Application {
  /// Runs the Win32 message loop until `WM_QUIT`, then shuts the process down.
  pub fn run(self) -> ! {
    unsafe {
      let mut msg = MSG::default();
      while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
      }
    }
    lifecycle::shutdown()
  }
}
