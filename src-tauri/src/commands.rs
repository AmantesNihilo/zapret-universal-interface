use crate::models::{
    AppState, ConflictProcess, Diagnostics, LayoutOrientation, LogLine, Profile, ProfilesFile,
    ServiceName, ServiceStatus, Settings, TestResult, TestTargetConfig, TgWsConnectivityReport,
    UpdateCheck, ZapretEngine,
};
use crate::state::RuntimeState;
use crate::{
    conflicts, diagnostics, logging, presets, profiles, report, services, settings, tester,
    updater, windowing,
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub fn get_app_state(app: AppHandle, state: State<Mutex<RuntimeState>>) -> AppState {
    services::refresh_status(&app, &state);
    state.lock().unwrap().app_state.clone()
}

#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn get_settings() -> Result<Settings, String> {
    settings::load_settings()
}

#[tauri::command]
pub fn get_flowseal_fake_files(engine: ZapretEngine) -> Result<Vec<String>, String> {
    crate::flowseal::fake_files(engine)
}

#[tauri::command]
pub fn save_settings(
    state: State<Mutex<RuntimeState>>,
    settings_payload: Settings,
) -> Result<Settings, String> {
    tester::validate_target_configs(&settings_payload.test_targets)?;
    let mut current = state.lock().unwrap();
    if settings_payload.flowseal != current.settings.flowseal {
        if current.test_running
            || current.zapret_child.is_some()
            || !current.zapret_winws_pids.is_empty()
        {
            return Err(
                "Flowseal options are locked while Zapret or a preset test is running".into(),
            );
        }
        settings_payload.flowseal.validate()?;
    }
    settings::save_settings(&settings_payload)?;
    current.settings = settings_payload.clone();
    Ok(settings_payload)
}

#[tauri::command]
pub fn get_profiles() -> Result<ProfilesFile, String> {
    profiles::load_profiles()
}

#[tauri::command]
pub fn save_profile(profile: Profile) -> Result<ProfilesFile, String> {
    profiles::save_profile(profile)
}

#[tauri::command]
pub fn set_active_profile(
    state: State<Mutex<RuntimeState>>,
    profile_id: String,
) -> Result<ProfilesFile, String> {
    let file = profiles::set_active_profile(profile_id.clone())?;
    state.lock().unwrap().app_state.active_profile_id = profile_id;
    Ok(file)
}

#[tauri::command]
pub fn delete_profile(
    state: State<Mutex<RuntimeState>>,
    profile_id: String,
) -> Result<ProfilesFile, String> {
    let file = profiles::delete_profile(profile_id)?;
    state.lock().unwrap().app_state.active_profile_id = file.active_profile_id.clone();
    Ok(file)
}

