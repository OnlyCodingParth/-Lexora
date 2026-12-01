use crate::app::windows::{show_main_window, show_panel};
use crate::state::{MainTab, PanelMode};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

const TRAY_ID: &str = "lexora-tray";

const MENU_LOOKUP: &str = "tray_lookup";
const MENU_VOICE_MR_EN: &str = "tray_voice_mr_en";
const MENU_VOICE_EN_MR: &str = "tray_voice_en_mr";
const MENU_VOCABULARY: &str = "tray_vocabulary";
const MENU_HISTORY: &str = "tray_history";
const MENU_SETTINGS: &str = "tray_settings";
const MENU_QUIT: &str = "tray_quit";

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let lookup_item = MenuItem::with_id(
        app,
        MENU_LOOKUP,
        "Lookup Word\tCtrl+Alt+D",
        true,
        None::<&str>,
    )?;
    let mr_en_item = MenuItem::with_id(
        app,
        MENU_VOICE_MR_EN,
        "Marathi → English\tCtrl+Alt+M",
        true,
        None::<&str>,
    )?;
    let en_mr_item = MenuItem::with_id(
        app,
        MENU_VOICE_EN_MR,
        "English → Marathi\tCtrl+Alt+E",
        true,
        None::<&str>,
    )?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let vocabulary_item = MenuItem::with_id(app, MENU_VOCABULARY, "Vocabulary", true, None::<&str>)?;
    let history_item = MenuItem::with_id(app, MENU_HISTORY, "History", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, MENU_SETTINGS, "Settings", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "Quit Lexora", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &lookup_item,
            &mr_en_item,
            &en_mr_item,
            &sep1,
            &vocabulary_item,
            &history_item,
            &settings_item,
            &sep2,
            &quit_item,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Lexora — Language Assistant")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_LOOKUP => {
                let _ = show_panel(app, PanelMode::Lookup);
            }
            MENU_VOICE_MR_EN => {
                let _ = show_panel(app, PanelMode::MarathiToEnglish);
            }
            MENU_VOICE_EN_MR => {
                let _ = show_panel(app, PanelMode::EnglishToMarathi);
            }
            MENU_VOCABULARY => {
                let _ = show_main_window(app, MainTab::Vocabulary);
            }
            MENU_HISTORY => {
                let _ = show_main_window(app, MainTab::History);
            }
            MENU_SETTINGS => {
                let _ = show_main_window(app, MainTab::Settings);
            }
            MENU_QUIT => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = show_panel(tray.app_handle(), PanelMode::Lookup);
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}
