# Dynamic Island -> winshell: rewrite TODO

Rewriting `local@dynamic-island-for-windows.wh.cpp` (the Windhawk mod) into this `winshell`
boilerplate, in Rust. Source stats (from the mod's own generated analysis - see "Source material"
below): **23,693 lines, 534 functions, 183 Windhawk settings, 59 includes, 569 Windows API call
sites, one file.** It is not one feature, it is a small desktop app's worth of features glued into a
single `.wh.cpp`. This doc exists so the rewrite can proceed **one small, reviewable patch at a
time**, by anyone (human or agent), without having to hold the whole mod in their head at once.

## Ground rules for every patch

1. **One patch = one capability, in as few layers as the capability actually needs.** Follow the
   4-step recipe already written in `crates/app/src/features/mod.rs`:
   (1) pure state/layout logic -> `winshell-core`; (2) the Win32/WinRT calls it needs ->
   `winshell-platform`; (3) a module in `winshell-app::features` that owns a window, attaches a
   `Surface` and handles messages; (4) wire it from `bootstrap.rs`, add its window class to
   `topmost::BASE_LAYERS` if it has one, and its name to `features::START_ORDER`.
2. **Core first, always.** If a patch touches `winshell-core`, that part must be unit-testable with
   `cargo test -p winshell-core` on any OS, with no `windows` crate in sight. If a patch cannot be
   split this way, split the _feature_ instead (see the "scroll-loop vs. status card" split below).
3. **No patch may silently change another patch's settings shape.** `IslandSettings` (Patch 01) uses
   `#[serde(default)]` everywhere specifically so later patches can add fields without a migration
   step - add fields, don't rename or repurpose existing ones.
4. **Every patch that renders something states which rendering primitive it uses** - Composition
   sprites (cheap, works today), the text bridge from Patch 06 (once it exists), or "needs design" if
   neither fits yet. Nothing gets silently downgraded to a placeholder without saying so in the patch.
5. **A patch is "done" when:** it compiles (`cargo check --workspace --target
x86_64-pc-windows-gnu` from Linux/macOS, or a normal build on Windows), `cargo test --workspace`
   passes, and - for anything with a window - it has been smoke-tested on Windows at least once. None
   of the patches below have been compiled anywhere yet; say so when you land the first one that has.

## Source material

- The mod itself: `local_dynamic-island-for-windows_wh.cpp` (as uploaded).
- Its generated analysis (treat as a map, not as instructions - function/variable/API lists are
  heuristic, not a compiler's): `codebase-analysis/local@dynamic-island-for-windows.wh.cpp/` on the
  `init/onboarding-codebase` branch of `Dynamic-Island-for-Windows`. Per-patch pointers below name the
  specific `grep`-able keyword to use against `functions.csv` / `windhawk-settings.csv` there - don't
  re-read the whole mod file for a one-module patch, grep that CSV for the keyword and read only the
  line ranges it names, same as that analysis's own "Recommended AI-Agent Reading Order" says.
- What's landed so far:
  - **Patch 01** - `crates/core/src/shared/island/{settings,theme,clock,placement}.rs`. Pure logic,
    unit-tested, zero `winshell-app` wiring yet. See the patch file itself for what it covers and why the
    clock is 7-segment sprites rather than ported DirectWrite text.
  - **Patch 02** (this session) - `crates/platform/src/{battery,locale,config}.rs`, plus
    `ClockFormat::resolve_is_24h` added to Patch 01's `crates/core/src/shared/island/settings.rs` (a
    one-method follow-up, not a settings-shape change - rule 3 still holds). Compiles only on Windows and
    has not been built or smoke-tested anywhere yet - say so until someone runs `cargo check --workspace
    --target x86_64-pc-windows-gnu` (or a native Windows build) and reports back.

## A structural note before the patch list

