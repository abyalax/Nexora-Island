//! System battery status, for the Idle View's battery badge (`winshell-app`'s future
//! `features::island::battery_badge`, see Patch 05 in `docs/todo/dynamic-island-rewrite.md`).

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

const AC_LINE_ONLINE: u8 = 1;
const BATTERY_FLAG_NO_SYSTEM_BATTERY: u8 = 128;
const BATTERY_FLAG_UNKNOWN: u8 = 255;
const BATTERY_LIFE_PERCENT_UNKNOWN: u8 = 255;

/// Reads the current battery state via `GetSystemPowerStatus`: `Some((percent, charging))`, or `None`
/// on a desktop with no battery or when Windows can't report the status — either way the caller should
/// hide the battery badge rather than render a guess.
pub fn read() -> Option<(u8, bool)> {
  let mut status = SYSTEM_POWER_STATUS::default();
  // SAFETY: `status` is a plain fixed-size struct; `GetSystemPowerStatus` only ever writes to it.
  let ok = unsafe { GetSystemPowerStatus(&mut status) }.is_ok();
  if !ok {
    return None;
  }
  if matches!(status.BatteryFlag, BATTERY_FLAG_NO_SYSTEM_BATTERY | BATTERY_FLAG_UNKNOWN) {
    return None;
  }
  if status.BatteryLifePercent == BATTERY_LIFE_PERCENT_UNKNOWN {
    return None;
  }
  Some((status.BatteryLifePercent.min(100), status.ACLineStatus == AC_LINE_ONLINE))
}
