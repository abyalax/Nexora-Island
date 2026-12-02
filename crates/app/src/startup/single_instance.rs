use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
  CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const WM_WAKE: u32 = 0x8000 + 2;

pub enum Role {
  Primary(HANDLE, HANDLE),
  Secondary,
}

fn suffix() -> String {
  crate::paths::instance_suffix()
}

pub fn acquire() -> Role {
  unsafe {
    let sfx = suffix();
    let mutex_name = windows::core::HSTRING::from(format!("Local\\WinShellSingleInstance{sfx}"));
    let wake_name = windows::core::HSTRING::from(format!("Local\\WinShellWake{sfx}"));
    let mutex = CreateMutexW(None, true, &mutex_name);
    let already = GetLastError() == ERROR_ALREADY_EXISTS;
    if already || mutex.is_err() {
      if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, &wake_name) {
        let _ = SetEvent(ev);
        let _ = CloseHandle(ev);
      }
      if let Ok(m) = mutex {
        let _ = CloseHandle(m);
      }
      return Role::Secondary;
    }
    let ev = CreateEventW(None, false, false, &wake_name).unwrap_or_default();
    Role::Primary(mutex.unwrap_or_default(), ev)
  }
}

pub fn listen(event: HANDLE, main_hwnd: HWND) {
  if event.is_invalid() {
    return;
  }
  let (ev, hw) = (event.0 as isize, main_hwnd.0 as isize);
  std::thread::spawn(move || {
    loop {
      let r = unsafe { WaitForSingleObject(HANDLE(ev as *mut _), INFINITE) };
      if r.0 != 0 {
        return;
      }
      unsafe {
        let _ = PostMessageW(Some(HWND(hw as *mut _)), WM_WAKE, WPARAM(0), LPARAM(0));
      }
    }
  });
}
