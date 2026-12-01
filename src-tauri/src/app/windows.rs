use crate::error::AppError;
use crate::state::{AppState, MainTab, PanelMode, PanelStateSnapshot};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

pub const PANEL_WINDOW_LABEL: &str = "panel";
pub const MAIN_WINDOW_LABEL: &str = "main";

const PANEL_LOGICAL_WIDTH: f64 = 540.0;
const PANEL_LOGICAL_HEIGHT: f64 = 490.0;
const PANEL_TOP_MARGIN_LOGICAL: f64 = 28.0;

pub const EVENT_PANEL_STATE: &str = "lexora://panel-state";
pub const EVENT_MAIN_TAB: &str = "lexora://main-tab";

#[derive(Debug, Clone, Copy)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub work_x: i32,
    pub work_y: i32,
    pub work_width: i32,
    pub work_height: i32,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MainTabEvent {
    tab: MainTab,
}

/// Finds the monitor rectangle containing the physical cursor position.
pub fn find_monitor_index_for_cursor(
    monitors: &[MonitorRect],
    cursor_x: f64,
    cursor_y: f64,
) -> Option<usize> {
    monitors.iter().position(|m| {
        let left = f64::from(m.x);
        let top = f64::from(m.y);
        let right = left + f64::from(m.width);
        let bottom = top + f64::from(m.height);
        cursor_x >= left && cursor_x < right && cursor_y >= top && cursor_y < bottom
    })
}

/// Computes the physical top-left coordinate placing the panel near the top-centre of a work area.
pub fn compute_top_centre_position(
    work_x: i32,
    work_y: i32,
    work_width: i32,
    work_height: i32,
    panel_width: i32,
    panel_height: i32,
    top_margin: i32,
) -> (i32, i32) {
    let max_x = work_x + (work_width - panel_width).max(0);
    let max_y = work_y + (work_height - panel_height).max(0);

    let centered_x = work_x + (work_width - panel_width) / 2;
    let target_y = work_y + top_margin.max(0);

    (
        centered_x.clamp(work_x, max_x),
        target_y.clamp(work_y, max_y),
    )
}