The mod renders everything with immediate-mode **Direct2D + DirectWrite** (`ID2D1SolidColorBrush` x94,
`IDWriteTextFormat` x47, `ID2D1Layer` x21, `ID2D1PathGeometry` x17 are the top API hits). `winshell`
renders with retained-mode **`Windows.UI.Composition`** (sprite visuals + geometry clips - see
`crates/ui/src/host.rs` and `features/overlay.rs`). These are different rendering models, not a
find-and-replace away from each other. **Every patch below is a re-implementation of the mod's
_behavior_ in the Composition model, not a line-for-line transliteration.** Where that matters for a
specific patch, it says so.

The mod also draws a hard line between two shapes of UI that matters for sequencing below:

- **Status cards**: transient, auto-dismissing overlays (Volume/Brightness flyouts, Clipboard
  preview, Bluetooth connect/disconnect, low-battery alert, Do-Not-Disturb indicator, CapsLock/NumLock
  blip). These pop up, sit for a few seconds, and go away. They do **not** need the expand/collapse
  dashboard machinery.
- **Dashboard tabs**: persistent cards in the hover-expanded island's scroll loop (Media, Calendar,
  Weather, Hardware Monitor, File Tray, Lyrics, Game Overlay). These **do** need an expand/collapse
  surface and a scroll-wheel tab switcher to exist first (Patch 08).

Status cards are cheap wins and can land in any order relative to each other. Dashboard tabs all
share one dependency (Patch 08) and are otherwise independent of each other.

---

## P0 - Foundation

### Patch 01 - Settings schema, theme table, clock-face logic, placement math

**Status: done, this session.** Layer: `core` only.

- `IslandSettings` (Appearance/Behavior/Clock/theme/opacity), the 8 real theme colors, 7-segment
  digit patterns + 12h/24h/seconds glyph sequencing, and 6-position/offset/border-merged/monitor
  (primary/index/follow-mouse) placement math. All unit-tested.
- Source pointers: `windhawk-settings.csv` rows 1-183 (full settings list);
  `analysis-summary.json.top_api_symbols` for why text rendering is deferred (see Patch 06).

---

## P1 - A real, visible island (replaces the `overlay` example)

