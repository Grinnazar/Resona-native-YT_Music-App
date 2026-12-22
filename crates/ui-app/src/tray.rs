//! Cross-platform system tray ("hidden icons" menu) and close-to-tray controller for Resona.
//!
//! - **Linux**: Pure-Rust D-Bus StatusNotifierItem (`ksni`) running on the shared Tokio runtime
//!   with zero GTK / C-library dependencies. Automatically tracks `StatusNotifierWatcher`
//!   availability so headless sessions or desktops without a tray host degrade gracefully.
//! - **Windows**: Pure-Rust Win32 notification area icon (`tray-icon` + `muda`) hosted on a
//!   dedicated Win32 message-pump thread (`resona-tray-win`) so context menus, left/double-click
//!   restore, and live track-status updates continue working even when `eframe::App::update()`
//!   is paused while the window is hidden.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use audio_engine::AudioEngineHandle;
use raw_window_handle::RawWindowHandle;
use tokio::runtime::Handle;
use ytm_core::{AudioCommand, PlaybackSnapshot, PlaybackStatus};

use crate::theme;

/// Embedded 32×32 Resona PNG icon optimized for system trays.
const TRAY_ICON_32_PNG: &[u8] = include_bytes!("../../../assets/icons/resona-32.png");
/// Embedded 64×64 Resona PNG icon for HiDPI Linux StatusNotifier trays.
#[cfg(any(target_os = "linux", test))]
const TRAY_ICON_64_PNG: &[u8] = include_bytes!("../../../assets/icons/resona-64.png");

const MAX_STATUS_LABEL_CHARS: usize = 64;
/// Windows `NOTIFYICONDATAW.szTip` holds 128 UTF-16 code units including NUL terminator.
const MAX_TOOLTIP_UTF16_UNITS: usize = 120;

/// Outcome of evaluating a root viewport close request (`close_requested()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseDecision {
    /// Cancel close and hide the window into the system tray.
    HideToTray,
    /// Allow the window and application to close normally.
    AllowClose,
}

/// Pure decision function for root window close interception.
///
/// Close-to-tray only intercepts when enabled in settings, a live tray icon is actually
/// available to restore the window, no explicit quit was requested, and `--screenshot` mode
/// is not active.
pub fn evaluate_close_request(
    close_to_tray: bool,
    tray_available: bool,
    explicit_quit: bool,
    screenshot_active: bool,
) -> CloseDecision {
    if explicit_quit || screenshot_active || !close_to_tray || !tray_available {
        CloseDecision::AllowClose
    } else {
        CloseDecision::HideToTray
    }
}

/// Snapshot of all dynamic text & state rendered by the system tray icon and context menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayViewState {
    pub status_label: String,
    pub tooltip: String,
    pub play_pause_label: &'static str,
    pub show_hide_label: &'static str,
    pub is_playing: bool,
    pub window_hidden: bool,
}

impl Default for TrayViewState {
    fn default() -> Self {
        Self::from_snapshot(&PlaybackSnapshot::default(), false)
    }
}

impl TrayViewState {
    /// Builds the tray labels and tooltip from the current audio snapshot and window visibility.
    pub fn from_snapshot(snapshot: &PlaybackSnapshot, window_hidden: bool) -> Self {
        let is_playing = matches!(
            snapshot.status,
            PlaybackStatus::Playing | PlaybackStatus::Buffering
        );
        let play_pause_label = if is_playing { "Pause" } else { "Play" };
        let show_hide_label = if window_hidden {
            "Show Resona"
        } else {
            "Hide Resona"
        };

        let raw_status = format_status_label(snapshot);
        let status_label = truncate_chars(&raw_status, MAX_STATUS_LABEL_CHARS);

        let raw_tooltip = if raw_status.starts_with("Resona") {
            raw_status
        } else {
            format!("Resona — {raw_status}")
        };
        let tooltip = truncate_utf16(&raw_tooltip, MAX_TOOLTIP_UTF16_UNITS);

        Self {
            status_label,
            tooltip,
            play_pause_label,
            show_hide_label,
            is_playing,
            window_hidden,
        }
    }

    fn with_window_hidden(&self, window_hidden: bool) -> Self {
        let mut next = self.clone();
        next.window_hidden = window_hidden;
        next.show_hide_label = if window_hidden {
            "Show Resona"
        } else {
            "Hide Resona"
        };
        next
    }
}

/// Formats the current track / playback status line before length clamping.
fn format_status_label(snapshot: &PlaybackSnapshot) -> String {
    if let Some(track) = &snapshot.current_track {
        let title = track.title.trim();
        let title = if title.is_empty() {
            "Unknown Track"
        } else {
            title
        };
        let artist = track.artists_display();
        let prefix = match snapshot.status {
            PlaybackStatus::Playing => "Playing",
            PlaybackStatus::Buffering => "Loading",
            PlaybackStatus::Paused => "Paused",
            PlaybackStatus::Stopped => "Stopped",
            PlaybackStatus::Error(_) => "Paused",
        };
        format!("{prefix}: {title} — {artist}")
    } else {
        match snapshot.status {
            PlaybackStatus::Playing => "Resona — Playing".to_owned(),
            PlaybackStatus::Buffering => "Resona — Loading…".to_owned(),
            PlaybackStatus::Paused => "Resona — Paused".to_owned(),
            PlaybackStatus::Stopped => "Resona — Ready".to_owned(),
            PlaybackStatus::Error(_) => "Resona — Playback Error".to_owned(),
        }
    }
}

/// Truncates `text` to at most `max_chars` Unicode scalar values, appending `…` if shortened.
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let mut chars = text.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_none() {
        prefix
    } else if max_chars == 1 {
        "…".to_owned()
    } else {
        let mut out: String = text.chars().take(max_chars - 1).collect();
        while out.ends_with(' ') {
            out.pop();
        }
        out.push('…');
        out
    }
}

/// Truncates `text` to at most `max_units` UTF-16 code units (for Win32 `NOTIFYICONDATAW.szTip`).
pub fn truncate_utf16(text: &str, max_units: usize) -> String {
    if max_units == 0 {
        return String::new();
    }
    let total_units: usize = text.chars().map(char::len_utf16).sum();
    if total_units <= max_units {
        return text.to_owned();
    }
    let limit = max_units.saturating_sub(1);
    let mut out = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if used + len > limit {
            break;
        }
        out.push(ch);
        used += len;
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out.push('…');
    out
}

/// Escapes `_` for DBusMenu (`ksni`) labels so underscores in song titles do not become mnemonics.
#[cfg(any(target_os = "linux", test))]
pub fn escape_ksni_mnemonic(text: &str) -> String {
    text.replace('_', "__")
}

/// Escapes `&` for Win32 `muda` menu labels so ampersands in song titles do not become mnemonics.
#[cfg(any(target_os = "windows", test))]
pub fn escape_win_mnemonic(text: &str) -> String {
    text.replace('&', "&&")
}

/// Decodes an embedded PNG icon to `(rgba_bytes, width, height)`, falling back to the
/// procedural Resona icon if decoding ever fails.
pub fn decode_rgba_icon(png_bytes: &[u8]) -> (Vec<u8>, u32, u32) {
    if let Ok(img) = image::load_from_memory(png_bytes) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        if width > 0 && height > 0 {
            return (rgba.into_raw(), width, height);
        }
    }
    let fallback = theme::generate_app_icon();
    (fallback.rgba, fallback.width, fallback.height)
}

/// Converts packed RGBA8 pixel bytes into ARGB32 network byte order required by `ksni::Icon`.
#[cfg(any(target_os = "linux", test))]
pub fn rgba_to_argb_network_order(rgba: &[u8]) -> Vec<u8> {
    let (pixels, _) = rgba.as_chunks::<4>();
    let mut argb = Vec::with_capacity(pixels.len() * 4);
    for &[r, g, b, a] in pixels {
        argb.extend_from_slice(&[a, r, g, b]);
    }
    argb
}

/// High-level commands triggered by interacting with the system tray icon or menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    ShowWindow,
    HideWindow,
    #[allow(dead_code)]
    ToggleWindow,
    TogglePlayPause,
    NextTrack,
    PrevTrack,
    Quit,
}

/// Minimum acceptable visible inner window width (`320 * 1.5 = 480` logical px) below which
/// Resona automatically recovers from Win32/winit collapsed or corrupted tray-restore sizes.
pub const MIN_RESTORE_INNER_WIDTH: f32 = 480.0;
/// Minimum acceptable visible inner window height (`80 * 1.5 = 120` logical px) below which
/// Resona automatically recovers from Win32/winit collapsed or corrupted tray-restore sizes.
pub const MIN_RESTORE_INNER_HEIGHT: f32 = 120.0;
/// Default healthy logical window size used when restoring from a corrupted/tiny state with no
/// previously recorded healthy geometry.
pub const DEFAULT_RESTORE_INNER_WIDTH: f32 = 1280.0;
pub const DEFAULT_RESTORE_INNER_HEIGHT: f32 = 760.0;
/// Resona's preferred minimum logical window size.
pub const PREFERRED_MIN_RESTORE_WIDTH: f32 = 960.0;
pub const PREFERRED_MIN_RESTORE_HEIGHT: f32 = 620.0;

/// Integer pixel rectangle (used for Win32 monitor work-area and window bounds math).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowRectPx {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
impl WindowRectPx {
    #[inline]
    pub const fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(w),
            bottom: y.saturating_add(h),
        }
    }

    #[inline]
    pub const fn width(self) -> i32 {
        self.right.saturating_sub(self.left)
    }

    #[inline]
    pub const fn height(self) -> i32 {
        self.bottom.saturating_sub(self.top)
    }

    /// Returns `(overlap_w, overlap_h)` clamped to `>= 0` with another rectangle.
    #[inline]
    pub fn overlap_dims(self, other: Self) -> (i32, i32) {
        let ov_w = self.right.min(other.right) - self.left.max(other.left);
        let ov_h = self.bottom.min(other.bottom) - self.top.max(other.top);
        (ov_w.max(0), ov_h.max(0))
    }
}

