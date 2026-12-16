//! Shared cross-platform frameless window shell foundation: canonical layout metrics,
//! platform `TitlebarOptions` & `WindowBackgroundAppearance` selection, Linux CSD drag/zoom
//! dispatch, Win32 `COLORREF` conversion, and safe compositor-verified Gaussian backdrop blur
//! detection (macOS AppKit, Win11 DirectComposition, Linux Wayland `org_kde_kwin_blur_manager`,
//! and GNOME `blur-my-shell@aunetx`).

#[cfg(any(unix, test))]
use std::path::PathBuf;

use gpui::{
    Decorations, MouseDownEvent, SharedString, TitlebarOptions, Window, WindowBackgroundAppearance,
    point, px,
};

use crate::color::Color;

pub const WINDOW_CORNER_RADIUS: f32 = 14.0;
pub const UNIFIED_HEADER_HEIGHT: f32 = 44.0;
pub const SIDEBAR_WIDTH: f32 = 208.0;
pub const SLIM_RAIL_WIDTH: f32 = 80.0;
pub const CONTENT_MAX_WIDTH: f32 = 1040.0;
pub const WIDE_LAYOUT_BREAKPOINT: f32 = 860.0;

/// Standard macOS traffic-light origin `(x, y)` inside `44px` headers (`15 + 14/2 = 22px` optical center).
pub const MACOS_TRAFFIC_LIGHT_POS: (f32, f32) = (16.0, 15.0);
/// macOS traffic-light origin centered inside `80px` slim icon rails (`13 + 54 + 13 = 80px`).
pub const MACOS_SLIM_TRAFFIC_LIGHT_POS: (f32, f32) = (13.0, 15.0);
/// Horizontal inset (`px`) reserving clear breathing room to the right of macOS traffic lights.
pub const MACOS_TRAFFIC_LIGHT_CLEARANCE_X: f32 = 82.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowBlurEnvOverride {
    ForceEnable,
    ForceDisable,
}

#[inline]
pub fn parse_window_blur_env_override(raw: Option<&str>) -> Option<WindowBlurEnvOverride> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
        None
    } else if matches!(trimmed, "1")
        || trimmed.eq_ignore_ascii_case("true")
        || trimmed.eq_ignore_ascii_case("yes")
        || trimmed.eq_ignore_ascii_case("on")
        || trimmed.eq_ignore_ascii_case("force")
    {
        Some(WindowBlurEnvOverride::ForceEnable)
    } else if matches!(trimmed, "0")
        || trimmed.eq_ignore_ascii_case("false")
        || trimmed.eq_ignore_ascii_case("no")
        || trimmed.eq_ignore_ascii_case("off")
    {
        Some(WindowBlurEnvOverride::ForceDisable)
    } else {
        None
    }
}

