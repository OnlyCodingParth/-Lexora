use crate::app::windows::{emit_panel_state, show_panel};
use crate::state::{AppState, PanelMode, ShortcutRegistrationStatus};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub const SHORTCUT_LOOKUP: &str = "Ctrl+Alt+D";
pub const SHORTCUT_MR_TO_EN: &str = "Ctrl+Alt+M";
pub const SHORTCUT_EN_TO_MR: &str = "Ctrl+Alt+E";

struct ShortcutDef {
    id: &'static str,
    accelerator: &'static str,
    action: &'static str,
    mode: PanelMode,
    is_voice: bool,
    vk_code: u32,
}

const SHORTCUT_DEFS: [ShortcutDef; 3] = [
    ShortcutDef {
        id: "lookup",
        accelerator: SHORTCUT_LOOKUP,
        action: "English word lookup",
        mode: PanelMode::Lookup,
        is_voice: false,
        vk_code: 0x44, // 'D'
    },
    ShortcutDef {
        id: "mr_to_en",
        accelerator: SHORTCUT_MR_TO_EN,
        action: "Marathi speech -> English",
        mode: PanelMode::MarathiToEnglish,
        is_voice: true,
        vk_code: 0x4D, // 'M'
    },
    ShortcutDef {
        id: "en_to_mr",
        accelerator: SHORTCUT_EN_TO_MR,
        action: "English speech -> Marathi",
        mode: PanelMode::EnglishToMarathi,
        is_voice: true,
        vk_code: 0x45, // 'E'
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VoiceTransition {
    next_hold: bool,
    next_active_mode: Option<PanelMode>,
    should_show_panel: bool,
}

fn compute_voice_transition(
    current_hold: bool,
    current_mode: Option<PanelMode>,
    incoming_mode: PanelMode,
    incoming_state: ShortcutState,
) -> Option<VoiceTransition> {
    match incoming_state {
        ShortcutState::Pressed => {
            if current_hold && current_mode == Some(incoming_mode) {
                None
            } else {
                Some(VoiceTransition {
                    next_hold: true,
                    next_active_mode: Some(incoming_mode),
                    should_show_panel: true,
                })
            }
        }
        ShortcutState::Released => {
            if current_mode == Some(incoming_mode) {
                Some(VoiceTransition {
                    next_hold: false,
                    next_active_mode: None,
                    should_show_panel: false,
                })
            } else {
                None
            }
        }
    }
}

pub fn register_shortcuts(app: &AppHandle) {
    let mut statuses = Vec::with_capacity(SHORTCUT_DEFS.len());
    let mut fallback_indices: Vec<usize> = Vec::new();
    let mut fallback_specs: Vec<windows_fallback::FallbackSpec> = Vec::new();

    for def in SHORTCUT_DEFS {
        let parsed: Result<Shortcut, _> = def.accelerator.parse();
        let status = match parsed {
            Ok(shortcut) => {
                let mode = def.mode;
                let is_voice = def.is_voice;
                match app.global_shortcut().on_shortcut(shortcut, move |app, _shortcut, event| {
                    handle_shortcut_event(app, mode, is_voice, event.state);
                }) {
                    Ok(()) => ShortcutRegistrationStatus {
                        id: def.id,
                        accelerator: def.accelerator,
                        action: def.action,
                        registered: true,
                        fallback_active: false,
                        error: None,
                    },
                    Err(err) => {
                        let err_msg = err.to_string();
                        let is_conflict = err_msg.to_lowercase().contains("already registered");
                        if is_conflict && cfg!(target_os = "windows") {
                            let idx = statuses.len();
                            fallback_indices.push(idx);
                            fallback_specs.push(windows_fallback::FallbackSpec {
                                vk_code: def.vk_code,
                                mode: def.mode,
                                is_voice: def.is_voice,
                            });
                        }
                        ShortcutRegistrationStatus {
                            id: def.id,
                            accelerator: def.accelerator,
                            action: def.action,
                            registered: false,
                            fallback_active: false,
                            error: Some(err_msg),
                        }
                    }
                }
            }
            Err(err) => ShortcutRegistrationStatus {
                id: def.id,
                accelerator: def.accelerator,
                action: def.action,
                registered: false,
                fallback_active: false,
                error: Some(format!("Invalid shortcut syntax: {err}")),
            },
        };
        statuses.push(status);
    }

    if !fallback_specs.is_empty() {
        match windows_fallback::install_fallback_hook(app.clone(), fallback_specs) {
            Ok(()) => {
                for idx in fallback_indices {
                    if let Some(item) = statuses.get_mut(idx) {
                        item.registered = true;
                        item.fallback_active = true;
                        item.error = Some(
                            "Another Windows app already registered this shortcut; Lexora fallback listener is active."
                                .to_string(),
                        );
                    }
                }
            }
            Err(hook_err) => {
                for idx in fallback_indices {
                    if let Some(item) = statuses.get_mut(idx) {
                        let base = item.error.clone().unwrap_or_default();
                        item.error = Some(format!("{base} (Fallback listener failed: {hook_err})"));
                    }
                }
            }
        }
    }

    if let Ok(mut stored) = app.state::<AppState>().shortcut_statuses.lock() {
        *stored = statuses;
    }
}

pub fn shutdown_shortcuts() {
    windows_fallback::shutdown_fallback_hook();
}

pub(crate) fn handle_shortcut_event(
    app: &AppHandle,
    mode: PanelMode,
    is_voice: bool,
    shortcut_state: ShortcutState,
) {
    let state = app.state::<AppState>();

    if !is_voice {
        if shortcut_state == ShortcutState::Pressed {
            if let Ok(mut hold) = state.hold_active.lock() {
                *hold = false;
            };
            if let Ok(mut active_mode) = state.active_voice_mode.lock() {
                *active_mode = None;
            };
            let _ = show_panel(app, mode);
        }
        return;
    }

    let transition = {
        let mut hold = match state.hold_active.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        let mut active_mode = match state.active_voice_mode.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let next = compute_voice_transition(*hold, *active_mode, mode, shortcut_state);
        if let Some(t) = next {
            *hold = t.next_hold;
            *active_mode = t.next_active_mode;
        }
        next
    };

    if let Some(t) = transition {
        if t.should_show_panel {
            let _ = show_panel(app, mode);
        } else {
            let _ = emit_panel_state(app);
        }
    }
}

#[allow(dead_code)]
fn matches_ctrl_alt_shortcut(
    vk_code: u32,
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    target_vk: u32,
) -> bool {
    vk_code == target_vk && ctrl && alt && !shift && !win
}

#[allow(dead_code)]
fn is_release_for_ctrl_alt_key(vk_code: u32, target_vk: u32) -> bool {
    vk_code == target_vk
        || matches!(
            vk_code,
            0x11 | 0xA2 | 0xA3 | // VK_CONTROL, VK_LCONTROL, VK_RCONTROL
            0x12 | 0xA4 | 0xA5   // VK_MENU, VK_LMENU, VK_RMENU
        )
}

#[cfg(target_os = "windows")]
mod windows_fallback {
    use super::{
        handle_shortcut_event, is_release_for_ctrl_alt_key, matches_ctrl_alt_shortcut,
    };
    use crate::state::PanelMode;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{mpsc, OnceLock};
    use tauri::AppHandle;
    use tauri_plugin_global_shortcut::ShortcutState;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LWIN, VK_MENU, VK_RCONTROL,
        VK_RMENU, VK_RWIN, VK_SHIFT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
        TranslateMessage, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL,
        WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    pub struct FallbackSpec {
        pub vk_code: u32,
        pub mode: PanelMode,
        pub is_voice: bool,
    }

    struct FallbackEntry {
        vk_code: u32,
        mode: PanelMode,
        is_voice: bool,
        pressed: AtomicBool,
    }

    struct FallbackEvent {
        mode: PanelMode,
        is_voice: bool,
        state: ShortcutState,
    }

    struct HookContext {
        entries: Vec<FallbackEntry>,
        tx: mpsc::Sender<FallbackEvent>,
    }

    static HOOK_CONTEXT: OnceLock<HookContext> = OnceLock::new();
    static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);

    fn is_async_down(vk: u16) -> bool {
        (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
    }

    unsafe extern "system" fn ll_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code == HC_ACTION as i32 && lparam != 0 {
            if let Some(ctx) = HOOK_CONTEXT.get() {
                let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
                let msg = wparam as u32;

                if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                    let ctrl = is_async_down(VK_CONTROL)
                        || is_async_down(VK_LCONTROL)
                        || is_async_down(VK_RCONTROL);
                    let alt = is_async_down(VK_MENU)
                        || is_async_down(VK_LMENU)
                        || is_async_down(VK_RMENU);
                    let shift = is_async_down(VK_SHIFT);
                    let win = is_async_down(VK_LWIN) || is_async_down(VK_RWIN);

                    for entry in &ctx.entries {
                        if matches_ctrl_alt_shortcut(
                            kb.vkCode,
                            ctrl,
                            alt,
                            shift,
                            win,
                            entry.vk_code,
                        ) {
                            if !entry.pressed.swap(true, Ordering::SeqCst) {
                                let _ = ctx.tx.send(FallbackEvent {
                                    mode: entry.mode,
                                    is_voice: entry.is_voice,
                                    state: ShortcutState::Pressed,
                                });
                            }
                            return 1;
                        }
                    }
                } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                    for entry in &ctx.entries {
                        if entry.pressed.load(Ordering::SeqCst)
                            && is_release_for_ctrl_alt_key(kb.vkCode, entry.vk_code)
                            && entry.pressed.swap(false, Ordering::SeqCst)
                        {
                            let _ = ctx.tx.send(FallbackEvent {
                                mode: entry.mode,
                                is_voice: entry.is_voice,
                                state: ShortcutState::Released,
                            });
                        }
                    }
                }
            }
        }

        unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
    }

    pub fn install_fallback_hook(
        app: AppHandle,
        specs: Vec<FallbackSpec>,
    ) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<FallbackEvent>();
        let entries = specs
            .into_iter()
            .map(|s| FallbackEntry {
                vk_code: s.vk_code,
                mode: s.mode,
                is_voice: s.is_voice,
                pressed: AtomicBool::new(false),
            })
            .collect();

        if HOOK_CONTEXT.set(HookContext { entries, tx }).is_err() {
            return Err("Fallback hook context already initialized".to_string());
        }

        // Dispatch events off the low-level keyboard hook thread onto Tauri's main thread.
        std::thread::Builder::new()
            .name("lexora-hotkey-dispatch".to_string())
            .spawn(move || {
                while let Ok(evt) = rx.recv() {
                    let app_for_closure = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        handle_shortcut_event(
                            &app_for_closure,
                            evt.mode,
                            evt.is_voice,
                            evt.state,
                        );
                    });
                }
            })
            .map_err(|e| format!("Failed to spawn dispatcher thread: {e}"))?;

        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        std::thread::Builder::new()
            .name("lexora-hotkey-fallback".to_string())
            .spawn(move || unsafe {
                let tid = GetCurrentThreadId();
                HOOK_THREAD_ID.store(tid, Ordering::SeqCst);

                let hook = SetWindowsHookExW(
                    WH_KEYBOARD_LL,
                    Some(ll_keyboard_proc),
                    ptr::null_mut(),
                    0,
                );
                if hook.is_null() {
                    let err = std::io::Error::last_os_error();
                    let _ = ready_tx.send(Err(err.to_string()));
                    return;
                }

                let _ = ready_tx.send(Ok(()));

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                let _ = UnhookWindowsHookEx(hook);
                HOOK_THREAD_ID.store(0, Ordering::SeqCst);
            })
            .map_err(|e| format!("Failed to spawn keyboard hook thread: {e}"))?;

        ready_rx
            .recv()
            .map_err(|_| "Keyboard hook initialization channel closed".to_string())?
    }

    pub fn shutdown_fallback_hook() {
        let tid = HOOK_THREAD_ID.load(Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod windows_fallback {
    use crate::state::PanelMode;
    use tauri::AppHandle;

    pub struct FallbackSpec {
        pub vk_code: u32,
        pub mode: PanelMode,
        pub is_voice: bool,
    }

    pub fn install_fallback_hook(
        _app: AppHandle,
        _specs: Vec<FallbackSpec>,
    ) -> Result<(), String> {
        Err("Fallback hook is only supported on Windows".to_string())
    }

    pub fn shutdown_fallback_hook() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_transition_debounces_repeat_press_of_same_mode() {
        let first = compute_voice_transition(
            false,
            None,
            PanelMode::MarathiToEnglish,
            ShortcutState::Pressed,
        );
        assert_eq!(
            first,
            Some(VoiceTransition {
                next_hold: true,
                next_active_mode: Some(PanelMode::MarathiToEnglish),
                should_show_panel: true,
            })
        );

        let repeat = compute_voice_transition(
            true,
            Some(PanelMode::MarathiToEnglish),
            PanelMode::MarathiToEnglish,
            ShortcutState::Pressed,
        );
        assert_eq!(repeat, None);
    }

    #[test]
    fn voice_transition_allows_switching_to_different_voice_mode_while_held() {
        let switched = compute_voice_transition(
            true,
            Some(PanelMode::EnglishToMarathi),
            PanelMode::MarathiToEnglish,
            ShortcutState::Pressed,
        );
        assert_eq!(
            switched,
            Some(VoiceTransition {
                next_hold: true,
                next_active_mode: Some(PanelMode::MarathiToEnglish),
                should_show_panel: true,
            })
        );

        // Stale release from the previous mode does not cancel the newly active mode.
        let stale_release = compute_voice_transition(
            true,
            Some(PanelMode::MarathiToEnglish),
            PanelMode::EnglishToMarathi,
            ShortcutState::Released,
        );
        assert_eq!(stale_release, None);
    }

    #[test]
    fn fallback_matcher_requires_exact_ctrl_alt_without_shift_or_win() {
        assert!(matches_ctrl_alt_shortcut(0x4D, true, true, false, false, 0x4D));
        assert!(!matches_ctrl_alt_shortcut(0x4D, true, true, true, false, 0x4D));
        assert!(!matches_ctrl_alt_shortcut(0x4D, true, true, false, true, 0x4D));
        assert!(!matches_ctrl_alt_shortcut(0x45, true, true, false, false, 0x4D));
    }

    #[test]
    fn fallback_release_detects_key_or_modifier_release() {
        assert!(is_release_for_ctrl_alt_key(0x4D, 0x4D));
        assert!(is_release_for_ctrl_alt_key(0x11, 0x4D));
        assert!(is_release_for_ctrl_alt_key(0xA4, 0x4D));
        assert!(!is_release_for_ctrl_alt_key(0x44, 0x4D));
    }
}
