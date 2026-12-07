use crate::models::{AppState, ServiceState};
use crate::state::RuntimeState;
use crate::webview_memory::{self, MemoryMode};
use crate::{logging, services};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::image::Image;
use tauri::menu::MenuBuilder;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager, WindowEvent};

const MENU_SHOW: &str = "tray_show";
const MENU_TURN_ON: &str = "tray_turn_on";
const MENU_TURN_OFF: &str = "tray_turn_off";
const MENU_SETTINGS: &str = "tray_settings";
const MENU_QUIT: &str = "tray_quit";

static TRAY_IS_ACTIVE: AtomicBool = AtomicBool::new(false);
static ACTIVE_ICON: OnceLock<Image<'static>> = OnceLock::new();
static INACTIVE_ICON: OnceLock<Image<'static>> = OnceLock::new();

fn has_running_service(state: &AppState) -> bool {
    state.zapret.state == ServiceState::Running || state.tg_ws.state == ServiceState::Running
}

fn logo(active: bool) -> Image<'static> {
    if active {
        ACTIVE_ICON
            .get_or_init(|| tauri::include_image!("icons/tray-active.png"))
            .clone()
    } else {
        INACTIVE_ICON
            .get_or_init(|| tauri::include_image!("icons/tray-inactive.png"))
            .clone()
    }
}

pub fn sync_icon(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let active = has_running_service(
            &handle
                .state::<Mutex<RuntimeState>>()
                .lock()
                .unwrap()
                .app_state,
        );
        if active != TRAY_IS_ACTIVE.load(Ordering::Relaxed) {
            if let Some(tray) = handle.tray_by_id("main") {
                if tray.set_icon(Some(logo(active))).is_ok() {
                    TRAY_IS_ACTIVE.store(active, Ordering::Relaxed);
                }
            }
        }
    });
}

pub fn setup(app: &mut App, language: &str) -> tauri::Result<()> {
    let labels = TrayLabels::new(language);
    let menu = MenuBuilder::new(app)
        .text(MENU_SHOW, labels.show)
        .separator()
        .text(MENU_TURN_ON, labels.turn_on)
        .text(MENU_TURN_OFF, labels.turn_off)
        .separator()
        .text(MENU_SETTINGS, labels.settings)
        .text(MENU_QUIT, labels.quit)
        .build()?;

    let active = has_running_service(&app.state::<Mutex<RuntimeState>>().lock().unwrap().app_state);
    TrayIconBuilder::with_id("main")
        .icon(logo(active))
        .menu(&menu)
        .tooltip(labels.tooltip)
        .show_menu_on_left_click(false)
        .on_menu_event(handle_menu_event)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } | TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    TRAY_IS_ACTIVE.store(active, Ordering::Relaxed);

    if let Some(window) = app.get_webview_window("main") {
        let handle = app.handle().clone();
        window.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if handle
                    .state::<Mutex<RuntimeState>>()
                    .lock()
                    .unwrap()
                    .shutting_down
                {
                    return;
                }
                api.prevent_close();
                request_quit(&handle);
            }
            WindowEvent::Focused(focused) => webview_memory::set_main_webview_memory_mode(
                &handle,
                if *focused {
                    MemoryMode::Normal
                } else {
                    MemoryMode::Low
                },
            ),
            _ => {}
        });
    }

    Ok(())
}

struct TrayLabels {
    show: &'static str,
    turn_on: &'static str,
    turn_off: &'static str,
    settings: &'static str,
    quit: &'static str,
    tooltip: &'static str,
}

impl TrayLabels {
    fn new(language: &str) -> Self {
        if language == "ru" {
            Self {
                show: "Открыть ZUI",
                turn_on: "Запустить активный профиль",
                turn_off: "Остановить активный профиль",
                settings: "Настройки",
                quit: "Выйти из ZUI",
                tooltip: "ZUI - утилита zapret",
            }
        } else {
            Self {
                show: "Open ZUI",
                turn_on: "Start active profile",
                turn_off: "Stop active profile",
                settings: "Settings",
                quit: "Quit ZUI",
                tooltip: "ZUI - zapret utility",
            }
        }
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
        webview_memory::set_main_webview_memory_mode(app, MemoryMode::Low);
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        webview_memory::set_main_webview_memory_mode(app, MemoryMode::Normal);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    if app.state::<Mutex<RuntimeState>>().lock().unwrap().updating {
        show_main_window(app);
        return;
    }
    match event.id().as_ref() {
        MENU_SHOW => show_main_window(app),
        MENU_SETTINGS => {
            show_main_window(app);
            let _ = app.emit("tray_action", "settings");
        }
        MENU_TURN_ON => start_active_profile(app),
        MENU_TURN_OFF => stop_active_profile(app),
        MENU_QUIT => request_quit(app),
        _ => {}
    }
}

pub fn request_quit(app: &AppHandle) {
    let runtime_state = app.state::<Mutex<RuntimeState>>();
    {
        let mut runtime = runtime_state.lock().unwrap();
        if runtime.shutting_down || runtime.updating {
            return;
        }
        runtime.shutting_down = true;
    }

    let cleanup_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let thread_app = cleanup_app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let state = thread_app.state::<Mutex<RuntimeState>>();
            let stopped = services::stop_active_profile(&thread_app, &state);
            let prepared = state.lock().unwrap().queued_update.take();
            if let Some(prepared) = prepared {
                let (language, theme) = crate::commands::update_appearance(&state);
                if let Err(error) =
                    stopped.and_then(|_| crate::updater::launch_helper(prepared, &language, &theme))
                {
                    logging::push(
                        &thread_app,
                        &state,
                        crate::models::LogSource::App,
                        format!("Scheduled update failed: {error}"),
                    );
                }
            }
        })
        .await;
        cleanup_app.exit(0);
    });
}

pub fn start_active_profile(app: &AppHandle) {
    let thread_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let worker_app = thread_app.clone();
        let outcome = tauri::async_runtime::spawn_blocking(move || {
            let runtime_state = worker_app.state::<Mutex<RuntimeState>>();
            services::start_active_profile(&worker_app, &runtime_state)
        })
        .await;
        if let Ok(Err(error)) = outcome {
            let runtime_state = thread_app.state::<Mutex<RuntimeState>>();
            logging::push(
                &thread_app,
                &runtime_state,
                crate::models::LogSource::App,
                error,
            );
        }
    });
}

fn stop_active_profile(app: &AppHandle) {
    let thread_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let worker_app = thread_app.clone();
        let outcome = tauri::async_runtime::spawn_blocking(move || {
            let runtime_state = worker_app.state::<Mutex<RuntimeState>>();
            services::stop_active_profile(&worker_app, &runtime_state)
        })
        .await;
        if let Ok(Err(error)) = outcome {
            let runtime_state = thread_app.state::<Mutex<RuntimeState>>();
            logging::push(
                &thread_app,
                &runtime_state,
                crate::models::LogSource::App,
                error,
            );
        }
    });
}