#[inline]
pub fn windows_direct_composition_disabled() -> bool {
    cfg!(target_os = "windows")
        && std::env::var_os("GPUI_DISABLE_DIRECT_COMPOSITION")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// Probes whether the active OS compositor genuinely supports real-time window backdrop blur
/// for `app_id`, honoring `app_env_var` (if provided) and `PERCH_WINDOW_BLUR` overrides.
pub fn detect_compositor_window_blur_support(app_id: &str, app_env_var: Option<&str>) -> bool {
    let env_val = app_env_var
        .and_then(|k| std::env::var(k).ok())
        .or_else(|| std::env::var("PERCH_WINDOW_BLUR").ok());
    if let Some(ov) = parse_window_blur_env_override(env_val.as_deref()) {
        return ov == WindowBlurEnvOverride::ForceEnable;
    }

    #[cfg(target_os = "macos")]
    {
        let _ = app_id;
        true
    }
    #[cfg(target_os = "windows")]
    {
        let _ = app_id;
        !windows_direct_composition_disabled()
    }
    #[cfg(target_os = "linux")]
    {
        detect_linux_compositor_window_blur_support(app_id)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = app_id;
        false
    }
}

/// Window controls visibility rule:
/// - **macOS**: uses genuine native AppKit traffic lights (`false`)
/// - **Windows**: unified custom Minimize / Maximize-Restore / Close controls (`true`)
/// - **Linux**: unified custom controls when client-side decorations (`Decorations::Client`) are active
#[inline]
pub fn should_show_custom_window_controls(
    is_macos: bool,
    is_windows: bool,
    decorations: Decorations,
) -> bool {
    if is_macos {
        false
    } else if is_windows {
        true
    } else {
        matches!(decorations, Decorations::Client { .. })
    }
}

#[inline]
pub fn uses_custom_window_controls(window: &Window) -> bool {
    should_show_custom_window_controls(
        cfg!(target_os = "macos"),
        cfg!(target_os = "windows"),
        window.window_decorations(),
    )
}

/// macOS traffic lights float inside the top-left of the full-size content view when windowed/zoomed,
/// and relocate to the reveal-on-hover menu bar in native fullscreen.
#[inline]
pub fn macos_traffic_light_inset_active(is_macos: bool, is_fullscreen: bool) -> bool {
    is_macos && !is_fullscreen
}

/// Converts a `perch_ui::Color` (`0xRRGGBB`) into a Win32 `COLORREF` (`0x00BBGGRR`).
#[inline]
pub fn color_to_win32_colorref(c: Color) -> u32 {
    let hex = c.to_hex();
    let r = (hex >> 16) & 0xff;
    let g = (hex >> 8) & 0xff;
    let b = hex & 0xff;
    (b << 16) | (g << 8) | r
}

/// Builds Perch Suite `TitlebarOptions` with `appears_transparent: true` and optional macOS
/// native traffic-light placement.
pub fn platform_titlebar_options(
    title: impl Into<SharedString>,
    is_macos: bool,
    traffic_light_pos: (f32, f32),
) -> TitlebarOptions {
    TitlebarOptions {
        title: Some(title.into()),
        appears_transparent: true,
        traffic_light_position: is_macos
            .then(|| point(px(traffic_light_pos.0), px(traffic_light_pos.1))),
    }
}

/// Selects the safe GPUI `WindowBackgroundAppearance`:
/// - `Blurred` only when `blur_enabled` has been verified
/// - `Transparent` on Linux CSD so `14px` outer rounded corners clip cleanly around `1.0` opaque inner surfaces
/// - `Opaque` on Windows/macOS when blur is disabled
#[inline]
pub fn platform_window_background(
    is_linux: bool,
    blur_enabled: bool,
) -> WindowBackgroundAppearance {
    if blur_enabled {
        WindowBackgroundAppearance::Blurred
    } else if is_linux {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

/// Safe cross-platform mouse-down handler for custom header drag regions (Linux CSD move/zoom and
/// macOS double-click zoom).
pub fn handle_csd_titlebar_mouse_down(ev: &MouseDownEvent, window: &mut Window) {
    #[cfg(target_os = "linux")]
    if matches!(window.window_decorations(), Decorations::Client { .. }) {
        if ev.click_count >= 2 {
            window.zoom_window();
        } else {
            window.start_window_move();
        }
    }

    #[cfg(target_os = "macos")]
    if ev.click_count >= 2 {
        window.titlebar_double_click();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = (ev, window);
}

#[cfg(any(unix, test))]
fn resolve_wayland_socket_path(
    wayland_display: Option<&std::ffi::OsStr>,
    xdg_runtime_dir: Option<&std::ffi::OsStr>,
    xdg_session_type: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let display = if let Some(d) = wayland_display.filter(|v| !v.is_empty()) {
        std::path::Path::new(d)
    } else if xdg_session_type.is_some_and(|s| s.eq_ignore_ascii_case("wayland")) {
        std::path::Path::new("wayland-0")
    } else {
        return None;
    };

    if display.is_absolute() {
        Some(display.to_path_buf())
    } else {
        let runtime_dir = xdg_runtime_dir.filter(|v| !v.is_empty())?;
        Some(std::path::Path::new(runtime_dir).join(display))
    }
}

#[cfg(any(unix, test))]
fn parse_wayland_registry_global_interface(payload: &[u8]) -> Option<&str> {
    if payload.len() < 12 {
        return None;
    }
    let str_len = u32::from_ne_bytes(payload[4..8].try_into().ok()?) as usize;
    if str_len == 0 {
        return None;
    }
    let padded_len = (str_len.checked_add(3)?) & !3;
    if 8usize.checked_add(padded_len)?.checked_add(4)? > payload.len() {
        return None;
    }
    let raw = &payload[8..8 + str_len];
    let trimmed = raw.strip_suffix(&[0]).unwrap_or(raw);
    std::str::from_utf8(trimmed).ok()
}

/// Performs a lightweight 24-byte Wayland `wl_display.get_registry` + `wl_display.sync` wire
/// probe to verify whether the active Wayland compositor advertises `target_interface`
/// (e.g. `org_kde_kwin_blur_manager`).
#[cfg(all(unix, any(target_os = "linux", test)))]
fn wayland_socket_advertises_global(socket_path: &std::path::Path, target_interface: &str) -> bool {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    let Ok(mut stream) = UnixStream::connect(socket_path) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(150)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(150)));

    let words: [u32; 6] = [1, (12 << 16) | 1, 2, 1, 12 << 16, 3];
    let mut req = [0u8; 24];
    for (idx, word) in words.into_iter().enumerate() {
        req[idx * 4..(idx + 1) * 4].copy_from_slice(&word.to_ne_bytes());
    }
    if stream.write_all(&req).is_err() {
        return false;
    }

    let deadline = Instant::now() + Duration::from_millis(250);
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut parsed_msgs = 0usize;

    while Instant::now() < deadline && parsed_msgs < 1024 {
        let Ok(n) = stream.read(&mut chunk) else {
            return false;
        };
        if n == 0 {
            return false;
        }
        buf.extend_from_slice(&chunk[..n]);

        let mut offset = 0usize;
        while buf.len().saturating_sub(offset) >= 8 {
            let Ok(w0) = buf[offset..offset + 4].try_into() else {
                return false;
            };
            let Ok(w1) = buf[offset + 4..offset + 8].try_into() else {
                return false;
            };
            let sender = u32::from_ne_bytes(w0);
            let size_op = u32::from_ne_bytes(w1);
            let msg_len = (size_op >> 16) as usize;
            let opcode = (size_op & 0xFFFF) as u16;
            if !(8..=16_384).contains(&msg_len) || !msg_len.is_multiple_of(4) {
                return false;
            }
            if buf.len() - offset < msg_len {
                break;
            }
            let payload = &buf[offset + 8..offset + msg_len];
            offset += msg_len;
            parsed_msgs += 1;

            if sender == 2
                && opcode == 0
                && parse_wayland_registry_global_interface(payload) == Some(target_interface)
            {
                return true;
            }
            if (sender == 3 && opcode == 0) || (sender == 1 && opcode == 0) {
                return false;
            }
        }
        if offset > 0 {
            buf.drain(..offset);
        }
    }
    false
}

#[cfg(any(target_os = "linux", test))]
fn gnome_extension_info_is_active(gdbus_stdout: &str) -> bool {
    let has_active_state = gdbus_stdout.contains("'state': <1.0>")
        || gdbus_stdout.contains("'state': <1>")
        || gdbus_stdout.contains("'state': <uint32 1>");
    has_active_state && !gdbus_stdout.contains("'enabled': <false>")
}

#[cfg(any(target_os = "linux", test))]
fn parse_gvariant_quoted_strings(raw_list: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut chars = raw_list.chars();
    while let Some(ch) = chars.next() {
        if ch == '\'' || ch == '"' {
            let quote = ch;
            let mut val = String::new();
            while let Some(next) = chars.next() {
                if next == '\\' {
                    if let Some(escaped) = chars.next() {
                        val.push(escaped);
                    }
                } else if next == quote {
                    break;
                } else {
                    val.push(next);
                }
            }
            items.push(val);
        }
    }
    items
}

#[cfg(any(target_os = "linux", test))]
fn gnome_blur_my_shell_covers_app_id(applications_dconf: &str, app_id: &str) -> bool {
    let mut blur_enabled = false;
    let mut enable_all = false;
    let mut whitelisted = false;
    let mut blacklisted = false;

    for raw_line in applications_dconf.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('[') || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "blur" => blur_enabled = val == "true",
            "enable-all" => enable_all = val == "true",
            "whitelist" => {
                whitelisted = parse_gvariant_quoted_strings(val)
                    .iter()
                    .any(|item| item.eq_ignore_ascii_case(app_id));
            }
            "blacklist" => {
                blacklisted = parse_gvariant_quoted_strings(val)
                    .iter()
                    .any(|item| item.eq_ignore_ascii_case(app_id));
            }
            _ => {}
        }
    }

    blur_enabled
        && if enable_all {
            !blacklisted
        } else {
            whitelisted
        }
}

