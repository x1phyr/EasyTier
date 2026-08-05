//! Clash Verge-style lightweight mode: destroy the WebView to free memory while
//! keeping the Rust process, tray, and in-process EasyTier core alive.

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[cfg(not(target_os = "android"))]
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
#[cfg(not(target_os = "android"))]
use std::sync::Mutex;
#[cfg(not(target_os = "android"))]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
#[cfg(not(target_os = "android"))]
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
#[cfg(not(target_os = "android"))]
use tokio::sync::oneshot;

#[cfg(not(target_os = "android"))]
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LightweightState {
    Normal = 0,
    In = 1,
    Exiting = 2,
}

#[cfg(not(target_os = "android"))]
impl From<u8> for LightweightState {
    fn from(v: u8) -> Self {
        match v {
            1 => Self::In,
            2 => Self::Exiting,
            _ => Self::Normal,
        }
    }
}

#[cfg(not(target_os = "android"))]
static LIGHTWEIGHT_STATE: AtomicU8 = AtomicU8::new(LightweightState::Normal as u8);
#[cfg(not(target_os = "android"))]
static AUTO_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_os = "android"))]
static AUTO_MINUTES: AtomicU32 = AtomicU32::new(1);
#[cfg(not(target_os = "android"))]
static SILENT_START: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_os = "android"))]
static LOCALE_CN: AtomicBool = AtomicBool::new(true);
#[cfg(not(target_os = "android"))]
static CANCEL_TX: Mutex<Option<oneshot::Sender<()>>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowPrefs {
    pub enable_auto_lightweight: bool,
    pub auto_lightweight_minutes: u32,
    pub enable_silent_start: bool,
    pub locale: String,
}

impl Default for WindowPrefs {
    fn default() -> Self {
        Self {
            enable_auto_lightweight: false,
            auto_lightweight_minutes: 1,
            enable_silent_start: false,
            locale: "cn".into(),
        }
    }
}

#[cfg(not(target_os = "android"))]
fn try_transition(from: LightweightState, to: LightweightState) -> bool {
    LIGHTWEIGHT_STATE
        .compare_exchange(from as u8, to as u8, Ordering::AcqRel, Ordering::Relaxed)
        .is_ok()
}

#[cfg(not(target_os = "android"))]
fn set_state(state: LightweightState) {
    LIGHTWEIGHT_STATE.store(state as u8, Ordering::Release);
}

pub fn is_in_lightweight_mode() -> bool {
    #[cfg(not(target_os = "android"))]
    {
        LightweightState::from(LIGHTWEIGHT_STATE.load(Ordering::Acquire)) == LightweightState::In
    }
    #[cfg(target_os = "android")]
    {
        false
    }
}

#[cfg(not(target_os = "android"))]
fn prefs_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("window_prefs.json"))
}

pub fn load_prefs(app: &AppHandle) -> WindowPrefs {
    #[cfg(not(target_os = "android"))]
    {
        let Ok(path) = prefs_path(app) else {
            return WindowPrefs::default();
        };
        let prefs = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        apply_prefs_atomics(&prefs);
        prefs
    }
    #[cfg(target_os = "android")]
    {
        let _ = app;
        WindowPrefs::default()
    }
}

#[cfg(not(target_os = "android"))]
fn apply_prefs_atomics(prefs: &WindowPrefs) {
    AUTO_ENABLED.store(prefs.enable_auto_lightweight, Ordering::Relaxed);
    AUTO_MINUTES.store(prefs.auto_lightweight_minutes.max(1), Ordering::Relaxed);
    SILENT_START.store(prefs.enable_silent_start, Ordering::Relaxed);
    LOCALE_CN.store(prefs.locale != "en", Ordering::Relaxed);
}

#[cfg(not(target_os = "android"))]
fn save_prefs(app: &AppHandle, prefs: &WindowPrefs) -> Result<(), String> {
    let path = prefs_path(app)?;
    let data = serde_json::to_string_pretty(prefs).map_err(|e| e.to_string())?;
    std::fs::write(path, data).map_err(|e| e.to_string())?;
    apply_prefs_atomics(prefs);
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn emit_lightweight(app: &AppHandle, active: bool) {
    let _ = app.emit("lightweight_mode_changed", active);
}

#[cfg(not(target_os = "android"))]
fn menu_labels() -> (&'static str, &'static str) {
    if LOCALE_CN.load(Ordering::Relaxed) {
        ("显示界面", "退出")
    } else {
        ("Show Dashboard", "Exit")
    }
}

/// Native tray menu used while the WebView is destroyed (JS menus are unavailable).
#[cfg(not(target_os = "android"))]
pub fn apply_lightweight_tray_menu(app: &AppHandle) -> Result<(), String> {
    let (show, quit) = menu_labels();
    let show_item = MenuItem::with_id(app, "lw_show", show, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let quit_item =
        PredefinedMenuItem::quit(app, Some(quit)).map_err(|e| e.to_string())?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item]).map_err(|e| e.to_string())?;
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(not(target_os = "android"))]
pub fn create_main_window(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window("main").is_some() {
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        let _ = crate::set_dock_visibility_inner(app.clone(), true);
    }

    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("/".into()))
        .title("easytier-gui")
        .inner_size(800.0, 600.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(target_os = "android"))]