/// Returns `true` if a visible, non-minimized logical inner window size has collapsed below the
/// safe visibility floor (`480 × 120` logical px, i.e. `320 × 80` scaled by `1.5×`).
#[inline]
pub fn is_degenerate_inner_size(width: f32, height: f32) -> bool {
    !width.is_finite()
        || !height.is_finite()
        || width < MIN_RESTORE_INNER_WIDTH
        || height < MIN_RESTORE_INNER_HEIGHT
}

/// Computes a safe, findable logical inner window size (`>= 480 × 120`, preferring the last
/// known healthy size or `1280 × 760` clamped to the monitor).
pub fn compute_logical_restore_size(
    last_good: Option<egui::Vec2>,
    monitor_size: Option<egui::Vec2>,
) -> egui::Vec2 {
    let mut target = last_good
        .filter(|s| !is_degenerate_inner_size(s.x, s.y))
        .unwrap_or_else(|| egui::vec2(DEFAULT_RESTORE_INNER_WIDTH, DEFAULT_RESTORE_INNER_HEIGHT));

    target.x = target.x.max(MIN_RESTORE_INNER_WIDTH);
    target.y = target.y.max(MIN_RESTORE_INNER_HEIGHT);

    if let Some(mon) = monitor_size {
        if mon.x.is_finite() && mon.y.is_finite() && mon.x >= 320.0 && mon.y >= 120.0 {
            let max_w = (mon.x - 48.0).max(MIN_RESTORE_INNER_WIDTH.min(mon.x));
            let max_h = (mon.y - 64.0).max(MIN_RESTORE_INNER_HEIGHT.min(mon.y));
            target.x = target.x.min(max_w).max(MIN_RESTORE_INNER_WIDTH.min(mon.x));
            target.y = target.y.min(max_h).max(MIN_RESTORE_INNER_HEIGHT.min(mon.y));
        }
    }

    target
}

/// Pure, unit-testable bounds recovery check for Win32 window restore.
///
/// Returns `Some(repaired_outer_rect)` if the window is collapsed smaller than the `480 × 120`
/// logical floor (scaled by `dpi_scale`) or positioned off-screen (e.g. Win32 `-32000, -32000`
/// iconic coordinates or a disconnected monitor). Returns `None` when the window is healthy.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn compute_safe_restore_outer_rect(
    current_outer: WindowRectPx,
    current_client_px: (i32, i32),
    saved_outer: Option<WindowRectPx>,
    work_area: WindowRectPx,
    dpi_scale: f32,
) -> Option<WindowRectPx> {
    let work_w = work_area.width().max(1);
    let work_h = work_area.height().max(1);
    let scale = if dpi_scale.is_finite() && dpi_scale > 0.25 {
        dpi_scale.clamp(0.5, 4.0)
    } else {
        1.0
    };

    let min_w = ((MIN_RESTORE_INNER_WIDTH * scale).round() as i32).min(work_w);
    let min_h = ((MIN_RESTORE_INNER_HEIGHT * scale).round() as i32).min(work_h);

    let too_small = current_client_px.0 < min_w
        || current_client_px.1 < min_h
        || current_outer.width() < min_w
        || current_outer.height() < min_h;

    let (ov_w, ov_h) = current_outer.overlap_dims(work_area);
    let visible_req_w = 120.min(min_w);
    let visible_req_h = 48.min(min_h);
    let off_screen = ov_w < visible_req_w || ov_h < visible_req_h;

    if !too_small && !off_screen {
        return None;
    }

    let valid_saved = saved_outer.filter(|r| r.width() >= min_w && r.height() >= min_h);

    let (raw_w, raw_h) = if let Some(saved) = valid_saved {
        (saved.width(), saved.height())
    } else if !too_small {
        (current_outer.width(), current_outer.height())
    } else {
        let def_w = (DEFAULT_RESTORE_INNER_WIDTH * scale).round() as i32;
        let def_h = (DEFAULT_RESTORE_INNER_HEIGHT * scale).round() as i32;
        (def_w, def_h)
    };

    let target_w = raw_w.clamp(min_w, work_w);
    let target_h = raw_h.clamp(min_h, work_h);

    let max_left = work_area.right - target_w;
    let max_top = work_area.bottom - target_h;

    let (raw_left, raw_top) = if !off_screen {
        (current_outer.left, current_outer.top)
    } else if let Some(saved) = valid_saved {
        let (sov_w, sov_h) = saved.overlap_dims(work_area);
        if sov_w >= visible_req_w && sov_h >= visible_req_h {
            (saved.left, saved.top)
        } else {
            (
                work_area.left + (work_w - target_w) / 2,
                work_area.top + (work_h - target_h) / 2,
            )
        }
    } else {
        (
            work_area.left + (work_w - target_w) / 2,
            work_area.top + (work_h - target_h) / 2,
        )
    };

    let left = raw_left.clamp(work_area.left, max_left.max(work_area.left));
    let top = raw_top.clamp(work_area.top, max_top.max(work_area.top));

    Some(WindowRectPx::from_xywh(left, top, target_w, target_h))
}

#[derive(Debug, Default)]
struct SavedWindowGeometry {
    last_good_inner_os: Option<egui::Vec2>,
    was_maximized: bool,
    last_recovery_at: Option<Instant>,
    #[cfg(target_os = "windows")]
    last_good_outer_px: Option<WindowRectPx>,
}

/// Platform-aware handle for showing, hiding, focusing, and closing the main viewport
/// even when `eframe::App::update()` is paused while hidden.
#[derive(Clone)]
pub struct WindowWakeTarget {
    ctx: egui::Context,
    is_wayland: bool,
    saved_geometry: Arc<Mutex<SavedWindowGeometry>>,
    restore_guard_until: Arc<Mutex<Option<Instant>>>,
    #[cfg(target_os = "windows")]
    hwnd: Option<isize>,
}

impl WindowWakeTarget {
    pub fn from_raw_handle(ctx: egui::Context, raw: Option<RawWindowHandle>) -> Self {
        let is_wayland = matches!(raw, Some(RawWindowHandle::Wayland(_)));
        #[cfg(target_os = "windows")]
        let hwnd = match raw {
            Some(RawWindowHandle::Win32(h)) => Some(h.hwnd.get()),
            _ => None,
        };
        Self {
            ctx,
            is_wayland,
            saved_geometry: Arc::new(Mutex::new(SavedWindowGeometry::default())),
            // Guard the first 1.5s after startup as well so any corrupted persisted window
            // dimensions (e.g. eframe saving 0×0 while minimized) are rescued automatically.
            restore_guard_until: Arc::new(Mutex::new(Some(
                Instant::now() + Duration::from_millis(1500),
            ))),
            #[cfg(target_os = "windows")]
            hwnd,
        }
    }

    /// Records the current healthy visible window dimensions so restoring from tray always
    /// returns to a usable, findable size even if Windows collapses the HWND while hidden.
    pub fn record_healthy_window(&self, inner_os_logical: egui::Vec2, maximized: bool) {
        if is_degenerate_inner_size(inner_os_logical.x, inner_os_logical.y) {
            return;
        }
        let mut geom = self
            .saved_geometry
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        geom.last_good_inner_os = Some(inner_os_logical);
        geom.was_maximized = maximized;

        #[cfg(target_os = "windows")]
        if let Some(raw_hwnd) = self.hwnd {
            let dpi_scale = self.ctx.native_pixels_per_point().unwrap_or(1.0);
            if let Some(normal_rect) = win32_read_healthy_normal_rect(raw_hwnd, dpi_scale) {
                geom.last_good_outer_px = Some(normal_rect);
            }
        }
    }

    /// Arm a short post-restore window-geometry verification window on the UI thread.
    fn arm_restore_guard(&self) {
        let mut guard = self
            .restore_guard_until
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *guard = Some(Instant::now() + Duration::from_millis(1500));
    }

    /// Reliably restores, unminimizes, focuses, and repaints the main window from any thread.
    pub fn show_and_focus(&self) {
        self.arm_restore_guard();

        #[cfg(target_os = "windows")]
        let (was_iconic, was_maximized) = {
            let (saved_outer, saved_max) = {
                let g = self
                    .saved_geometry
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                (g.last_good_outer_px, g.was_maximized)
            };
            if let Some(raw_hwnd) = self.hwnd {
                let dpi_scale = self.ctx.native_pixels_per_point().unwrap_or(1.0);
                win32_show_and_repair_hwnd(raw_hwnd, saved_outer, saved_max, dpi_scale)
            } else {
                (false, saved_max)
            }
        };

        // Queue egui viewport commands so winit's internal window flags & ViewportInfo stay synced.
        // On Windows, avoid sending `Minimized(false)` unless the window was actually iconic so
        // winit's `WindowFlags::apply_diff` does not run a spurious `SW_RESTORE` / style thrash
        // that can unmaximize or collapse a normal hidden window.
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        #[cfg(target_os = "windows")]
        {
            if was_iconic {
                self.ctx
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            }
            if was_maximized {
                self.ctx
                    .send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            self.ctx
                .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        if self.is_wayland {
            // Triggers xdg_activation_v1::activate in winit's Wayland backend to raise the surface.
            self.ctx
                .send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                    egui::UserAttentionType::Informational,
                ));
        }
        self.ctx.request_repaint();
    }