#[cfg(target_os = "linux")]
fn gnome_extension_installed_on_disk(uuid: &str) -> bool {
    let rel = format!("gnome-shell/extensions/{uuid}/metadata.json");
    if let Some(data_home) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        if std::path::Path::new(&data_home).join(&rel).is_file() {
            return true;
        }
    } else if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty())
        && std::path::Path::new(&home)
            .join(".local/share")
            .join(&rel)
            .is_file()
    {
        return true;
    }

    let data_dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    data_dirs
        .split(':')
        .filter(|dir| !dir.trim().is_empty())
        .any(|dir| std::path::Path::new(dir.trim()).join(&rel).is_file())
}

#[cfg(target_os = "linux")]
fn probe_gnome_blur_my_shell_for_app(app_id: &str) -> bool {
    let is_gnome = std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .is_some_and(|d| d.to_ascii_lowercase().contains("gnome"));
    if !is_gnome || !gnome_extension_installed_on_disk("blur-my-shell@aunetx") {
        return false;
    }

    let Ok(ext_info) = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.gnome.Shell.Extensions",
            "--object-path",
            "/org/gnome/Shell/Extensions",
            "--method",
            "org.gnome.Shell.Extensions.GetExtensionInfo",
            "blur-my-shell@aunetx",
        ])
        .output()
    else {
        return false;
    };
    if !ext_info.status.success()
        || !gnome_extension_info_is_active(&String::from_utf8_lossy(&ext_info.stdout))
    {
        return false;
    }

    let Ok(dconf_out) = std::process::Command::new("dconf")
        .args([
            "dump",
            "/org/gnome/shell/extensions/blur-my-shell/applications/",
        ])
        .output()
    else {
        return false;
    };
    if !dconf_out.status.success() {
        return false;
    }
    gnome_blur_my_shell_covers_app_id(&String::from_utf8_lossy(&dconf_out.stdout), app_id)
}