#[tauri::command]
pub async fn discover_zapret() -> Result<Vec<crate::models::Preset>, String> {
    tauri::async_runtime::spawn_blocking(presets::discover_presets)
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn list_presets() -> Result<Vec<crate::models::Preset>, String> {
    tauri::async_runtime::spawn_blocking(presets::discover_presets)
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn set_preset_favorite(
    preset_id: String,
    favorite: bool,
) -> Result<Vec<crate::models::Preset>, String> {
    tauri::async_runtime::spawn_blocking(move || presets::set_favorite(preset_id, favorite))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn set_preset_hidden(
    preset_id: String,
    hidden: bool,
) -> Result<Vec<crate::models::Preset>, String> {
    tauri::async_runtime::spawn_blocking(move || presets::set_hidden(preset_id, hidden))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn start_profile(app: AppHandle) -> Result<AppState, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::start_active_profile(&thread_app, &state)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn stop_profile(app: AppHandle) -> Result<AppState, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::stop_active_profile(&thread_app, &state)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn start_zapret(app: AppHandle, preset_id: String) -> Result<ServiceStatus, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::start_zapret(&thread_app, &state, preset_id)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn stop_zapret(app: AppHandle) -> Result<ServiceStatus, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::stop_zapret(&thread_app, &state)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn get_conflicting_apps() -> Vec<ConflictProcess> {
    conflicts::detect()
}

#[tauri::command]
pub fn kill_conflicting_apps(pids: Vec<u32>) -> Vec<ConflictProcess> {
    conflicts::kill(&pids)
}

#[tauri::command]
pub async fn start_tg_ws(
    app: AppHandle,
    host: String,
    port: u16,
    secret: String,
) -> Result<ServiceStatus, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::start_tg_ws(&thread_app, &state, host, port, secret)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn stop_tg_ws(app: AppHandle) -> Result<ServiceStatus, String> {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::stop_tg_ws(&thread_app, &state)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn test_tg_ws_cf_proxy(
    app: AppHandle,
    profile: Profile,
) -> Result<TgWsConnectivityReport, String> {
    let report = crate::runtime::tg_ws::test_cf_proxy(&profile).await;
    log_tg_ws_test(&app, "CF Proxy", &report);
    report
}

#[tauri::command]
pub async fn test_tg_ws_cf_worker(
    app: AppHandle,
    profile: Profile,
) -> Result<TgWsConnectivityReport, String> {
    let report = crate::runtime::tg_ws::test_cf_worker(&profile).await;
    log_tg_ws_test(&app, "CF Worker", &report);
    report
}

fn log_tg_ws_test(app: &AppHandle, label: &str, result: &Result<TgWsConnectivityReport, String>) {
    let state = app.state::<Mutex<RuntimeState>>();
    let message = match result {
        Ok(report) => format!(
            "tg-ws {label} test: {}/{} DC probes passed",
            report.probes.iter().filter(|probe| probe.ok).count(),
            report.probes.len()
        ),
        Err(error) => format!("tg-ws {label} test failed: {error}"),
    };
    logging::push(app, &state, crate::models::LogSource::Tests, message);
}

#[tauri::command]
pub fn get_service_status(
    app: AppHandle,
    state: State<Mutex<RuntimeState>>,
    service: ServiceName,
) -> ServiceStatus {
    services::refresh_status(&app, &state);
    let runtime = state.lock().unwrap();
    match service {
        ServiceName::Zapret => runtime.app_state.zapret.clone(),
        ServiceName::TgWs => runtime.app_state.tg_ws.clone(),
    }
}

#[tauri::command]
pub fn get_logs(state: State<Mutex<RuntimeState>>) -> Vec<LogLine> {
    let mut runtime = state.lock().unwrap();
    if runtime.logs.is_empty() {
        runtime.logs = logging::load_recent(250);
    }
    runtime.logs.clone()
}

#[tauri::command]
pub fn clear_logs(state: State<Mutex<RuntimeState>>) -> Result<(), String> {
    logging::clear(&state)
}

#[tauri::command]
pub fn open_path(app: AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !is_allowed_external_url(&url) {
        return Err("This external URL is not allowed.".into());
    }

    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

fn is_allowed_external_url(url: &str) -> bool {
    let allowed_project_url = matches!(
        url.trim_end_matches('/'),
        "https://github.com/AmantesNihilo"
            | "https://github.com/bol-van/zapret"
            | "https://github.com/bol-van/zapret2"
            | "https://github.com/Flowseal/tg-ws-proxy"
            | "https://github.com/Flowseal/zapret-discord-youtube"
            | "https://github.com/hyperion-cs/dpi-checkers"
    );
    url.starts_with("tg://proxy?") || updater::is_allowed_release_url(url) || allowed_project_url
}

#[tauri::command]
pub fn reveal_path(app: AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn minimize_to_tray(app: AppHandle) {
    crate::tray::hide_main_window(&app);
}

#[tauri::command]
pub fn minimize_window(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    window.minimize().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::tray::request_quit(&app);
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) {
    crate::tray::show_main_window(&app);
}

#[tauri::command]
pub fn set_window_layout(app: AppHandle, layout: LayoutOrientation) -> Result<(), String> {
    windowing::apply_layout(&app, &layout)
}

#[tauri::command]
pub fn run_preset_test(app: AppHandle, preset_id: String) -> Result<String, String> {
    tester::run_quick_test(app, preset_id)
}

#[tauri::command]
pub fn get_test_target_manifest() -> Vec<TestTargetConfig> {
    tester::default_target_configs()
}

#[tauri::command]
pub fn validate_test_targets(targets: Vec<TestTargetConfig>) -> Result<(), String> {
    tester::validate_target_configs(&targets)
}

#[tauri::command]
pub fn run_best_preset_test(
    app: AppHandle,
    preset_ids: Vec<String>,
    max_count: usize,
) -> Result<String, String> {
    tester::run_best_preset_test(app, preset_ids, max_count)
}

#[tauri::command]
pub(crate) fn run_all_preset_test(
    app: AppHandle,
    preset_ids: Vec<String>,
    flowseal_mode: Option<tester::flowseal_suite::FlowsealTestMode>,
) -> Result<String, String> {
    tester::run_all_preset_test(app, preset_ids, flowseal_mode)
}

#[tauri::command]
pub(crate) fn run_selected_preset_test(
    app: AppHandle,
    preset_ids: Vec<String>,
    launch: Option<tester::flowseal_matrix::Selection>,
    flowseal_mode: Option<tester::flowseal_suite::FlowsealTestMode>,
) -> Result<String, String> {
    tester::run_selected_preset_test(app, preset_ids, launch, flowseal_mode)
}

#[cfg(test)]
mod tests {
    use super::is_allowed_external_url;

    #[test]
    fn allows_attributed_project_urls() {
        assert!(is_allowed_external_url("https://github.com/bol-van/zapret"));
        assert!(is_allowed_external_url(
            "https://github.com/hyperion-cs/dpi-checkers/"
        ));
    }

    #[test]
    fn rejects_unlisted_external_urls() {
        assert!(!is_allowed_external_url("https://example.com"));
        assert!(!is_allowed_external_url(
            "https://github.com/bol-van/zapret/issues"
        ));
    }
}

#[tauri::command]
pub fn cancel_preset_test(app: AppHandle) {
    let state = app.state::<Mutex<RuntimeState>>();
    tester::cancel_with_app(&app, &state);
}

#[tauri::command]
pub fn get_test_results(state: State<Mutex<RuntimeState>>) -> Result<Vec<TestResult>, String> {
    let mut runtime = state.lock().unwrap();
    if runtime.test_results.is_empty() {
        runtime.test_results = tester::load_results()?;
    }
    Ok(runtime.test_results.clone())
}

#[tauri::command]
pub fn export_test_results(path: String) -> Result<(), String> {
    tester::export_results(path)
}

#[tauri::command]
pub fn import_test_results(
    path: String,
    state: State<Mutex<RuntimeState>>,
) -> Result<Vec<TestResult>, String> {
    let results = tester::import_results(path)?;
    state.lock().unwrap().test_results = results.clone();
    Ok(results)
}

#[tauri::command]
pub async fn get_diagnostics(app: AppHandle) -> Diagnostics {
    let thread_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = thread_app.state::<Mutex<RuntimeState>>();
        services::refresh_status(&thread_app, &state);
        diagnostics::collect(Some(&state))
    })
    .await
    .unwrap_or_else(|_| diagnostics::collect(None))
}

#[tauri::command]
pub fn collect_support_report(app: AppHandle) -> Result<String, String> {
    let state = app.state::<Mutex<RuntimeState>>();
    let report = report::collect(&app, &state)?;
    logging::push(
        &app,
        &state,
        crate::models::LogSource::App,
        "Support report collected",
    );
    Ok(report)
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<UpdateCheck, String> {
    {
        let state = app.state::<Mutex<RuntimeState>>();
        logging::push(
            &app,
            &state,
            crate::models::LogSource::App,
            "Checking for updates",
        );
    }
    let result = tauri::async_runtime::spawn_blocking(updater::check)
        .await
        .map_err(|error| error.to_string())?;
    let state = app.state::<Mutex<RuntimeState>>();
    match &result {
        Ok(update) => logging::push(
            &app,
            &state,
            crate::models::LogSource::App,
            format!(
                "Update check finished: current={}, latest={}, available={}",
                update.current_version,
                update.latest_version.clone().unwrap_or_default(),
                update.update_available
            ),
        ),
        Err(error) => logging::push(
            &app,
            &state,
            crate::models::LogSource::App,
            format!("Update check failed: {error}"),
        ),
    }
    result
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    progress: tauri::ipc::Channel<updater::UpdateProgress>,
    on_exit: bool,
) -> Result<(), String> {
    let state = app.state::<Mutex<RuntimeState>>();
    {
        let mut runtime = state.lock().unwrap();
        if runtime.test_running || runtime.updating || runtime.shutting_down {
            return Err("Finish the current operation before updating ZUI".into());
        }
        runtime.updating = true;
    }
    let result = prepare_and_apply_update(&app, progress, on_exit).await;
    if on_exit || result.is_err() {
        let mut runtime = state.lock().unwrap();
        runtime.updating = false;
        if result.is_err() {
            runtime.shutting_down = false;
        }
    }
    result
}

async fn prepare_and_apply_update(
    app: &AppHandle,
    progress: tauri::ipc::Channel<updater::UpdateProgress>,
    on_exit: bool,
) -> Result<(), String> {
    let forward = progress.clone();
    let prepared = tauri::async_runtime::spawn_blocking(move || {
        updater::prepare_update(|status| {
            let _ = forward.send(status);
        })
    })
    .await
    .map_err(|error| error.to_string())??;
    let state = app.state::<Mutex<RuntimeState>>();
    if on_exit {
        state.lock().unwrap().queued_update = Some(prepared);
        return Ok(());
    }

    let _ = progress.send(updater::UpdateProgress {
        phase: "installing",
        downloaded: 0,
        total: 0,
    });
    let stop_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = stop_app.state::<Mutex<RuntimeState>>();
        {
            let mut runtime = state.lock().unwrap();
            if runtime.test_running {
                return Err("Stop the test before installing the update".into());
            }
            runtime.shutting_down = true;
        }
        services::stop_active_profile(&stop_app, &state)
    })
    .await
    .map_err(|error| error.to_string())??;

    let (language, theme) = update_appearance(&state);
    tauri::async_runtime::spawn_blocking(move || {
        updater::launch_helper(prepared, &language, &theme)
    })
    .await
    .map_err(|error| error.to_string())??;
    let exit_app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        exit_app.exit(0);
    });
    Ok(())
}

pub(crate) fn update_appearance(state: &Mutex<RuntimeState>) -> (String, String) {
    let runtime = state.lock().unwrap();
    let theme = match runtime.settings.theme {
        crate::models::ThemeMode::Light => "light",
        crate::models::ThemeMode::Oled => "oled",
        crate::models::ThemeMode::Dark => "dark",
        crate::models::ThemeMode::System => "system",
    };
    (runtime.settings.language.clone(), theme.into())
}
