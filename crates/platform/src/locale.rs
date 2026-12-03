//! Windows locale queries that back the `ClockFormat::System` setting
//! (`winshell_core::shared::island::settings::ClockFormat::resolve_is_24h`).

use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_ITIME, LOCALE_RETURN_NUMBER};
use windows::core::PCWSTR;

/// `true` if the current user's Windows locale formats time as 24-hour, `false` for 12-hour AM/PM.
/// `LOCALE_ITIME` reports this as `0`/`1` (see the mod's own `GetLocaleInfoEx(.., LOCALE_IFIRSTDAYOFWEEK
/// | LOCALE_RETURN_NUMBER, ..)` call for the same calling pattern against a different `LCTYPE`). Falls
/// back to `false` (12-hour) if the query fails, which is Windows' own fallback locale's convention too.
pub fn system_uses_24_hour_clock() -> bool {
  let mut raw: u32 = 0;
  // SAFETY: `raw` is a plain `u32`; `LOCALE_RETURN_NUMBER` tells `GetLocaleInfoEx` to write exactly one
  // DWORD, and a `u32` has no stricter alignment requirement than the 2-`u16`-element view we hand it,
  // so narrowing the pointer this way (not widening it) is sound.
  let buf = unsafe { std::slice::from_raw_parts_mut(&mut raw as *mut u32 as *mut u16, 2) };
  // SAFETY: `buf` is a valid, writable 2-element `u16` slice (4 bytes) for the DWORD-sized value above.
  let written = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_ITIME | LOCALE_RETURN_NUMBER, Some(buf)) };
  written > 0 && raw != 0
}