Nothing downstream can be smoke-tested until something actually appears on screen. This tier's only
job is to get the Idle View (clock + battery + pagination dots - the mod's own simplest dashboard)
on screen, using exactly what Patch 01 already built.

### Patch 02 - Platform: battery, system clock format, settings file I/O

**Status: done, this session (unverified - see "What's landed so far" above).** Layer: `platform` +
one pure-logic method in `core` (rule 2: core first). Depends on: Patch 01.

- `platform::battery::read()` - `GetSystemPowerStatus` wrapper -> `Option<(percent: u8, charging: bool)>`;
  `None` on a desktop with no battery or an unreadable status, never a guessed value.
- `platform::locale::system_uses_24_hour_clock()` - `GetLocaleInfoEx(LOCALE_NAME_USER_DEFAULT,
  LOCALE_ITIME | LOCALE_RETURN_NUMBER, ..)` -> does the Windows locale use 12h or 24h.
- `ClockFormat::resolve_is_24h(self, system_is_24h: bool) -> bool` (core, unit-tested) - the pure
  decision table (`System` defers to the OS reading, `H12`/`H24` override it) that
  `platform::locale`'s result and `platform::config`'s loaded settings feed into; added here rather than
  inline in `platform` or deferred to Patch 04 because it has zero OS dependency and a trivial, worth-
  testing-now branch table (rule 2).
- `platform::config::{load, save}` - load/save `IslandSettings` as JSON via `serde_json`, mirroring
  `log.rs`'s existing file-handling style. Missing/corrupt file -> `IslandSettings::default()`, never a
  hard error. **Deviation from the plan as originally written:** takes a `&Path` parameter rather than
  calling `paths::config_dir()` itself - `paths` lives in `winshell-app`, and `platform` must not depend
  on `app` (`AGENTS.md`'s dependency rules; `app` depends on `platform`, not the reverse). The caller
  (Patch 03's `bootstrap.rs`) is expected to pass `paths::config_dir().join("island.json")`, the same
  split `paths::marker()` and `paths::log()` already use with `shell::taskbar::hide` and `log::init`.
- New `windows` features added: `Win32_System_Power`, `Win32_Globalization` (platform crate only).
- Mod source pointer: settings rows `ClockFormat` / `ShowSeconds` (`windhawk-settings.csv`, confirmed
  defaults `system` / `false` match Patch 01's `Clock::default()`); the battery read has no Windhawk
  setting of its own, it's plumbing for the Idle View. The mod itself resolves 12h/24h through
  `GetTimeFormatEx`'s locale-default string formatting rather than `LOCALE_ITIME`, because it renders
  real text - `winshell`'s 7-segment face (Patch 01) needs a plain bool instead, which `LOCALE_ITIME` is
  the documented way to get.
- Not yet wired to anything: nothing in `winshell-app` calls these three modules yet - that's Patch 03's
  `bootstrap.rs` (battery + config) and Patch 04's `clock_face.rs` (locale, via `resolve_is_24h`).

### Patch 03 - App: island window, background shape, bootstrap wiring

Layer: `app`. Depends on: Patch 01, 02.

- `features/island/mod.rs` + `layout.rs` (OS-aware wrapper around `core::island::placement`, gets the
  live monitor list + cursor pos) + `shape.rs` (Composition sprite background: `Pill` and `W11Box`
  shape styles with real theme colors and `PillOpacity` alpha; `Notch` falls back to `W11Box` with a
  `log::line` note - see Patch 08b for why it can't be a simple rounded-rect yet).
- Rewire `bootstrap.rs`/`application.rs`/`mainwin.rs`/`topmost.rs` from the `overlay` example to
  `island` (keep `overlay.rs` itself untouched as the reference example the README points to; just
  stop calling it). Rename `features::START_ORDER`'s `"overlay"` entry to `"island"` and
  `Args::no_overlay` to `no_island`.
- Acceptance: a renamed/rebuilt app shows a themed, correctly-positioned, empty pill on every
  `Position`/`ShapeStyle`/`ThemePreset` combination, re-centers on `WM_DISPLAYCHANGE`, stays topmost.

### Patch 04 - App: 7-segment clock face

Layer: `app`. Depends on: Patch 01, 03.

- `features/island/clock_face.rs`: turns `core::island::clock::glyphs_for_time` into small rounded-rect
  sprites (lit/dim per segment) + two dot sprites for the colon, inside the pill built by Patch 03.
  `WM_TIMER` ticks once a second when `ShowSeconds` is on, else once a minute.
- Rendering primitive: Composition sprites only (no text bridge needed - this is the whole reason
  Patch 01 chose segments). AM/PM is not rendered yet (needs real text, see Patch 07).

### Patch 05 - App: battery icon + pagination dots

Layer: `app`. Depends on: Patch 02, 03.

- `features/island/battery_badge.rs`: vector battery outline + fill sprite, colored by threshold
  (reuse the mod's own "amber past 75%, red past 90%" load-bar idea, inverted for _remaining_ charge:
  red < 20%, amber < 50%, else theme accent/green).
- Pagination dots: static row of small circle sprites (real per-tab state arrives with Patch 08).
- **P1 is complete here**: Idle View (clock + battery + dots), matching the mod's own README
  description of that dashboard, fully on screen.

---

## P2 - Real text (prerequisite for almost everything in P3/P4)

### Patch 06 - `winshell-ui`: a text-in-Composition bridge

Layer: `ui`. Depends on: nothing above, but blocks most of P3/P4.

This is a **research spike as much as a patch** - flagged explicitly because it is the one piece of
P1-P4 that could not be checked against any proven pattern already in this codebase, unlike
everything in Patches 02-05. Two candidate designs, in increasing effort/efficiency:

- **(a) GDI-to-bitmap bridge**: render text with classic GDI (`CreateCompatibleDC` +
  `CreateDIBSection` + a solid background fill + `DrawTextW`/`ExtTextOutW`) into an opaque 32bpp DIB,
  hand-pack it as a `.bmp` byte buffer, feed it through
  `Windows::Storage::Streams::InMemoryRandomAccessStream` + `DataWriter` into
  `Windows::UI::Composition::LoadedImageSurface::StartLoadFromStream`, and set the result as a
  `CompositionSurfaceBrush`. Simpler Win32 surface area (everything here is either plain GDI or
  already-used Composition types); re-encodes a bitmap on every text change, which is fine for a
  clock-rate update but not for anything redrawing per animation frame.
- **(b) Direct2D-on-composition-surface bridge**: `Compositor::CreateGraphicsDevice` from a
  BGRA-capable D3D11 device, `ICompositionDrawingSurfaceInterop::BeginDraw`/`EndDraw` for a DXGI
  surface, draw directly with a `ID2D1DeviceContext` + `IDWriteTextFormat`. No bitmap roundtrip, scales
  to per-frame redraws (needed once animated transitions land), but pulls in
  `Win32_Graphics_Direct3D11` + `Win32_Graphics_Dxgi` and real device-creation code that has no
  existing analog anywhere in this codebase yet to crib from.
- Land (a) first if the goal is "get real text on screen soon"; go straight to (b) if the goal is
  "the expanded dashboards in P4 will need per-frame text anyway." Either way, this is the one patch
  in this whole list to build and smoke-test on an actual Windows box before trusting it, since
  neither design has been exercised elsewhere in this repo.
- Mod source pointer: this one Win32/WinRT surface backs `IDWriteTextFormat`/`IDWriteTextLayout`/
  `ID2D1Bitmap`/`IWICImagingFactory`/`IWICBitmapDecoder` - the top of `analysis-summary.json`'s API
  list - which the mod uses for _every_ label, title and number it draws.

### Patch 07 - Idle View text upgrade (optional, not blocking)

Layer: `app`. Depends on: Patch 06.

- Swap in real text where the 7-segment face was a stand-in: AM/PM indicator, the `DateFormat`
  custom-pattern date line (`yyyy`/`MM`/`dd`/`MMM`/`MMMM`/`ddd`/`dddd`, including CJK literals -
  parse the pattern in `core::island`, render through Patch 06), `DateFirst` layout swap. The
  7-segment clock can stay (it's a legitimate design, not just a placeholder) or be replaced with a
  proportional `IDWriteTextFormat` clock - note which was chosen in the patch.

---

## P3 - Status cards (independent of each other and of P4; pick any order)

Each one: a small `platform` module for the OS signal, a small `app` module for a transient card
surface shared across all of them (one `StatusCard` window/animation helper is worth building once
in whichever of these lands first, rather than six times).

| #   | Feature                      | Layer(s)      | Windhawk settings (grep `windhawk-settings.csv`)  | Notes / risk                                                                                                                                                                          |
| --- | ---------------------------- | ------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 08a | CapsLock/NumLock blip        | platform, app | `CapsLock`                                        | `GetKeyState`/`WH_KEYBOARD_LL`; smallest patch here, good first one                                                                                                                   |
| 08b | Volume flyout                | platform, app | `Volume`                                          | `IAudioEndpointVolume` + `IAudioEndpointVolumeCallback`                                                                                                                               |
| 08c | Brightness flyout            | platform, app | `Brightness`                                      | No single clean Win32 API for internal-panel brightness; check WMI `WmiMonitorBrightness` first                                                                                       |
| 08d | Battery low alert            | platform, app | `Battery`                                         | Reuses Patch 02's `platform::battery`; just a threshold + card                                                                                                                        |
| 08e | Clipboard preview            | platform, app | `Clipboard`, `StatusCountdownProgress`            | `AddClipboardFormatListener` + `WM_CLIPBOARDUPDATE`; image thumbnail needs Patch 06                                                                                                   |
| 08f | Do-Not-Disturb indicator     | platform, app | `DoNotDisturbIndicator`, `NotificationRespectDnD` | Focus Assist state - research exact source (registry vs `QuietHoursSettings`) before committing to an API                                                                             |
| 08g | Bluetooth connect/disconnect | platform, app | `BluetoothIndicator`, `BluetoothShowBattery`      | `Windows.Devices.Enumeration` watcher + `Windows.Devices.Bluetooth.GenericAttributeProfile` for battery; the mod's own "not all devices report battery this way" caveat still applies |

---

## P4 - Dashboard tabs (each depends on Patch 08's scroll-loop; independent of each other after that)

### Patch 08 - Expand/collapse surface + scroll-wheel tab switcher

Layer: `core` (state machine, animation easing math) + `app`. Depends on: Patch 03.

The hard prerequisite for every row below. Turns `AnimationStyle`/`AnimationSpeed`/`TargetFPS`
(carried inert in Patch 01's `Behavior`/future `Animations` settings) into an actual collapsed <->
expanded size/position animation, `ExpandOnHover` into real hover-to-expand, and the mouse-wheel into
a tab index that whichever dashboard card is active reads. Build this against a single dummy "blank
card" first; don't let it grow a dependency on any specific dashboard feature below.

### Patches 09-15 - one dashboard tab each

| #   | Feature          |                            Mod function-keyword count | Settings group                                                               | Key APIs                                                                                                                                     | Split further?                                                                                                                     |
| --- | ---------------- | ----------------------------------------------------: | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 09  | Hardware Monitor | `Hardware` 6 (+ shares render code with Game Overlay) | `HardwareMonitorModule`, `GameOverlay`, `ShowMetricText`, `GameOverlayShow*` | PDH (`pdh.h`) counters for CPU/RAM/GPU/disk/network                                                                                          | Game Overlay as 09b, reuses 09a's counters                                                                                         |
| 10  | Weather          |                                          `Weather` 11 | `Weather`, `WeatherCity`, `WeatherFahrenheit`                                | WinHTTP GET to wttr.in, hand-rolled JSON parse (or a real JSON crate now that one's cheap to add)                                            | -                                                                                                                                  |
| 11  | Calendar         |                                          `Calendar` 4 | `FirstDayOfWeek`, `CalendarAccent`                                           | Pure month-grid math (good `core` candidate) + Patch 06 text                                                                                 | -                                                                                                                                  |
| 12  | File Tray        |                                         `FileTray` 22 | `FileTrayModule`, `FileTrayMaxItems`, `FileTrayPersist`                      | `IDropTarget`/`IDropSource` COM, `SHGetFileInfoW` for icons, JSON persistence via Patch 02's config pattern                                  | -                                                                                                                                  |
| 13  | Focus Timer      |                                             `Timer` 8 | `TimerModule`                                                                | Just a countdown + the right-click menu entry to start it; no exotic APIs                                                                    | -                                                                                                                                  |
| 14  | Progress ring    |                                         `Progress` 16 | `Progress`                                                                   | Needs a _source_ of progress (file copy/download) - research what the mod actually hooks (shell copy dialog? BITS?) before estimating effort | -                                                                                                                                  |
| 15  | Quick Lookup     | `Lookup` 56 (+ `Dictionary`/`Wiktionary`/`Wikipedia`) | `QuickLookup`, `LookupModifiers`, `LookupKey`                                | `RegisterHotKey`, WinHTTP to en.wiktionary.org/en.wikipedia.org/api.dictionaryapi.dev, a real search-box input surface                       | This is the single biggest P4 patch by keyword count after Media - consider a sub-split (hotkey+box first, network lookups second) |

---

## P5 - The two heavyweights

### Patch 16 - Media Player

Layer: all. Depends on: Patch 08. Mod function-keyword count: `Media` 69, `Album` 10, `Spectrum` 10 -
the largest single feature in the mod. Split into independent sub-patches:

- **16a - SMTC read + transport controls**: `Windows.Media.Control.
GlobalSystemMediaTransportControlsSessionManager`, title/artist/album/play-state + play/pause/
  next/prev. No rendering beyond text (Patch 06) and existing sprites.
- **16b - Album art**: bitmap extraction from the SMTC thumbnail stream (`wincodec.h`/`IWICImagingFactory`
  decode pipeline), caching, and accent-color extraction for `AccentColorMode: auto`.
- **16c - Audio spectrum visualizer**: `IAudioCaptureClient` loopback capture + FFT, four render
  styles (`bars`/`led`/`plasma`/`orb` - settings `SpectrumStyle`).
- **16d - Polish**: `MediaAutoExpand`, `MediaExpandBlocklist`, `MediaPillClock`, cross-source
  switching, `PillCoverSpin`/`ExpandedMediaTransitions` animations, `ProgressStyle` variants.

### Patch 17 - Lyrics

Layer: all. Depends on: Patch 16a (needs playback position for sync). Mod function-keyword count:
`Lyrics` 33.

- **17a - Fetch + cache**: LRCLIB HTTP fetch, local `.lrc` folder scan (`localLrcFolders` setting),
  disk cache with the mod's documented LRU/25 MB-default/90-day-refresh policy (good `core` candidate
  for the eviction math itself).
- **17b - Render**: karaoke-style progressive line highlight (`KaraokeLyrics`,
  `KaraokeLetterGlow`), sync offset settings (`LyricsOffsetMs`, `...BluetoothMs` - the Bluetooth-output
  detection ties into Patch 08g), collapsed-pill lyric line, lyrics visualizer.

---

## P6 - Things that cut across everything and should land last, not first

- **Notifications listener** (`Windows.UI.Notifications.Management.UserNotificationListener`,
  settings group implied by `DoNotDisturbIndicator`/`NotificationRespectDnD`): flagged separately from
  P3/P4 because this WinRT API's usual activation path assumes a packaged app identity, which an
  unpackaged `winshell`-style exe may not have - resolve that question before scoping a patch, don't
  assume it "just works" because the mod does it.
- **Backdrop blur/acrylic** (`BackdropMaterial`, `BackdropFillOpacity`, `BackdropTint`,
  `MaterialDepth`, `DropShadow`): `dwmapi.h` (`DwmEnableBlurBehindWindow` or the undocumented
  `SetWindowCompositionAttribute`/`ACCENT_ENABLE_ACRYLICBLURBEHIND`). Pairs naturally with:
- **Notch shape** (`ShapeStyle: notch`): needs an asymmetric clip (`CompositionPathGeometry` from a
  Direct2D path, not `CreateRoundedRectangleGeometry`'s uniform corners) - small in isolation, so do
  it alongside the blur/acrylic patch rather than alone.
- **Settings editor**: the mod's entire `==WindhawkModSettings==` UI doesn't exist here - today,
  `island.json` is hand-edited. A tray-menu or right-click-menu settings surface (mirroring the mod's
  own "right-click choices are per-session, Mod Settings tab is durable" split) is its own patch once
  enough settings exist to be worth editing live.
- **Localization** (12 languages, every UI string): do this last, once every feature that has strings
  has landed - translating UI that is still being redesigned is wasted work.
- **Windhawk-settings import**: a one-shot tool to read an old Windhawk JSON export of this mod and
  translate it into `island.json`, for anyone migrating from the live mod. Nice-to-have, never
  blocking.

---

## Quick index by effort (smallest first, for picking up a patch in free time)

CapsLock (08a) < Focus Timer (13) < Battery alert (08d) < Calendar (11) < Volume (08b) <
Notch+Blur (P6) < Brightness (08c) < Weather (10) < Bluetooth (08g) < Clipboard (08e) <
Hardware Monitor (09) < DnD (08f) < File Tray (12) < Progress (14, pending research) <
Quick Lookup (15) < Lyrics (17) < Media Player (16).

Text infra (06) and the expand/scroll surface (08) aren't on this list because almost nothing past P1
is "smallest" until those two exist - they're the two patches worth prioritizing purely for how much
they unblock, regardless of their own size.