    /// Called on the UI thread while the window is visible and not minimized to guarantee the
    /// restored window never remains ultra-small (below `480 × 120` logical px) or off-screen
    /// after winit finishes processing `ViewportCommand::Visible(true)`.
    pub fn verify_visible_window_size(&self, ctx: &egui::Context) {
        let zoom = ctx.zoom_factor().max(0.25);
        let (inner_egui, monitor_egui, maximized) = ctx.input(|i| {
            let vp = i.viewport();
            let inner = vp
                .inner_rect
                .map(|r| r.size())
                .unwrap_or_else(|| ctx.content_rect().size());
            (inner, vp.monitor_size, vp.maximized.unwrap_or(false))
        });
        let inner_os = inner_egui * zoom;
        let monitor_os = monitor_egui.map(|m| m * zoom);

        let in_guard = {
            let mut guard = self
                .restore_guard_until
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            match *guard {
                Some(until) if Instant::now() < until => true,
                Some(_) => {
                    *guard = None;
                    false
                }
                None => false,
            }
        };

        let logical_degenerate = is_degenerate_inner_size(inner_os.x, inner_os.y);
        if !logical_degenerate {
            self.record_healthy_window(inner_os, maximized);
            #[cfg(target_os = "windows")]
            if in_guard {
                if let Some(raw_hwnd) = self.hwnd {
                    let saved_outer = self
                        .saved_geometry
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .last_good_outer_px;
                    let dpi_scale = ctx.native_pixels_per_point().unwrap_or(1.0);
                    let _ = win32_repair_hwnd_bounds_if_needed(raw_hwnd, saved_outer, dpi_scale);
                }
            }
            return;
        }

        // Rate-limit recovery dispatches so we never spam OS resize calls every frame while the
        // window manager applies the requested size.
        let (should_recover, saved_inner, saved_outer_opt) = {
            let mut geom = self
                .saved_geometry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let cooldown_ok = geom
                .last_recovery_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(200));
            if cooldown_ok {
                geom.last_recovery_at = Some(Instant::now());
            }
            #[cfg(target_os = "windows")]
            let saved_outer = geom.last_good_outer_px;
            #[cfg(not(target_os = "windows"))]
            let saved_outer: Option<WindowRectPx> = None;
            (cooldown_ok, geom.last_good_inner_os, saved_outer)
        };
        let _ = (in_guard, saved_outer_opt);

        if !should_recover {
            return;
        }

        tracing::warn!(
            width_os = inner_os.x,
            height_os = inner_os.y,
            "detected collapsed visible window size; restoring to usable bounds"
        );

        #[cfg(target_os = "windows")]
        if let Some(raw_hwnd) = self.hwnd {
            let dpi_scale = ctx.native_pixels_per_point().unwrap_or(1.0);
            let _ = win32_repair_hwnd_bounds_if_needed(raw_hwnd, saved_outer_opt, dpi_scale);
        }

        let target_os = compute_logical_restore_size(saved_inner, monitor_os);
        let min_os = egui::vec2(
            PREFERRED_MIN_RESTORE_WIDTH.min(target_os.x),
            PREFERRED_MIN_RESTORE_HEIGHT.min(target_os.y),
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min_os / zoom));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target_os / zoom));
        ctx.request_repaint();
    }

    /// Hides the main window into the system tray without terminating the application.
    pub fn hide_window(&self) {
        // Snapshot the current healthy window bounds BEFORE hiding so Win32 tray restore can
        // always recover the exact pre-hide size/position if Windows or winit collapses it.
        #[cfg(target_os = "windows")]
        if let Some(raw_hwnd) = self.hwnd {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed;
            let dpi_scale = self.ctx.native_pixels_per_point().unwrap_or(1.0);
            let zoomed = unsafe { IsZoomed(raw_hwnd as HWND) != 0 };
            let normal = win32_read_healthy_normal_rect(raw_hwnd, dpi_scale);
            let mut geom = self
                .saved_geometry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            geom.was_maximized = zoomed;
            if let Some(rect) = normal {
                geom.last_good_outer_px = Some(rect);
            }
        }

        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        if self.is_wayland {
            // winit 0.30's Wayland Window::set_visible(false) is a no-op; minimize instead.
            self.ctx
                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        self.ctx.request_repaint();
    }

    /// Requests a full application close, waking hidden windows cleanly on Windows and Linux.
    pub fn request_close(&self) {
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        self.ctx.request_repaint();

        // On Windows, post WM_CLOSE followed by WM_PAINT (FIFO queued) so winit receives
        // CloseRequested + RedrawRequested even when the HWND is hidden (!WS_VISIBLE).
        #[cfg(target_os = "windows")]
        if let Some(raw_hwnd) = self.hwnd {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE, WM_PAINT};
            let hwnd = raw_hwnd as HWND;
            unsafe {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
                PostMessageW(hwnd, WM_PAINT, 0, 0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn win32_work_area_for_hwnd(hwnd: windows_sys::Win32::Foundation::HWND) -> WindowRectPx {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};

    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !hmon.is_null() {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                let r = info.rcWork;
                if r.right > r.left && r.bottom > r.top {
                    return WindowRectPx {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    };
                }
            }
        }
        let mut work: RECT = std::mem::zeroed();
        if SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            (&mut work as *mut RECT).cast(),
            0,
        ) != 0
            && work.right > work.left
            && work.bottom > work.top
        {
            return WindowRectPx {
                left: work.left,
                top: work.top,
                right: work.right,
                bottom: work.bottom,
            };
        }
    }
    WindowRectPx::from_xywh(0, 0, 1920, 1040)
}

#[cfg(target_os = "windows")]
fn win32_read_healthy_normal_rect(raw_hwnd: isize, dpi_scale: f32) -> Option<WindowRectPx> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, WINDOWPLACEMENT};

    let hwnd = raw_hwnd as HWND;
    let scale = if dpi_scale.is_finite() && dpi_scale > 0.25 {
        dpi_scale.clamp(0.5, 4.0)
    } else {
        1.0
    };
    let min_w = (MIN_RESTORE_INNER_WIDTH * scale).round() as i32;
    let min_h = (MIN_RESTORE_INNER_HEIGHT * scale).round() as i32;

    unsafe {
        let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(hwnd, &mut wp) == 0 {
            return None;
        }
        let r = WindowRectPx {
            left: wp.rcNormalPosition.left,
            top: wp.rcNormalPosition.top,
            right: wp.rcNormalPosition.right,
            bottom: wp.rcNormalPosition.bottom,
        };
        if r.width() >= min_w && r.height() >= min_h {
            Some(r)
        } else {
            None
        }
    }
}

#[cfg(target_os = "windows")]
fn win32_repair_hwnd_bounds_if_needed(
    raw_hwnd: isize,
    saved_outer: Option<WindowRectPx>,
    dpi_scale: f32,
) -> bool {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowRect, IsIconic, SetWindowPos, SWP_FRAMECHANGED, SWP_NOZORDER,
        SWP_SHOWWINDOW,
    };

    let hwnd = raw_hwnd as HWND;
    unsafe {
        if IsIconic(hwnd) != 0 {
            return false;
        }
        let mut outer_rc: RECT = std::mem::zeroed();
        let mut client_rc: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut outer_rc) == 0 || GetClientRect(hwnd, &mut client_rc) == 0 {
            return false;
        }
        let outer = WindowRectPx {
            left: outer_rc.left,
            top: outer_rc.top,
            right: outer_rc.right,
            bottom: outer_rc.bottom,
        };
        let client_dims = (
            client_rc.right.saturating_sub(client_rc.left),
            client_rc.bottom.saturating_sub(client_rc.top),
        );
        let work_area = win32_work_area_for_hwnd(hwnd);

        if let Some(target) =
            compute_safe_restore_outer_rect(outer, client_dims, saved_outer, work_area, dpi_scale)
        {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                target.left,
                target.top,
                target.width(),
                target.height(),
                SWP_NOZORDER | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
            );
            return true;
        }
    }
    false
}

#[cfg(target_os = "windows")]
fn win32_show_and_repair_hwnd(
    raw_hwnd: isize,
    saved_outer: Option<WindowRectPx>,
    saved_maximized: bool,
    dpi_scale: f32,
) -> (bool, bool) {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetWindowPlacement, IsIconic, IsZoomed, PostMessageW,
        SetForegroundWindow, SetWindowPlacement, ShowWindow, WINDOWPLACEMENT, SW_RESTORE, SW_SHOW,
        SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SW_SHOWNORMAL, WM_PAINT,
    };

    let hwnd = raw_hwnd as HWND;
    unsafe {
        let was_iconic = IsIconic(hwnd) != 0;
        let is_zoomed = IsZoomed(hwnd) != 0;
        let work_area = win32_work_area_for_hwnd(hwnd);

        // Repair a corrupted/tiny/off-screen WINDOWPLACEMENT.rcNormalPosition BEFORE showing so
        // SW_RESTORE / SW_SHOWNORMAL cannot restore to a tiny pixel sliver or (-32000, -32000).
        let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        let mut placement_was_minimized = false;
        let mut placement_repaired = false;
        if GetWindowPlacement(hwnd, &mut wp) != 0 {
            placement_was_minimized = wp.showCmd == SW_SHOWMINIMIZED as u32;
            let normal = WindowRectPx {
                left: wp.rcNormalPosition.left,
                top: wp.rcNormalPosition.top,
                right: wp.rcNormalPosition.right,
                bottom: wp.rcNormalPosition.bottom,
            };
            if let Some(fixed) = compute_safe_restore_outer_rect(
                normal,
                (normal.width(), normal.height()),
                saved_outer,
                work_area,
                dpi_scale,
            ) {
                wp.rcNormalPosition = RECT {
                    left: fixed.left,
                    top: fixed.top,
                    right: fixed.right,
                    bottom: fixed.bottom,
                };
                wp.showCmd = if saved_maximized || is_zoomed {
                    SW_SHOWMAXIMIZED as u32
                } else {
                    SW_SHOWNORMAL as u32
                };
                SetWindowPlacement(hwnd, &wp);
                placement_repaired = true;
            }
        }

        let want_maximized = saved_maximized || is_zoomed;
        let show_cmd = if want_maximized {
            SW_SHOWMAXIMIZED
        } else if was_iconic || placement_was_minimized {
            SW_RESTORE
        } else if placement_repaired {
            SW_SHOWNORMAL
        } else {
            SW_SHOW
        };

        ShowWindow(hwnd, show_cmd);

        // Post-show safety check: if Windows still left the HWND collapsed to tiny pixels or
        // off-screen (e.g. after a fullscreen game resolution change or iconic hide), snap it
        // immediately via SetWindowPos.
        let _ = win32_repair_hwnd_bounds_if_needed(raw_hwnd, saved_outer, dpi_scale);

        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        PostMessageW(hwnd, WM_PAINT, 0, 0);

        (was_iconic || placement_was_minimized, want_maximized)
    }
}