pub fn destroy_main_window(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.destroy().map_err(|e| e.to_string())?;
    }
    let _ = crate::set_dock_visibility_inner(app.clone(), false);
    Ok(())
}

pub fn cancel_auto_lightweight_timer() {
    #[cfg(not(target_os = "android"))]
    if let Ok(mut guard) = CANCEL_TX.lock() {
        if let Some(tx) = guard.take() {
            let _ = tx.send(());
        }
    }
}

pub fn schedule_auto_lightweight(app: AppHandle) {
    #[cfg(target_os = "android")]
    {
        let _ = app;
    }
    #[cfg(not(target_os = "android"))]
    {
        if !AUTO_ENABLED.load(Ordering::Relaxed) {
            return;
        }
        if is_in_lightweight_mode() {
            return;
        }

        cancel_auto_lightweight_timer();

        let minutes = AUTO_MINUTES.load(Ordering::Relaxed).max(1) as u64;
        let (tx, rx) = oneshot::channel::<()>();
        if let Ok(mut guard) = CANCEL_TX.lock() {
            *guard = Some(tx);
        }

        tauri::async_runtime::spawn(async move {
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(minutes.saturating_mul(60))) => {
                    if let Ok(mut guard) = CANCEL_TX.lock() {
                        *guard = None;
                    }
                    let _ = entry_lightweight_mode(app);
                }
                _ = rx => {}
            }
        });
    }
}

pub fn entry_lightweight_mode(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        let _ = app;
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        if !try_transition(LightweightState::Normal, LightweightState::In) {
            let _ = apply_lightweight_tray_menu(&app);
            return Ok(());
        }
        set_state(LightweightState::In);
        cancel_auto_lightweight_timer();
        destroy_main_window(&app)?;
        apply_lightweight_tray_menu(&app)?;
        emit_lightweight(&app, true);
        Ok(())
    }
}

pub fn exit_lightweight_mode(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        let _ = app;
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        let state = LightweightState::from(LIGHTWEIGHT_STATE.load(Ordering::Acquire));
        match state {
            LightweightState::In => {
                if !try_transition(LightweightState::In, LightweightState::Exiting) {
                    return Ok(());
                }
            }
            LightweightState::Normal => {}
            LightweightState::Exiting => return Ok(()),
        }

        set_state(LightweightState::Exiting);
        cancel_auto_lightweight_timer();
        create_main_window(&app)?;
        crate::show_existing_main_window(&app);
        set_state(LightweightState::Normal);
        emit_lightweight(&app, false);
        Ok(())
    }
}

pub fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    #[cfg(not(target_os = "android"))]
    match id {
        "lw_show" => {
            let _ = exit_lightweight_mode(app.clone());
        }
        "lw_enter" => {
            let _ = entry_lightweight_mode(app.clone());
        }
        _ => {}
    }
    #[cfg(target_os = "android")]
    {
        let _ = (app, id);
    }
}

#[tauri::command]
pub fn is_lightweight_mode() -> bool {
    is_in_lightweight_mode()
}

#[tauri::command]
pub fn entry_lightweight_mode_cmd(app: AppHandle) -> Result<(), String> {
    entry_lightweight_mode(app)
}

#[tauri::command]
pub fn exit_lightweight_mode_cmd(app: AppHandle) -> Result<(), String> {
    exit_lightweight_mode(app)
}

#[tauri::command]
pub fn get_window_prefs(app: AppHandle) -> WindowPrefs {
    load_prefs(&app)
}

#[tauri::command]
pub fn set_window_prefs(app: AppHandle, prefs: WindowPrefs) -> Result<(), String> {
    #[cfg(not(target_os = "android"))]
    {
        save_prefs(&app, &prefs)?;
        if !prefs.enable_auto_lightweight {
            cancel_auto_lightweight_timer();
        }
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let _ = (app, prefs);
        Ok(())
    }
}

#[tauri::command]
pub fn set_gui_locale(locale: String) {
    #[cfg(not(target_os = "android"))]
    LOCALE_CN.store(locale != "en", Ordering::Relaxed);
    #[cfg(target_os = "android")]
    let _ = locale;
}

pub fn init_on_startup(app: &AppHandle) {
    #[cfg(not(target_os = "android"))]
    {
        let prefs = load_prefs(app);
        if prefs.enable_silent_start {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                let _ = entry_lightweight_mode(app);
            });
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = app;
    }
}
