import type { FlowsealTestLaunch, FlowsealTestMode } from "$lib/api/types";
import { Channel, invoke } from "@tauri-apps/api/core";
import { invokeValidated } from "./client";
import { parseConnectivityReport, parseUpdateCheck } from "./decoders";
import type {
  AppState,
  ConflictProcess,
  Diagnostics,
  LogLine,
  Preset,
  Profile,
  ProfilesFile,
  ServiceStatus,
  Settings,
  TestResult,
  TestTargetConfig,
  UpdateProgress,
  ZapretEngine
} from "./types";

export const commands = {
  getAppState: () => invoke<AppState>("get_app_state"),
  getAppVersion: () => invoke<string>("get_app_version"),
  getSettings: () => invoke<Settings>("get_settings"),
  getCustomBackground: () => invoke<ArrayBuffer>("get_custom_background"),
  setCustomBackground: (image: ArrayBuffer) => invoke<void>("set_custom_background", image),
  resetCustomBackground: () => invoke<void>("reset_custom_background"),
  getFlowsealFakeFiles: (engine: ZapretEngine) => invoke<string[]>("get_flowseal_fake_files", { engine }),
  saveSettings: (settingsPayload: Settings) =>
    invoke<Settings>("save_settings", { settingsPayload }),
  getProfiles: () => invoke<ProfilesFile>("get_profiles"),
  saveProfile: (profile: Profile) => invoke<ProfilesFile>("save_profile", { profile }),
  setActiveProfile: (profileId: string) =>
    invoke<ProfilesFile>("set_active_profile", { profileId }),
  deleteProfile: (profileId: string) => invoke<ProfilesFile>("delete_profile", { profileId }),
  discoverZapret: () => invoke<Preset[]>("discover_zapret"),
  listPresets: () => invoke<Preset[]>("list_presets"),
  setPresetFavorite: (presetId: string, favorite: boolean) =>
    invoke<Preset[]>("set_preset_favorite", { presetId, favorite }),
  setPresetHidden: (presetId: string, hidden: boolean) =>
    invoke<Preset[]>("set_preset_hidden", { presetId, hidden }),
  startProfile: () => invoke<AppState>("start_profile"),
  stopProfile: () => invoke<AppState>("stop_profile"),
  startZapret: (presetId: string) => invoke<ServiceStatus>("start_zapret", { presetId }),
  stopZapret: () => invoke<ServiceStatus>("stop_zapret"),
  getConflictingApps: () => invoke<ConflictProcess[]>("get_conflicting_apps"),
  killConflictingApps: (pids: number[]) =>
    invoke<ConflictProcess[]>("kill_conflicting_apps", { pids }),
  startTgWs: (host: string, port: number, secret: string) =>
    invoke<ServiceStatus>("start_tg_ws", { host, port, secret }),
  stopTgWs: () => invoke<ServiceStatus>("stop_tg_ws"),
  testTgWsCfProxy: (profile: Profile) =>
    invokeValidated("test_tg_ws_cf_proxy", parseConnectivityReport, { profile }),
  testTgWsCfWorker: (profile: Profile) =>
    invokeValidated("test_tg_ws_cf_worker", parseConnectivityReport, { profile }),
  getLogs: () => invoke<LogLine[]>("get_logs"),
  clearLogs: () => invoke<void>("clear_logs"),
  openPath: (path: string) => invoke<void>("open_path", { path }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  revealPath: (path: string) => invoke<void>("reveal_path", { path }),
  minimizeToTray: () => invoke<void>("minimize_to_tray"),
  minimizeWindow: () => invoke<void>("minimize_window"),
  quitApp: () => invoke<void>("quit_app"),
  showMainWindow: () => invoke<void>("show_main_window"),
  setWindowLayout: (layout: Settings["layoutOrientation"]) =>
    invoke<void>("set_window_layout", { layout }),
  getTestTargetManifest: () => invoke<TestTargetConfig[]>("get_test_target_manifest"),
  validateTestTargets: (targets: TestTargetConfig[]) =>
    invoke<void>("validate_test_targets", { targets }),
  runPresetTest: (presetId: string) => invoke<string>("run_preset_test", { presetId }),
  runBestPresetTest: (presetIds: string[], maxCount: number) =>
    invoke<string>("run_best_preset_test", { presetIds, maxCount }),
  runAllPresetTest: (presetIds: string[], flowsealMode?: FlowsealTestMode) =>
    invoke<string>("run_all_preset_test", { presetIds, flowsealMode }),
  runSelectedPresetTest: (presetIds: string[], launch?: FlowsealTestLaunch, flowsealMode?: FlowsealTestMode) =>
    invoke<string>("run_selected_preset_test", { presetIds, launch, flowsealMode }),
  cancelPresetTest: () => invoke<void>("cancel_preset_test"),
  getTestResults: () => invoke<TestResult[]>("get_test_results"),
  exportTestResults: (path: string) => invoke<void>("export_test_results", { path }),
  importTestResults: (path: string) => invoke<TestResult[]>("import_test_results", { path }),
  getDiagnostics: () => invoke<Diagnostics>("get_diagnostics"),
  collectSupportReport: () => invoke<string>("collect_support_report"),
  checkForUpdate: () => invokeValidated("check_for_update", parseUpdateCheck),
  installUpdate: (onProgress: (progress: UpdateProgress) => void, onExit = false) => {
    const progress = new Channel<UpdateProgress>(onProgress);
    return invoke<void>("install_update", { progress, onExit });
  }
};