/// Shared atomic/thread-safe state accessed by the tray backend, audio bridge, and UI thread.
#[derive(Clone)]
struct TrayShared {
    wake: WindowWakeTarget,
    engine: AudioEngineHandle,
    window_hidden: Arc<AtomicBool>,
    window_minimized: Arc<AtomicBool>,
    explicit_quit: Arc<AtomicBool>,
    tray_available: Arc<AtomicBool>,
    icon_visible: Arc<AtomicBool>,
    shutdown_requested: Arc<AtomicBool>,
    last_hide_instant: Arc<Mutex<Option<Instant>>>,
    last_state: Arc<Mutex<TrayViewState>>,
    enable_quit_watchdog: bool,
}

impl TrayShared {
    fn is_window_away(&self) -> bool {
        self.window_hidden.load(Ordering::SeqCst) || self.window_minimized.load(Ordering::SeqCst)
    }

    fn record_hidden(&self, hidden: bool) {
        let mut guard = self
            .last_hide_instant
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *guard = hidden.then(Instant::now);
    }

    fn update_cached_visibility(&self, hidden: bool) -> TrayViewState {
        let mut guard = self.last_state.lock().unwrap_or_else(|e| e.into_inner());
        let next = guard.with_window_hidden(hidden);
        *guard = next.clone();
        next
    }
}

/// Dispatches a `TrayCommand` immediately from any background tray thread without depending
/// on `eframe::App::update()` being actively scheduled.
///
/// Returns `Some(updated_view_state)` when window visibility changed so the caller can
/// immediately refresh the `"Show Resona"` / `"Hide Resona"` menu label.
fn dispatch_tray_command(cmd: TrayCommand, shared: &TrayShared) -> Option<TrayViewState> {
    match cmd {
        TrayCommand::ShowWindow => {
            shared.window_hidden.store(false, Ordering::SeqCst);
            shared.window_minimized.store(false, Ordering::SeqCst);
            shared.record_hidden(false);
            let next = shared.update_cached_visibility(false);
            shared.wake.show_and_focus();
            Some(next)
        }
        TrayCommand::HideWindow => {
            shared.window_hidden.store(true, Ordering::SeqCst);
            shared.record_hidden(true);
            let next = shared.update_cached_visibility(true);
            shared.wake.hide_window();
            Some(next)
        }
        TrayCommand::ToggleWindow => {
            if shared.is_window_away() {
                dispatch_tray_command(TrayCommand::ShowWindow, shared)
            } else {
                dispatch_tray_command(TrayCommand::HideWindow, shared)
            }
        }
        TrayCommand::TogglePlayPause => {
            shared.engine.send(AudioCommand::TogglePlayPause);
            None
        }
        TrayCommand::NextTrack => {
            shared.engine.send(AudioCommand::Next);
            None
        }
        TrayCommand::PrevTrack => {
            shared.engine.send(AudioCommand::Prev);
            None
        }
        TrayCommand::Quit => {
            shared.explicit_quit.store(true, Ordering::SeqCst);
            let was_away = shared.is_window_away();
            shared.wake.request_close();

            // Safety net for compositors (e.g. occluded Wayland surfaces) that defer redraws
            // on hidden/minimized windows: if clean eframe teardown hasn't exited within 1.5s,
            // shut down audio cleanly and exit without hanging.
            if was_away && shared.enable_quit_watchdog {
                let engine = shared.engine.clone();
                let shutdown_requested = shared.shutdown_requested.clone();
                let _ = std::thread::Builder::new()
                    .name("resona-quit-watchdog".to_owned())
                    .spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(1500));
                        if !shutdown_requested.load(Ordering::SeqCst) {
                            tracing::warn!(
                                "hidden window did not complete eframe shutdown in time; forcing clean exit"
                            );
                            engine.send(AudioCommand::Shutdown);
                            std::thread::sleep(std::time::Duration::from_millis(150));
                            std::process::exit(0);
                        }
                    });
            }
            None
        }
    }
}

/// Backend handle for pushing state updates and clean shutdown.
#[derive(Clone)]
enum TrayBackend {
    Disabled,
    #[cfg(target_os = "linux")]
    Linux {
        tx: tokio::sync::mpsc::UnboundedSender<linux::LinuxTrayMsg>,
    },
    #[cfg(target_os = "windows")]
    Windows {
        thread_id: u32,
        queue: Arc<Mutex<std::collections::VecDeque<windows::WinTrayCmd>>>,
        shutdown_flag: Arc<AtomicBool>,
        shutdown_done: Arc<(Mutex<bool>, std::sync::Condvar)>,
    },
}

/// Cloneable, thread-safe controller for the Resona system tray icon & menu.
///
/// Shared between `YtMusicApp` (UI thread) and the Tokio audio wake bridge so tray metadata
/// stays live even while the main window is hidden.
#[derive(Clone)]
pub struct TrayController {
    shared: TrayShared,
    backend: TrayBackend,
}

impl TrayController {
    /// Creates a no-op disabled tray controller (used in `--screenshot` mode, headless CI,
    /// or when the OS has no tray host available).
    pub fn disabled(
        wake: WindowWakeTarget,
        engine: AudioEngineHandle,
        initial_snapshot: &PlaybackSnapshot,
        window_hidden: Arc<AtomicBool>,
        window_minimized: Arc<AtomicBool>,
        explicit_quit: Arc<AtomicBool>,
    ) -> Self {
        let initial_state = TrayViewState::from_snapshot(
            initial_snapshot,
            window_hidden.load(Ordering::Relaxed) || window_minimized.load(Ordering::Relaxed),
        );
        Self {
            shared: TrayShared {
                wake,
                engine,
                window_hidden,
                window_minimized,
                explicit_quit,
                tray_available: Arc::new(AtomicBool::new(false)),
                icon_visible: Arc::new(AtomicBool::new(false)),
                shutdown_requested: Arc::new(AtomicBool::new(false)),
                last_hide_instant: Arc::new(Mutex::new(None)),
                last_state: Arc::new(Mutex::new(initial_state)),
                enable_quit_watchdog: false,
            },
            backend: TrayBackend::Disabled,
        }
    }