/// Applies subtle Windows 11 Mica backdrop to the main utility window if supported.
pub fn apply_main_window_vibrancy(window: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        let _ = window_vibrancy::apply_mica(window, None);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

fn position_panel_on_cursor_monitor(
    app: &AppHandle,
    panel: &WebviewWindow,
) -> Result<(), AppError> {
    let monitors = panel
        .available_monitors()
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    let rects: Vec<MonitorRect> = monitors
        .iter()
        .map(|m| {
            let pos = m.position();
            let size = m.size();
            let work = m.work_area();
            MonitorRect {
                x: pos.x,
                y: pos.y,
                width: size.width as i32,
                height: size.height as i32,
                work_x: work.position.x,
                work_y: work.position.y,
                work_width: work.size.width as i32,
                work_height: work.size.height as i32,
                scale_factor: m.scale_factor(),
            }
        })
        .collect();

    if rects.is_empty() {
        return Ok(());
    }

    let cursor_idx = app
        .cursor_position()
        .ok()
        .and_then(|pos| find_monitor_index_for_cursor(&rects, pos.x, pos.y));

    let chosen = if let Some(idx) = cursor_idx {
        rects[idx]
    } else if let Ok(Some(primary)) = panel.primary_monitor() {
        let pos = primary.position();
        let size = primary.size();
        let work = primary.work_area();
        MonitorRect {
            x: pos.x,
            y: pos.y,
            width: size.width as i32,
            height: size.height as i32,
            work_x: work.position.x,
            work_y: work.position.y,
            work_width: work.size.width as i32,
            work_height: work.size.height as i32,
            scale_factor: primary.scale_factor(),
        }
    } else {
        rects[0]
    };

    let scale = if chosen.scale_factor > 0.0 {
        chosen.scale_factor
    } else {
        1.0
    };

    let panel_w = (PANEL_LOGICAL_WIDTH * scale).round() as i32;
    let panel_h = (PANEL_LOGICAL_HEIGHT * scale).round() as i32;
    let top_margin = (PANEL_TOP_MARGIN_LOGICAL * scale).round() as i32;

    let (x, y) = compute_top_centre_position(
        chosen.work_x,
        chosen.work_y,
        chosen.work_width,
        chosen.work_height,
        panel_w,
        panel_h,
        top_margin,
    );

    panel
        .set_size(PhysicalSize::new(panel_w as u32, panel_h as u32))
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    panel
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    Ok(())
}

/// Emits the current floating panel snapshot to the panel webview.
pub fn emit_panel_state(app: &AppHandle) -> Result<PanelStateSnapshot, AppError> {
    let state = app.state::<AppState>();
    let mode = *state.panel_mode.lock().map_err(|_| AppError::StateLock)?;
    let hold_active = *state.hold_active.lock().map_err(|_| AppError::StateLock)?;
    let active_voice_mode = *state
        .active_voice_mode
        .lock()
        .map_err(|_| AppError::StateLock)?;

    let snapshot = PanelStateSnapshot {
        mode,
        hold_active,
        active_voice_mode,
    };

    let _ = app.emit_to(PANEL_WINDOW_LABEL, EVENT_PANEL_STATE, &snapshot);
    Ok(snapshot)
}

/// Shows the floating panel in the requested mode on the active cursor monitor.
pub fn show_panel(app: &AppHandle, mode: PanelMode) -> Result<(), AppError> {
    {
        let state = app.state::<AppState>();
        let mut current_mode = state.panel_mode.lock().map_err(|_| AppError::StateLock)?;
        *current_mode = mode;
    }

    let panel = app
        .get_webview_window(PANEL_WINDOW_LABEL)
        .ok_or_else(|| AppError::WindowNotFound(PANEL_WINDOW_LABEL.to_string()))?;

    let was_visible = panel.is_visible().unwrap_or(false);
    if !was_visible {
        position_panel_on_cursor_monitor(app, &panel)?;
        panel
            .show()
            .map_err(|e| AppError::WindowOperation(e.to_string()))?;
    }

    panel
        .set_focus()
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    emit_panel_state(app)?;
    Ok(())
}

/// Hides the floating panel and resets any active hold-to-talk state.
pub fn hide_panel(app: &AppHandle) -> Result<(), AppError> {
    {
        let state = app.state::<AppState>();
        if let Ok(mut hold) = state.hold_active.lock() {
            *hold = false;
        };
        if let Ok(mut voice_mode) = state.active_voice_mode.lock() {
            *voice_mode = None;
        };
    }

    let panel = app
        .get_webview_window(PANEL_WINDOW_LABEL)
        .ok_or_else(|| AppError::WindowNotFound(PANEL_WINDOW_LABEL.to_string()))?;

    panel
        .hide()
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    emit_panel_state(app)?;
    Ok(())
}

/// Opens (or focuses) the main utility window at a specific tab.
pub fn show_main_window(app: &AppHandle, tab: MainTab) -> Result<(), AppError> {
    {
        let state = app.state::<AppState>();
        let mut current_tab = state.main_tab.lock().map_err(|_| AppError::StateLock)?;
        *current_tab = tab;
    }

    let main = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| AppError::WindowNotFound(MAIN_WINDOW_LABEL.to_string()))?;

    let _ = main.unminimize();
    main.show()
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;
    main.set_focus()
        .map_err(|e| AppError::WindowOperation(e.to_string()))?;

    let _ = app.emit_to(MAIN_WINDOW_LABEL, EVENT_MAIN_TAB, MainTabEvent { tab });
    Ok(())
}

/// Handles second-instance launches: focuses the main window if open, otherwise opens Lookup.
pub fn focus_on_second_instance(app: &AppHandle) {
    if let Some(main) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if main.is_visible().unwrap_or(false) {
            let _ = main.unminimize();
            let _ = main.set_focus();
            return;
        }
    }

    let _ = show_panel(app, PanelMode::Lookup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centres_panel_near_top_of_primary_work_area() {
        let (x, y) = compute_top_centre_position(0, 0, 1920, 1032, 480, 340, 28);
        assert_eq!(x, 720);
        assert_eq!(y, 28);
    }

    #[test]
    fn centres_panel_on_secondary_negative_coordinate_monitor() {
        let (x, y) = compute_top_centre_position(-1920, 40, 1920, 1040, 480, 340, 28);
        assert_eq!(x, -1200);
        assert_eq!(y, 68);
    }

    #[test]
    fn clamps_panel_within_small_work_area() {
        let (x, y) = compute_top_centre_position(100, 50, 400, 300, 480, 340, 28);
        assert_eq!(x, 100);
        assert_eq!(y, 50);
    }

    #[test]
    fn selects_monitor_containing_cursor() {
        let monitors = vec![
            MonitorRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                work_x: 0,
                work_y: 0,
                work_width: 1920,
                work_height: 1032,
                scale_factor: 1.25,
            },
            MonitorRect {
                x: 1920,
                y: 0,
                width: 2560,
                height: 1440,
                work_x: 1920,
                work_y: 0,
                work_width: 2560,
                work_height: 1392,
                scale_factor: 1.0,
            },
        ];

        assert_eq!(find_monitor_index_for_cursor(&monitors, 500.0, 300.0), Some(0));
        assert_eq!(
            find_monitor_index_for_cursor(&monitors, 2400.0, 900.0),
            Some(1)
        );
        assert_eq!(find_monitor_index_for_cursor(&monitors, -10.0, 100.0), None);
    }
}