#[cfg(target_os = "linux")]
fn detect_linux_compositor_window_blur_support(app_id: &str) -> bool {
    if let Some(socket_path) = resolve_wayland_socket_path(
        std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        std::env::var_os("XDG_RUNTIME_DIR").as_deref(),
        std::env::var_os("XDG_SESSION_TYPE").as_deref(),
    ) && wayland_socket_advertises_global(&socket_path, "org_kde_kwin_blur_manager")
    {
        return true;
    }

    probe_gnome_blur_my_shell_for_app(app_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Tiling;

    #[test]
    fn blur_env_overrides_and_chrome_policies_behave_deterministically() {
        assert_eq!(
            parse_window_blur_env_override(Some("force")),
            Some(WindowBlurEnvOverride::ForceEnable)
        );
        assert_eq!(
            parse_window_blur_env_override(Some("0")),
            Some(WindowBlurEnvOverride::ForceDisable)
        );
        assert_eq!(parse_window_blur_env_override(Some("auto")), None);

        let csd = Decorations::Client {
            tiling: Tiling::default(),
        };
        assert!(!should_show_custom_window_controls(true, false, csd));
        assert!(should_show_custom_window_controls(false, true, Decorations::Server));
        assert!(should_show_custom_window_controls(false, false, csd));
        assert!(!should_show_custom_window_controls(
            false,
            false,
            Decorations::Server
        ));
        assert!(macos_traffic_light_inset_active(true, false));
        assert!(!macos_traffic_light_inset_active(true, true));
        assert_eq!(color_to_win32_colorref(Color::hex(0xB396FF)), 0x00FF96B3);
    }

    #[test]
    fn gnome_dconf_and_wayland_helpers_parse_cleanly() {
        let dconf = "
[/]
blur=true
enable-all=false
whitelist=['io.waldo.mcp', 'dev.preen.desktop']
";
        assert!(gnome_blur_my_shell_covers_app_id(dconf, "dev.preen.desktop"));
        assert!(!gnome_blur_my_shell_covers_app_id(dconf, "other.app"));
        assert!(gnome_extension_info_is_active("({'state': <1.0>, 'enabled': <true>},)"));
        assert!(!gnome_extension_info_is_active("({'state': <2.0>},)"));

        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            let p = resolve_wayland_socket_path(
                Some(OsStr::new("wayland-1")),
                Some(OsStr::new("/run/user/1000")),
                None,
            );
            assert_eq!(p, Some(PathBuf::from("/run/user/1000/wayland-1")));
        }
    }
}