    /// Spawns the platform-native system tray icon if `enabled` is true and a tray environment
    /// is available. Never panics if the desktop has no tray daemon — degrades gracefully.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        rt_handle: &Handle,
        wake: WindowWakeTarget,
        engine: AudioEngineHandle,
        initial_snapshot: &PlaybackSnapshot,
        window_hidden: Arc<AtomicBool>,
        window_minimized: Arc<AtomicBool>,
        explicit_quit: Arc<AtomicBool>,
        enabled: bool,
    ) -> Self {
        if !enabled {
            tracing::debug!("system tray disabled for ephemeral/screenshot mode");
            return Self::disabled(
                wake,
                engine,
                initial_snapshot,
                window_hidden,
                window_minimized,
                explicit_quit,
            );
        }

        let initial_state = TrayViewState::from_snapshot(
            initial_snapshot,
            window_hidden.load(Ordering::Relaxed) || window_minimized.load(Ordering::Relaxed),
        );
        let shared = TrayShared {
            wake,
            engine,
            window_hidden,
            window_minimized,
            explicit_quit,
            tray_available: Arc::new(AtomicBool::new(false)),
            icon_visible: Arc::new(AtomicBool::new(false)),
            shutdown_requested: Arc::new(AtomicBool::new(false)),
            last_hide_instant: Arc::new(Mutex::new(None)),
            last_state: Arc::new(Mutex::new(initial_state.clone())),
            enable_quit_watchdog: true,
        };

        #[cfg(target_os = "linux")]
        let backend = {
            let _ = initial_state;
            linux::spawn(rt_handle, shared.clone())
        };

        #[cfg(target_os = "windows")]
        let backend = {
            let _ = (rt_handle, initial_state);
            windows::spawn(shared.clone())
        };

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let backend = {
            let _ = (rt_handle, initial_state);
            tracing::info!(
                "system tray not implemented for this target OS; continuing without tray"
            );
            TrayBackend::Disabled
        };

        Self { shared, backend }
    }

    /// Returns true if a live OS tray backend is available (able to show an icon on hide).
    #[allow(dead_code)]
    pub fn is_available(&self) -> bool {
        self.shared.tray_available.load(Ordering::SeqCst)
    }

    /// Returns true if the system tray icon is currently shown/registered with the OS.
    #[allow(dead_code)]
    pub fn is_icon_visible(&self) -> bool {
        self.shared.icon_visible.load(Ordering::SeqCst)
    }

    /// Accesses the platform-aware `WindowWakeTarget`.
    pub fn wake_target(&self) -> &WindowWakeTarget {
        &self.shared.wake
    }

    /// On-demand activation called when intercepting a window close (`X`).
    ///
    /// Registers/shows the OS tray icon with the latest playback state and waits briefly for
    /// confirmation. Returns `true` only if the icon is actually live (marking the window hidden);
    /// returns `false` if disabled or if no tray host (e.g. Linux `StatusNotifierWatcher`) exists,
    /// so the caller can safely allow the application to close normally instead of stranding it.
    pub fn try_activate_for_hide(&self, snapshot: &PlaybackSnapshot) -> bool {
        if self.shared.shutdown_requested.load(Ordering::SeqCst)
            || matches!(self.backend, TrayBackend::Disabled)
        {
            return false;
        }
        let state = TrayViewState::from_snapshot(snapshot, true);
        {
            let mut guard = self
                .shared
                .last_state
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *guard = state.clone();
        }

        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel::<bool>(1);
        let sent = match &self.backend {
            TrayBackend::Disabled => false,
            #[cfg(target_os = "linux")]
            TrayBackend::Linux { tx } => tx
                .send(linux::LinuxTrayMsg::ShowIcon {
                    state,
                    reply: reply_tx,
                })
                .is_ok(),
            #[cfg(target_os = "windows")]
            TrayBackend::Windows {
                thread_id, queue, ..
            } => {
                queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(windows::WinTrayCmd::ShowIcon {
                        state,
                        reply: reply_tx,
                    });
                windows::wake_tray_thread(*thread_id);
                true
            }
        };
        if !sent {
            return false;
        }

        let activated = reply_rx
            .recv_timeout(Duration::from_millis(900))
            .unwrap_or(false);
        if activated {
            self.shared.icon_visible.store(true, Ordering::SeqCst);
            self.shared.window_hidden.store(true, Ordering::SeqCst);
            self.shared.record_hidden(true);
        }
        activated
    }

    /// Removes/unregisters the OS tray icon if currently visible (safe to call repeatedly).
    pub fn hide_icon(&self) {
        self.shared.icon_visible.store(false, Ordering::SeqCst);
        match &self.backend {
            TrayBackend::Disabled => {}
            #[cfg(target_os = "linux")]
            TrayBackend::Linux { tx } => {
                let _ = tx.send(linux::LinuxTrayMsg::HideIcon);
            }
            #[cfg(target_os = "windows")]
            TrayBackend::Windows {
                thread_id, queue, ..
            } => {
                queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(windows::WinTrayCmd::HideIcon);
                windows::wake_tray_thread(*thread_id);
            }
        }
    }

    /// Restores, unminimizes, and focuses the main window from any thread (used by the
    /// single-instance activation listener), immediately clearing `window_hidden`/`window_minimized`
    /// and removing the on-demand tray icon.
    pub fn show_and_focus_window(&self) {
        let _ = dispatch_tray_command(TrayCommand::ShowWindow, &self.shared);
        self.hide_icon();
    }

    /// Marks the window as hidden to tray and stamps the hide timestamp so UI reconciliation
    /// ignores transient frames before the OS finishes hiding the window.
    #[allow(dead_code)]
    pub fn mark_window_hidden(&self, snapshot: &PlaybackSnapshot) {
        self.shared.window_hidden.store(true, Ordering::SeqCst);
        self.shared.record_hidden(true);
        self.sync_from_snapshot(snapshot);
    }

    /// Clears the hidden flag (e.g. when the user restores the window via dock/taskbar/Alt+Tab)
    /// and tears down the on-demand tray icon.
    pub fn mark_window_shown(&self, snapshot: &PlaybackSnapshot) {
        self.shared.window_hidden.store(false, Ordering::SeqCst);
        self.shared.record_hidden(false);
        self.sync_from_snapshot(snapshot);
        self.hide_icon();
    }

    /// Returns how long ago the window was hidden via close-to-tray or the tray menu, if hidden.
    pub fn elapsed_since_hide(&self) -> Option<Duration> {
        self.shared
            .last_hide_instant
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .map(|t| t.elapsed())
    }

    /// Updates cached tray metadata from `snapshot` and pushes to the OS only when the on-demand
    /// tray icon is currently visible and a visible field changed (zero overhead while open or on
    /// 4 Hz `position_ms` ticks).
    pub fn sync_from_snapshot(&self, snapshot: &PlaybackSnapshot) {
        let away = self.shared.is_window_away();
        let next = TrayViewState::from_snapshot(snapshot, away);
        {
            let mut guard = self
                .shared
                .last_state
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if *guard == next {
                return;
            }
            *guard = next.clone();
        }
        if matches!(self.backend, TrayBackend::Disabled)
            || !self.shared.icon_visible.load(Ordering::Acquire)
        {
            return;
        }
        self.push_state_to_backend(next);
    }

    fn push_state_to_backend(&self, state: TrayViewState) {
        match &self.backend {
            TrayBackend::Disabled => {}
            #[cfg(target_os = "linux")]
            TrayBackend::Linux { tx } => {
                let _ = tx.send(linux::LinuxTrayMsg::Sync(state));
            }
            #[cfg(target_os = "windows")]
            TrayBackend::Windows {
                thread_id, queue, ..
            } => {
                queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(windows::WinTrayCmd::Sync(state));
                windows::wake_tray_thread(*thread_id);
            }
        }
    }

    /// Cleanly removes the system tray icon and stops background tray tasks/threads.
    pub fn shutdown(&self) {
        if self.shared.shutdown_requested.swap(true, Ordering::SeqCst) {
            return;
        }
        self.shared.tray_available.store(false, Ordering::SeqCst);
        self.shared.icon_visible.store(false, Ordering::SeqCst);
        match &self.backend {
            TrayBackend::Disabled => {}
            #[cfg(target_os = "linux")]
            TrayBackend::Linux { tx } => {
                let _ = tx.send(linux::LinuxTrayMsg::Shutdown);
            }
            #[cfg(target_os = "windows")]
            TrayBackend::Windows {
                thread_id,
                queue,
                shutdown_flag,
                shutdown_done,
            } => {
                shutdown_flag.store(true, Ordering::SeqCst);
                queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(windows::WinTrayCmd::Shutdown);
                windows::wake_tray_thread(*thread_id);
                // Wait briefly for Shell_NotifyIconW(NIM_DELETE) on the owning thread so
                // eframe's `process::exit(0)` does not leave a stale ghost tray icon behind.
                let (lock, cvar) = &**shutdown_done;
                let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                if !*guard {
                    let _ = cvar.wait_timeout(guard, Duration::from_millis(500));
                }
            }
        }
    }
}

// ============================================================================
// Linux Backend: Pure-Rust D-Bus StatusNotifierItem (`ksni` + `tokio`)
// ============================================================================

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use ksni::menu::StandardItem;
    use ksni::{MenuItem, OfflineReason, ToolTip, Tray, TrayMethods};
    use tokio::sync::mpsc;

    pub(super) enum LinuxTrayMsg {
        ShowIcon {
            state: TrayViewState,
            reply: std::sync::mpsc::SyncSender<bool>,
        },
        HideIcon,
        Sync(TrayViewState),
        WatcherDropped,
        Shutdown,
    }

    struct ResonaKsniTray {
        shared: TrayShared,
        state: TrayViewState,
        icons: Vec<ksni::Icon>,
        tx: mpsc::UnboundedSender<LinuxTrayMsg>,
    }

    impl Tray for ResonaKsniTray {
        // Left-click calls `activate()` to restore & focus Resona; right-click opens context menu.
        const MENU_ON_ACTIVATE: bool = false;

        fn id(&self) -> String {
            "resona".to_owned()
        }

        fn category(&self) -> ksni::Category {
            ksni::Category::ApplicationStatus
        }

        fn title(&self) -> String {
            "Resona".to_owned()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icons.clone()
        }

        fn tool_tip(&self) -> ToolTip {
            ToolTip {
                icon_pixmap: self.icons.clone(),
                title: "Resona".to_owned(),
                description: self.state.tooltip.clone(),
                ..Default::default()
            }
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            if let Some(next) = dispatch_tray_command(TrayCommand::ShowWindow, &self.shared) {
                self.state = next;
            }
            // Tear down the tray icon right after this D-Bus callback returns.
            self.shared.icon_visible.store(false, Ordering::SeqCst);
            let _ = self.tx.send(LinuxTrayMsg::HideIcon);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            vec![
                StandardItem {
                    label: "Show Resona".to_owned(),
                    activate: Box::new(|this: &mut Self| {
                        if let Some(next) =
                            dispatch_tray_command(TrayCommand::ShowWindow, &this.shared)
                        {
                            this.state = next;
                        }
                        this.shared.icon_visible.store(false, Ordering::SeqCst);
                        let _ = this.tx.send(LinuxTrayMsg::HideIcon);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: escape_ksni_mnemonic(&self.state.status_label),
                    enabled: false,
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: escape_ksni_mnemonic(self.state.play_pause_label),
                    activate: Box::new(|this: &mut Self| {
                        dispatch_tray_command(TrayCommand::TogglePlayPause, &this.shared);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Next Track".to_owned(),
                    activate: Box::new(|this: &mut Self| {
                        dispatch_tray_command(TrayCommand::NextTrack, &this.shared);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Previous Track".to_owned(),
                    activate: Box::new(|this: &mut Self| {
                        dispatch_tray_command(TrayCommand::PrevTrack, &this.shared);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Quit Resona".to_owned(),
                    activate: Box::new(|this: &mut Self| {
                        dispatch_tray_command(TrayCommand::Quit, &this.shared);
                    }),
                    ..Default::default()
                }
                .into(),
            ]
        }

        fn watcher_online(&self) {
            self.shared.tray_available.store(true, Ordering::SeqCst);
            tracing::info!("Linux StatusNotifierWatcher online; system tray active");
        }

        fn watcher_offline(&self, reason: OfflineReason) -> bool {
            self.shared.icon_visible.store(false, Ordering::SeqCst);
            tracing::warn!(
                ?reason,
                "Linux StatusNotifierWatcher went offline while tray icon was active"
            );
            // If the window is currently hidden, restore it so the user is never stranded.
            if self.shared.window_hidden.load(Ordering::SeqCst) {
                let _ = dispatch_tray_command(TrayCommand::ShowWindow, &self.shared);
            }
            let _ = self.tx.send(LinuxTrayMsg::WatcherDropped);
            false
        }
    }

    pub(super) fn spawn(rt_handle: &Handle, shared: TrayShared) -> TrayBackend {
        if !has_linux_session_dbus() {
            tracing::info!("D-Bus session bus unavailable; Linux system tray disabled");
            return TrayBackend::Disabled;
        }

        let (tx, mut rx) = mpsc::unbounded_channel::<LinuxTrayMsg>();
        let supervisor_tx = tx.clone();
        shared.tray_available.store(true, Ordering::SeqCst);

        rt_handle.spawn(async move {
            let mut active_handle: Option<ksni::Handle<ResonaKsniTray>> = None;
            let mut cached_icons: Option<Vec<ksni::Icon>> = None;

            while let Some(msg) = rx.recv().await {
                match msg {
                    LinuxTrayMsg::ShowIcon { state, reply } => {
                        if let Some(ref handle) = active_handle {
                            let _ = handle.update(move |t| t.state = state).await;
                            let _ = reply.send(true);
                            continue;
                        }
                        let icons = cached_icons.get_or_insert_with(build_ksni_icons).clone();
                        let tray = ResonaKsniTray {
                            shared: shared.clone(),
                            state,
                            icons,
                            tx: supervisor_tx.clone(),
                        };
                        let spawn_res = tokio::time::timeout(
                            Duration::from_millis(800),
                            tray.assume_sni_available(false)
                                .disable_dbus_name(is_linux_sandboxed())
                                .spawn(),
                        )
                        .await;

                        match spawn_res {
                            Ok(Ok(handle)) => {
                                tracing::info!("registered on-demand Linux ksni tray icon");
                                active_handle = Some(handle);
                                shared.tray_available.store(true, Ordering::SeqCst);
                                let _ = reply.send(true);
                            }
                            Ok(Err(err)) => {
                                tracing::info!(
                                    error = %err,
                                    "no Linux StatusNotifierWatcher available on close; allowing normal exit"
                                );
                                shared.tray_available.store(false, Ordering::SeqCst);
                                let _ = reply.send(false);
                            }
                            Err(_) => {
                                tracing::warn!(
                                    "timed out registering Linux tray icon; allowing normal exit"
                                );
                                let _ = reply.send(false);
                            }
                        }
                    }
                    LinuxTrayMsg::HideIcon | LinuxTrayMsg::WatcherDropped => {
                        shared.icon_visible.store(false, Ordering::SeqCst);
                        if let Some(handle) = active_handle.take() {
                            handle.shutdown().await;
                            tracing::info!("removed on-demand Linux ksni tray icon");
                        }
                    }
                    LinuxTrayMsg::Sync(next) => {
                        if let Some(ref handle) = active_handle {
                            let _ = handle.update(move |t| t.state = next).await;
                        }
                    }
                    LinuxTrayMsg::Shutdown => {
                        shared.icon_visible.store(false, Ordering::SeqCst);
                        if let Some(handle) = active_handle.take() {
                            handle.shutdown().await;
                        }
                        break;
                    }
                }
            }
        });

        TrayBackend::Linux { tx }
    }

    fn build_ksni_icons() -> Vec<ksni::Icon> {
        let mut icons = Vec::with_capacity(2);
        for png in [TRAY_ICON_32_PNG, TRAY_ICON_64_PNG] {
            let (rgba, width, height) = decode_rgba_icon(png);
            icons.push(ksni::Icon {
                width: width as i32,
                height: height as i32,
                data: rgba_to_argb_network_order(&rgba),
            });
        }
        icons
    }

    fn has_linux_session_dbus() -> bool {
        if let Some(addr) = std::env::var_os("DBUS_SESSION_BUS_ADDRESS") {
            return !addr.is_empty();
        }
        if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR") {
            if std::path::Path::new(&runtime_dir).join("bus").exists() {
                return true;
            }
        }
        false
    }

    fn is_linux_sandboxed() -> bool {
        if std::path::Path::new("/.flatpak-info").exists() {
            return true;
        }
        std::env::var_os("SNAP").is_some()
    }
}

// ============================================================================
// Windows Backend: Pure Win32 `tray-icon` + `muda` on dedicated message thread
// ============================================================================

#[cfg(target_os = "windows")]
mod windows {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::mpsc as std_mpsc;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PeekMessageW, PostThreadMessageW, TranslateMessage, MSG,
        PM_NOREMOVE, WM_APP, WM_USER,
    };

    const WM_APP_TRAY_SYNC: u32 = WM_APP + 1;

    const ID_SHOW_HIDE: &str = "resona.show_hide";
    const ID_STATUS: &str = "resona.status";
    const ID_PLAY_PAUSE: &str = "resona.play_pause";
    const ID_NEXT: &str = "resona.next";
    const ID_PREV: &str = "resona.prev";
    const ID_QUIT: &str = "resona.quit";

    pub(super) enum WinTrayCmd {
        ShowIcon {
            state: TrayViewState,
            reply: std_mpsc::SyncSender<bool>,
        },
        HideIcon,
        Sync(TrayViewState),
        Shutdown,
    }

    struct WinTrayInstance {
        tray: tray_icon::TrayIcon,
        status_item: MenuItem,
        play_pause_item: MenuItem,
    }

    pub(super) fn wake_tray_thread(thread_id: u32) {
        unsafe {
            PostThreadMessageW(thread_id, WM_APP_TRAY_SYNC, 0, 0);
        }
    }

    pub(super) fn spawn(shared: TrayShared) -> TrayBackend {
        let queue: Arc<Mutex<VecDeque<WinTrayCmd>>> = Arc::new(Mutex::new(VecDeque::new()));
        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let shutdown_done = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let (ready_tx, ready_rx) = std_mpsc::sync_channel::<Result<u32, String>>(1);

        let thread_shared = shared.clone();
        let thread_queue = queue.clone();
        let thread_shutdown = shutdown_flag.clone();
        let thread_done = shutdown_done.clone();

        let spawn_result = std::thread::Builder::new()
            .name("resona-tray-win".to_owned())
            .spawn(move || {
                run_win_tray_thread(
                    thread_shared,
                    thread_queue,
                    thread_shutdown,
                    thread_done,
                    ready_tx,
                );
            });

        if let Err(err) = spawn_result {
            tracing::warn!(error = %err, "failed to spawn Windows tray thread; continuing without tray");
            return TrayBackend::Disabled;
        }

        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(thread_id)) => {
                shared.tray_available.store(true, Ordering::SeqCst);
                tracing::info!("Windows on-demand system tray thread ready");
                TrayBackend::Windows {
                    thread_id,
                    queue,
                    shutdown_flag,
                    shutdown_done,
                }
            }
            Ok(Err(err)) => {
                tracing::warn!(error = %err, "failed to initialize Windows tray thread; continuing without tray");
                TrayBackend::Disabled
            }
            Err(_) => {
                tracing::warn!("timed out waiting for Windows tray thread; continuing without tray");
                TrayBackend::Disabled
            }
        }
    }

    fn build_win_tray_instance(initial_state: &TrayViewState) -> Result<WinTrayInstance, String> {
        let (rgba, width, height) = decode_rgba_icon(TRAY_ICON_32_PNG);
        let win_icon = TrayIconImage::from_rgba(rgba, width, height)
            .map_err(|err| format!("failed to create tray icon image: {err}"))?;

        let show_item = MenuItem::with_id(ID_SHOW_HIDE, "Show Resona", true, None);
        let status_item = MenuItem::with_id(
            ID_STATUS,
            escape_win_mnemonic(&initial_state.status_label),
            false,
            None,
        );
        let play_pause_item =
            MenuItem::with_id(ID_PLAY_PAUSE, initial_state.play_pause_label, true, None);
        let next_item = MenuItem::with_id(ID_NEXT, "Next Track", true, None);
        let prev_item = MenuItem::with_id(ID_PREV, "Previous Track", true, None);
        let quit_item = MenuItem::with_id(ID_QUIT, "Quit Resona", true, None);
        let sep_top = PredefinedMenuItem::separator();
        let sep_bottom = PredefinedMenuItem::separator();

        let menu = Menu::with_items(&[
            &show_item,
            &sep_top,
            &status_item,
            &play_pause_item,
            &next_item,
            &prev_item,
            &sep_bottom,
            &quit_item,
        ])
        .map_err(|err| format!("failed to build tray menu: {err}"))?;

        let tray = TrayIconBuilder::new()
            .with_id("resona")
            .with_tooltip(&initial_state.tooltip)
            .with_icon(win_icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .map_err(|err| format!("failed to create Windows tray icon: {err}"))?;

        Ok(WinTrayInstance {
            tray,
            status_item,
            play_pause_item,
        })
    }

    fn run_win_tray_thread(
        shared: TrayShared,
        queue: Arc<Mutex<VecDeque<WinTrayCmd>>>,
        shutdown_flag: Arc<AtomicBool>,
        shutdown_done: Arc<(Mutex<bool>, std::sync::Condvar)>,
        ready_tx: std_mpsc::SyncSender<Result<u32, String>>,
    ) {
        let thread_id = unsafe { GetCurrentThreadId() };

        // Force Windows to materialize this thread's message queue before signaling ready_tx.
        let mut init_msg: MSG = unsafe { std::mem::zeroed() };
        unsafe {
            PeekMessageW(&mut init_msg, std::ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        }

        // Install global event handlers once (`tray-icon` uses a `OnceLock` internally), so
        // repeated hide/show cycles continue dispatching reliably.
        let icon_shared = shared.clone();
        let icon_queue = queue.clone();
        let icon_shutdown = shutdown_flag.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if icon_shutdown.load(Ordering::SeqCst)
                || !icon_shared.icon_visible.load(Ordering::SeqCst)
            {
                return;
            }
            let activate = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            );
            if activate {
                let _ = dispatch_tray_command(TrayCommand::ShowWindow, &icon_shared);
                icon_shared.icon_visible.store(false, Ordering::SeqCst);
                icon_queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(WinTrayCmd::HideIcon);
                wake_tray_thread(thread_id);
            }
        }));

        let menu_shared = shared.clone();
        let menu_queue = queue.clone();
        let menu_shutdown = shutdown_flag.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if menu_shutdown.load(Ordering::SeqCst)
                || !menu_shared.icon_visible.load(Ordering::SeqCst)
            {
                return;
            }
            match event.id.0.as_str() {
                ID_SHOW_HIDE => {
                    let _ = dispatch_tray_command(TrayCommand::ShowWindow, &menu_shared);
                    menu_shared.icon_visible.store(false, Ordering::SeqCst);
                    menu_queue
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push_back(WinTrayCmd::HideIcon);
                    wake_tray_thread(thread_id);
                }
                ID_PLAY_PAUSE => {
                    dispatch_tray_command(TrayCommand::TogglePlayPause, &menu_shared);
                }
                ID_NEXT => {
                    dispatch_tray_command(TrayCommand::NextTrack, &menu_shared);
                }
                ID_PREV => {
                    dispatch_tray_command(TrayCommand::PrevTrack, &menu_shared);
                }
                ID_QUIT => {
                    dispatch_tray_command(TrayCommand::Quit, &menu_shared);
                }
                _ => {}
            }
        })));

        let _ = ready_tx.send(Ok(thread_id));

        let mut active: Option<WinTrayInstance> = None;
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        'pump: loop {
            loop {
                let next_cmd = queue.lock().unwrap_or_else(|e| e.into_inner()).pop_front();
                let Some(cmd) = next_cmd else { break };
                match cmd {
                    WinTrayCmd::ShowIcon { state, reply } => {
                        if let Some(ref inst) = active {
                            apply_win_menu_state(inst, &state);
                            let _ = reply.send(true);
                        } else {
                            match build_win_tray_instance(&state) {
                                Ok(inst) => {
                                    active = Some(inst);
                                    let _ = reply.send(true);
                                }
                                Err(err) => {
                                    tracing::warn!(error = %err, "failed creating on-demand Windows tray icon");
                                    let _ = reply.send(false);
                                }
                            }
                        }
                    }
                    WinTrayCmd::HideIcon => {
                        shared.icon_visible.store(false, Ordering::SeqCst);
                        active = None;
                    }
                    WinTrayCmd::Sync(state) => {
                        if let Some(ref inst) = active {
                            apply_win_menu_state(inst, &state);
                        }
                    }
                    WinTrayCmd::Shutdown => {
                        shared.icon_visible.store(false, Ordering::SeqCst);
                        active = None;
                        break 'pump;
                    }
                }
            }
            if shutdown_flag.load(Ordering::SeqCst) {
                break;
            }

            let ret = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
            if ret <= 0 {
                break;
            }
            if msg.message == WM_APP_TRAY_SYNC {
                continue;
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        MenuEvent::set_event_handler(None);
        drop(active);
        let (lock, cvar) = &*shutdown_done;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        cvar.notify_all();
    }

    fn apply_win_menu_state(inst: &WinTrayInstance, state: &TrayViewState) {
        inst.status_item
            .set_text(escape_win_mnemonic(&state.status_label));
        inst.play_pause_item.set_text(state.play_pause_label);
        let _ = inst.tray.set_tooltip(Some(&state.tooltip));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::Pin;
    use ytm_core::{AudioStreamInfo, StreamResolver, Track, YtmError};

    struct DummyResolver;
    impl StreamResolver for DummyResolver {
        fn resolve_stream<'a>(
            &'a self,
            _video_id: &'a str,
            _force_refresh: bool,
        ) -> Pin<Box<dyn Future<Output = Result<AudioStreamInfo, YtmError>> + Send + 'a>> {
            Box::pin(async { Err(YtmError::StreamUnavailable("test".to_owned())) })
        }
    }

    fn sample_track(title: &str, artist: &str) -> Track {
        Track {
            video_id: "vid123".to_owned(),
            title: title.to_owned(),
            artists: vec![artist.to_owned()],
            ..Track::default()
        }
    }

    #[test]
    fn tray_view_state_formats_all_playback_states() {
        let mut snap = PlaybackSnapshot::default();
        let idle = TrayViewState::from_snapshot(&snap, false);
        assert_eq!(idle.status_label, "Resona — Ready");
        assert_eq!(idle.tooltip, "Resona — Ready");
        assert_eq!(idle.play_pause_label, "Play");
        assert_eq!(idle.show_hide_label, "Hide Resona");
        assert!(!idle.is_playing);
        assert!(!idle.window_hidden);

        snap.status = PlaybackStatus::Paused;
        let paused_empty = TrayViewState::from_snapshot(&snap, true);
        assert_eq!(paused_empty.status_label, "Resona — Paused");
        assert_eq!(paused_empty.show_hide_label, "Show Resona");
        assert_eq!(paused_empty.play_pause_label, "Play");

        snap.current_track = Some(sample_track("Midnight Horizon", "Nora Vance"));
        snap.status = PlaybackStatus::Playing;
        let playing = TrayViewState::from_snapshot(&snap, true);
        assert_eq!(playing.status_label, "Playing: Midnight Horizon — Nora Vance");
        assert_eq!(
            playing.tooltip,
            "Resona — Playing: Midnight Horizon — Nora Vance"
        );
        assert_eq!(playing.play_pause_label, "Pause");
        assert_eq!(playing.show_hide_label, "Show Resona");
        assert!(playing.is_playing);

        snap.status = PlaybackStatus::Buffering;
        let buffering = TrayViewState::from_snapshot(&snap, false);
        assert_eq!(
            buffering.status_label,
            "Loading: Midnight Horizon — Nora Vance"
        );
        assert_eq!(buffering.play_pause_label, "Pause");
        assert!(buffering.is_playing);

        snap.status = PlaybackStatus::Paused;
        let paused_track = TrayViewState::from_snapshot(&snap, false);
        assert_eq!(
            paused_track.status_label,
            "Paused: Midnight Horizon — Nora Vance"
        );
        assert_eq!(paused_track.play_pause_label, "Play");
        assert!(!paused_track.is_playing);
    }

    #[test]
    fn tray_view_state_truncates_long_unicode_titles_and_tooltips() {
        let long_title = "✨ ".to_owned() + &"Very Long Symphonic Movement ".repeat(6);
        let snap = PlaybackSnapshot {
            status: PlaybackStatus::Playing,
            current_track: Some(sample_track(&long_title, "Orchestra Collective")),
            ..PlaybackSnapshot::default()
        };

        let view = TrayViewState::from_snapshot(&snap, false);
        assert!(view.status_label.chars().count() <= MAX_STATUS_LABEL_CHARS);
        assert!(view.status_label.ends_with('…'));

        let utf16_len: usize = view.tooltip.chars().map(char::len_utf16).sum();
        assert!(utf16_len <= MAX_TOOLTIP_UTF16_UNITS);
        assert!(view.tooltip.ends_with('…'));
    }

    #[test]
    fn mnemonic_escaping_preserves_literal_characters() {
        assert_eq!(
            escape_ksni_mnemonic("Playing: Lo_Fi_Beats — DJ_Test"),
            "Playing: Lo__Fi__Beats — DJ__Test"
        );
        assert_eq!(
            escape_win_mnemonic("Playing: Simon & Garfunkel — Bridge"),
            "Playing: Simon && Garfunkel — Bridge"
        );
    }

    #[test]
    fn close_request_decision_matrix_handles_all_cases() {
        // Only hides when close_to_tray && tray_available && !explicit_quit && !screenshot_active.
        assert_eq!(
            evaluate_close_request(true, true, false, false),
            CloseDecision::HideToTray
        );

        // Explicit quit (Ctrl+Q, Quit Resona menu, updater relaunch) ALWAYS closes.
        assert_eq!(
            evaluate_close_request(true, true, true, false),
            CloseDecision::AllowClose
        );

        // Setting disabled -> normal close.
        assert_eq!(
            evaluate_close_request(false, true, false, false),
            CloseDecision::AllowClose
        );

        // Headless / no tray daemon -> normal close so the user is never stranded.
        assert_eq!(
            evaluate_close_request(true, false, false, false),
            CloseDecision::AllowClose
        );

        // `--screenshot` mode -> always allow close.
        assert_eq!(
            evaluate_close_request(true, true, false, true),
            CloseDecision::AllowClose
        );
    }

    #[test]
    fn embedded_tray_icons_decode_and_convert_to_argb_network_order() {
        let (rgba32, w32, h32) = decode_rgba_icon(TRAY_ICON_32_PNG);
        assert_eq!((w32, h32), (32, 32));
        assert_eq!(rgba32.len(), 32 * 32 * 4);

        let (rgba64, w64, h64) = decode_rgba_icon(TRAY_ICON_64_PNG);
        assert_eq!((w64, h64), (64, 64));
        assert_eq!(rgba64.len(), 64 * 64 * 4);

        let sample_rgba = [0x11u8, 0x22, 0x33, 0xAA, 0x44, 0x55, 0x66, 0xFF];
        assert_eq!(
            rgba_to_argb_network_order(&sample_rgba),
            vec![0xAA, 0x11, 0x22, 0x33, 0xFF, 0x44, 0x55, 0x66]
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tray_commands_toggle_visibility_quit_and_drive_audio_engine_while_hidden() {
        let (engine, mut snap_rx, _evt_rx) =
            AudioEngineHandle::spawn(Handle::current(), Arc::new(DummyResolver), None)
                .expect("spawn audio engine");

        let ctx = egui::Context::default();
        let wake = WindowWakeTarget::from_raw_handle(ctx, None);
        let window_hidden = Arc::new(AtomicBool::new(false));
        let window_minimized = Arc::new(AtomicBool::new(false));
        let explicit_quit = Arc::new(AtomicBool::new(false));

        let controller = TrayController::disabled(
            wake,
            engine.clone(),
            &PlaybackSnapshot::default(),
            window_hidden.clone(),
            window_minimized.clone(),
            explicit_quit.clone(),
        );
        assert!(!controller.is_available());

        // Hide via ToggleWindow when visible.
        let hidden_state = dispatch_tray_command(TrayCommand::ToggleWindow, &controller.shared)
            .expect("visibility changed");
        assert!(window_hidden.load(Ordering::SeqCst));
        assert!(hidden_state.window_hidden);
        assert_eq!(hidden_state.show_hide_label, "Show Resona");

        // While hidden, playback commands go directly to AudioEngineHandle without any UI update().
        engine.send(AudioCommand::Enqueue(sample_track("Track A", "Artist A")));
        engine.send(AudioCommand::Enqueue(sample_track("Track B", "Artist B")));
        dispatch_tray_command(TrayCommand::NextTrack, &controller.shared);

        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                snap_rx.changed().await.expect("watch open");
                let snap = snap_rx.borrow().clone();
                if snap.current_track.as_ref().map(|t| t.title.as_str()) == Some("Track A") {
                    break;
                }
            }
        })
        .await
        .expect("NextTrack from hidden tray should advance engine directly");

        // Show via ShowWindow (left-click / tray activate) clears both hidden and minimized flags.
        window_minimized.store(true, Ordering::SeqCst);
        let shown_state = dispatch_tray_command(TrayCommand::ShowWindow, &controller.shared)
            .expect("visibility changed");
        assert!(!window_hidden.load(Ordering::SeqCst));
        assert!(!window_minimized.load(Ordering::SeqCst));
        assert!(!shown_state.window_hidden);
        assert_eq!(shown_state.show_hide_label, "Hide Resona");

        // External single-instance wakeup (`show_and_focus_window`) restores from both hidden and minimized.
        window_hidden.store(true, Ordering::SeqCst);
        window_minimized.store(true, Ordering::SeqCst);
        controller.show_and_focus_window();
        assert!(!window_hidden.load(Ordering::SeqCst));
        assert!(!window_minimized.load(Ordering::SeqCst));

        // Quit sets explicit_quit flag cleanly.
        assert!(!explicit_quit.load(Ordering::SeqCst));
        dispatch_tray_command(TrayCommand::Quit, &controller.shared);
        assert!(explicit_quit.load(Ordering::SeqCst));

        // Disabled controller sync + shutdown are safe no-ops.
        controller.sync_from_snapshot(&snap_rx.borrow().clone());
        controller.shutdown();
        engine.send(AudioCommand::Shutdown);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn spawn_disabled_mode_and_hide_timestamp_lifecycle_are_safe() {
        let (engine, snap_rx, _evt_rx) =
            AudioEngineHandle::spawn(Handle::current(), Arc::new(DummyResolver), None)
                .expect("spawn audio engine");

        let ctx = egui::Context::default();
        let wake = WindowWakeTarget::from_raw_handle(ctx, None);
        let window_hidden = Arc::new(AtomicBool::new(false));
        let window_minimized = Arc::new(AtomicBool::new(false));
        let explicit_quit = Arc::new(AtomicBool::new(false));

        let controller = TrayController::spawn(
            &Handle::current(),
            wake,
            engine.clone(),
            &snap_rx.borrow().clone(),
            window_hidden.clone(),
            window_minimized,
            explicit_quit,
            false,
        );
        assert!(!controller.is_available());
        assert!(!controller.is_icon_visible());
        assert!(controller.elapsed_since_hide().is_none());

        let snap = snap_rx.borrow().clone();
        assert!(!controller.try_activate_for_hide(&snap));
        assert!(!window_hidden.load(Ordering::SeqCst));
        assert!(!controller.is_icon_visible());

        controller.mark_window_hidden(&snap);
        assert!(window_hidden.load(Ordering::SeqCst));
        assert!(controller.elapsed_since_hide().is_some());

        controller.mark_window_shown(&snap);
        assert!(!window_hidden.load(Ordering::SeqCst));
        assert!(!controller.is_icon_visible());
        assert!(controller.elapsed_since_hide().is_none());

        controller.shutdown();
        engine.send(AudioCommand::Shutdown);
    }

    #[test]
    fn restore_floor_matches_320x80_times_1_5x_and_catches_tiny_windows() {
        assert_eq!(MIN_RESTORE_INNER_WIDTH, 480.0);
        assert_eq!(MIN_RESTORE_INNER_HEIGHT, 120.0);

        // Collapsed / pixel-sliver / minimized-stub / NaN sizes are all flagged degenerate.
        assert!(is_degenerate_inner_size(0.0, 0.0));
        assert!(is_degenerate_inner_size(12.0, 8.0));
        assert!(is_degenerate_inner_size(64.0, 64.0));
        assert!(is_degenerate_inner_size(160.0, 28.0));
        assert!(is_degenerate_inner_size(479.0, 120.0));
        assert!(is_degenerate_inner_size(480.0, 119.0));
        assert!(is_degenerate_inner_size(f32::NAN, 700.0));

        // 480x120 and normal Resona sizes are healthy.
        assert!(!is_degenerate_inner_size(480.0, 120.0));
        assert!(!is_degenerate_inner_size(960.0, 620.0));
        assert!(!is_degenerate_inner_size(1280.0, 760.0));
    }

    #[test]
    fn safe_restore_outer_rect_rescues_win32_collapsed_and_offscreen_windows() {
        let work = WindowRectPx::from_xywh(0, 0, 1920, 1040);

        // Healthy normal window is left completely untouched.
        let healthy = WindowRectPx::from_xywh(200, 120, 1280, 760);
        assert_eq!(
            compute_safe_restore_outer_rect(healthy, (1264, 721), None, work, 1.0),
            None
        );

        // Win32 minimized-stub / tiny pixel sliver with no saved bounds restores to centered default.
        let tiny_stub = WindowRectPx::from_xywh(100, 100, 160, 28);
        let fixed_tiny =
            compute_safe_restore_outer_rect(tiny_stub, (144, 0), None, work, 1.0).expect("repair");
        assert!(fixed_tiny.width() >= 480 && fixed_tiny.height() >= 120);
        assert_eq!(fixed_tiny.width(), 1280);
        assert_eq!(fixed_tiny.height(), 760);
        assert!(fixed_tiny.left >= work.left && fixed_tiny.right <= work.right);
        assert!(fixed_tiny.top >= work.top && fixed_tiny.bottom <= work.bottom);

        // Tiny pixel sliver WITH previously saved healthy bounds restores the user's exact saved size.
        let saved = WindowRectPx::from_xywh(150, 90, 1100, 680);
        let fixed_saved = compute_safe_restore_outer_rect(
            WindowRectPx::from_xywh(150, 90, 24, 16),
            (8, 2),
            Some(saved),
            work,
            1.0,
        )
        .expect("repair to saved");
        assert_eq!(fixed_saved.width(), 1100);
        assert_eq!(fixed_saved.height(), 680);

        // Win32 iconic (-32000, -32000) off-screen coordinates are moved back onto the work area.
        let iconic = WindowRectPx::from_xywh(-32000, -32000, 160, 28);
        let fixed_iconic =
            compute_safe_restore_outer_rect(iconic, (0, 0), Some(saved), work, 1.0)
                .expect("repair iconic");
        assert_eq!(fixed_iconic, saved);

        // High-DPI (150% Windows scale) enforces scaled floor (>= 720x180 physical px).
        let tiny_hidpi = WindowRectPx::from_xywh(200, 200, 500, 140);
        let fixed_hidpi =
            compute_safe_restore_outer_rect(tiny_hidpi, (480, 100), None, work, 1.5)
                .expect("repair hidpi");
        assert!(fixed_hidpi.width() >= 720 && fixed_hidpi.height() >= 180);
        assert!(fixed_hidpi.right <= work.right && fixed_hidpi.bottom <= work.bottom);
    }

    #[test]
    fn logical_restore_size_clamps_to_monitor_and_preserves_floor() {
        let def = compute_logical_restore_size(None, Some(egui::vec2(1920.0, 1080.0)));
        assert_eq!(def, egui::vec2(1280.0, 760.0));

        let saved = compute_logical_restore_size(
            Some(egui::vec2(1024.0, 640.0)),
            Some(egui::vec2(1920.0, 1080.0)),
        );
        assert_eq!(saved, egui::vec2(1024.0, 640.0));

        // Corrupt saved size is ignored in favor of healthy default.
        let corrupt = compute_logical_restore_size(
            Some(egui::vec2(32.0, 12.0)),
            Some(egui::vec2(1920.0, 1080.0)),
        );
        assert_eq!(corrupt, egui::vec2(1280.0, 760.0));

        // Small monitor still enforces at least 480x120.
        let small = compute_logical_restore_size(None, Some(egui::vec2(640.0, 480.0)));
        assert!(small.x >= 480.0 && small.x <= 640.0);
        assert!(small.y >= 120.0 && small.y <= 480.0);
    }
}
