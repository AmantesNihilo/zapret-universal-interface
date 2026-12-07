<script lang="ts">
  import { tick } from "svelte";
  import { get } from "svelte/store";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { open } from "@tauri-apps/plugin-dialog";
  import { Minus, X } from "@lucide/svelte";
  import { commands } from "$lib/api/commands";
  import { applyProfilePatch, type ProfilePatch } from "$lib/features/profiles/model";
  import type {
    ConflictProcess,
    Preset,
    Settings as SettingsModel,
    TestResult,
    TestTargetConfig,
    ZapretEngine
  } from "$lib/api/types";
  import AppSidebar, { type AppView } from "$lib/app/AppSidebar.svelte";
  import { useAppLifecycle } from "$lib/app/lifecycle";
  import AppNotifications from "$lib/features/notifications/AppNotifications.svelte";
  import AboutDialog from "$lib/features/about/AboutDialog.svelte";
  import SupportReportDialog from "$lib/features/support/SupportReportDialog.svelte";
  import UpdateDialog from "$lib/features/updater/UpdateDialog.svelte";
  import { UpdateController } from "$lib/features/updater/updateController.svelte";
  import { compareTestResults } from "$lib/features/network-test/model";
  import TestSelectionDialog from "$lib/features/network-test/TestSelectionDialog.svelte";
  import TestStopDialog from "$lib/features/network-test/TestStopDialog.svelte";
  import TestTargetEditorDialog from "$lib/features/network-test/TestTargetEditorDialog.svelte";
  import TestDetailsDialog from "$lib/features/network-test/TestDetailsDialog.svelte";
  import MinimizeChoiceDialog from "$lib/features/window/MinimizeChoiceDialog.svelte";
  import ConflictDialog from "$lib/features/profiles/ConflictDialog.svelte";
  import ActivityView from "$lib/features/activity/ActivityView.svelte";
  import MainView from "$lib/features/profiles/MainView.svelte";
  import EngineChoiceDialog from "$lib/features/settings/EngineChoiceDialog.svelte";
  import GeneralSettings from "$lib/features/settings/GeneralSettings.svelte";
  import ServicesSettings from "$lib/features/settings/ServicesSettings.svelte";
  import SettingsView from "$lib/features/settings/SettingsView.svelte";
  import type { SettingsTab } from "$lib/features/settings/types";
  import NetworkTestSettings from "$lib/features/network-test/NetworkTestSettings.svelte";
  import { testSessionId } from "$lib/features/network-test/model";
  import { NetworkTestController } from "$lib/features/network-test/networkTestController.svelte";
  import PresetsSettings from "$lib/features/presets/PresetsSettings.svelte";
  import DiagnosticsSettings from "$lib/features/diagnostics/DiagnosticsSettings.svelte";
  import {
    extractTgProxyLink,
    extractTgProxySecret,
    previewTgProxySecret,
    redactProxySecret
  } from "$lib/features/telegram/proxy";
  import { appState, loadAppState } from "$lib/stores/appState";
  import { clearLogView, loadLogs, logs } from "$lib/stores/logs";
  import { loadPresets, presets, setPresetFavorite, setPresetHidden } from "$lib/stores/presets";
  import {
    loadProfiles,
    profilesFile,
    saveProfile
  } from "$lib/stores/profiles";
  import { accentTextColor, normalizeAccentHex } from "$lib/shared/lib/accentColor";
  import { customBackground, loadBackground } from "$lib/stores/background";
  import { loadSettings, saveSettings, settings as settingsStore } from "$lib/stores/settings";
  import { t } from "$lib/stores/i18n";
  import { diagnostics, loadDiagnostics } from "$lib/stores/diagnostics";
  import {
    batchRecommendations,
    testAbortReason,
    testResults,
    testRunning,
    testStopping
  } from "$lib/stores/tests";

  let view = $state<AppView>("main");
  let railCollapsed = $state(false);
  let engineDialogOpen = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let presetSearch = $state("");
  let showHiddenPresets = $state(false);
  let favoritePresetsOnly = $state(false);
  let settingsTab = $state<SettingsTab>("general");
  let conflictApps = $state<ConflictProcess[]>([]);
  let continuingConflictStart = $state(false);
  const waitingToStart = $derived(conflictApps.length > 0 || continuingConflictStart);
  let reportOpen = $state(false);
  let reportText = $state("");
  let reportCopied = $state(false);
  let reportBusy = $state(false);
  let appVersion = $state("2.2.4");
  let engineTransition = $state<ZapretEngine | null>(null);
  let minimizeChoiceOpen = $state(false);
  let minimizeRememberChoice = $state(false);
  let activitySource = $state<"app" | "engine" | "tgWs">("app");
  let profileUpdateQueue: Promise<void> = Promise.resolve();
  const updater = new UpdateController((message) => (error = message));
  const networkTest = new NetworkTestController({
    setError: (message) => (error = message),
    runAction,
    updateSettings
  });

  const activeProfile = $derived.by(() => {
    const file = $profilesFile;
    return file.profiles.find((profile) => profile.id === file.activeProfileId) ?? file.profiles[0] ?? null;
  });

  const selectedPreset = $derived.by(() => {
    if (!activeProfile?.zapretPresetId) return null;
    return $presets.find((preset) => preset.id === activeProfile.zapretPresetId) ?? null;
  });
  const activeEngine = $derived(activeProfile?.zapretEngine ?? null);
  const zapretConfigured = $derived(Boolean(activeEngine && selectedPreset));
  const enginePresets = $derived(
    $presets.filter((preset) => preset.engine === activeEngine)
  );
  function matchesCurrentPreset(result: TestResult) {
    return enginePresets.some((preset) =>
      preset.id === result.presetId && (!preset.presetVersion || preset.presetVersion === result.presetVersion)
    );
  }
  const engineResults = $derived.by(() =>
    $testResults
      .filter((result) => result.engine === activeEngine && matchesCurrentPreset(result))
      .sort((left, right) => Number(right.finishedAt) - Number(left.finishedAt))
  );
  const latestEngineSessionId = $derived(engineResults[0] ? testSessionId(engineResults[0]) : null);
  const latestEngineSessionResults = $derived.by(() => {
    if (!latestEngineSessionId) return [];
    return engineResults
      .filter((result) => testSessionId(result) === latestEngineSessionId)
      .sort(compareTestResults);
  });
  const displayedEngineResults = $derived(
    $testRunning && $batchRecommendations.length > 0
      ? $batchRecommendations.filter((result) => result.engine === activeEngine)
      : latestEngineSessionResults
  );
  const latestEngineResult = $derived(displayedEngineResults[0] ?? engineResults[0] ?? null);
  const effectiveTestTargets = $derived(
    ($settingsStore.testTargets ?? []).length > 0
      ? $settingsStore.testTargets
      : networkTest.defaultTargets
  );
  const targetGroups = $derived.by(() => {
    const groups = new Map<string, TestTargetConfig[]>();
    for (const target of effectiveTestTargets) {
      const items = groups.get(target.service) ?? [];
      items.push(target);
      groups.set(target.service, items);
    }
    return Array.from(groups.entries()).map(([service, targets]) => ({ service, targets }));
  });
  const selectableTestPresets = $derived.by(() => {
    const query = networkTest.selectionSearch.trim().toLowerCase();
    if (!query) return enginePresets.filter((preset) => !preset.hidden);
    return enginePresets.filter(
      (preset) =>
        !preset.hidden &&
        (preset.name.toLowerCase().includes(query) ||
          preset.relativePath.toLowerCase().includes(query))
    );
  });
  const tgProxyLink = $derived.by(() => extractTgProxyLink($appState.tgWs.message));
  const tgProxySecret = $derived.by(() => {
    return extractTgProxySecret(tgProxyLink) ?? previewTgProxySecret(activeProfile?.tgWsSecret ?? "", $t("tg.generated"));
  });

  const servicesRunning = $derived($appState.status === "on" || $appState.zapret.state === "running" || $appState.tgWs.state === "running");
  const serviceRuntimeLocked = $derived(
    $testRunning || $testStopping || servicesRunning || ["starting", "stopping"].includes($appState.status)
  );
  const serviceConfigLocked = $derived(busy || serviceRuntimeLocked);
  const testLaunchBlocked = $derived(busy || $appState.zapret.state === "running" || $appState.status === "starting" || $appState.status === "stopping");
  const activityLines = $derived.by(() => {
    if (activitySource === "engine") return $logs.filter((line) => line.source === "zapret");
    if (activitySource === "tgWs") return $logs.filter((line) => line.source === "tgWs");
    return $logs.filter((line) => line.source === "app" || line.source === "tests");
  });
  const canStartProfile = $derived.by(() => {
    if (!activeProfile) return false;
    const zapretReady =
      activeProfile.zapretEnabled && zapretConfigured;
    const tgWsReady = activeProfile.tgWsEnabled;
    return zapretReady || tgWsReady;
  });
  const powerDisabled = $derived.by(
    () =>
      busy ||
      $testRunning ||
      $testStopping ||
      ["starting", "stopping"].includes($appState.status) ||
      (!servicesRunning && !canStartProfile)
  );
  const visiblePresets = $derived.by(() => {
    const query = presetSearch.trim().toLowerCase();
    const source = enginePresets.filter((preset) => {
      if (!showHiddenPresets && preset.hidden) return false;
      if (favoritePresetsOnly && !preset.favorite) return false;
      return true;
    });
    if (!query) return source.slice(0, 200);
    return source
      .filter((preset) => preset.relativePath.toLowerCase().includes(query))
      .slice(0, 200);
  });

  $effect(() => {
    if (typeof document === "undefined") return;
    document.documentElement.dataset.theme = $settingsStore.theme;
    const root = document.documentElement;
    const custom = normalizeAccentHex($settingsStore.customAccent);
    const accent = $settingsStore.accent;
    if (accent === "custom" && custom) {
      root.style.setProperty("--custom-accent", custom);
      root.style.setProperty("--custom-accent-ink", accentTextColor(custom));
      root.style.setProperty("--custom-nav-ink", accentTextColor(custom, "#EFE3D8"));
      root.dataset.accent = "custom";
    } else {
      root.style.removeProperty("--custom-accent");
      root.style.removeProperty("--custom-accent-ink");
      root.style.removeProperty("--custom-nav-ink");
      root.dataset.accent = accent === "custom" ? "coral" : accent;
    }
    document.documentElement.dataset.layout = "landscape";
    document.documentElement.lang = $settingsStore.language || "ru";
  });

  $effect(() => {
    void loadBackground().catch((reason) => console.warn("Could not load the custom background:", reason));
  });

  $effect(() => {
    if (!error) return;
    const currentError = error;
    const timeout = window.setTimeout(() => {
      if (error === currentError) error = null;
    }, 9000);
    return () => window.clearTimeout(timeout);
  });

  useAppLifecycle({
    setAppVersion: (version) => (appVersion = version),
    setDefaultTestTargets: (targets) => { networkTest.defaultTargets = targets; },
    setError: (message) => (error = message),
    openSettings: () => openSettings("general"),
    checkForUpdatesOnLaunch: () => updater.checkOnLaunch()
  });

  async function runAction(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    error = null;
    try {
      await action();
      await Promise.all([loadAppState(), loadProfiles(), loadLogs(), loadDiagnostics()]);
    } catch (caught) {
      error = String(caught);
    } finally {
      busy = false;
    }
  }

  async function togglePower() {
    await runAction(async () => {
      await profileUpdateQueue;
      if (servicesRunning) {
        await commands.stopProfile();
      } else if (canStartProfile) {
        await startProfileWithConflictPrompt();
      }
    });
  }

  async function startProfileWithConflictPrompt() {
    if (activeProfile?.zapretEnabled && zapretConfigured) {
      const conflicts = await commands.getConflictingApps();
      if (conflicts.length > 0) {
        conflictApps = conflicts;
        return;
      }
    }
    await commands.startProfile();
  }

  async function continueConflictStart(action: () => Promise<void>) {
    if (busy) return;
    continuingConflictStart = true;
    try {
      await runAction(action);
    } finally {
      continuingConflictStart = false;
    }
  }

  async function startProfileIgnoringConflicts() {
    conflictApps = [];
    await commands.startProfile();
  }

  async function killConflictsAndStart() {
    const remaining = await commands.killConflictingApps(conflictApps.map((process) => process.pid));
    if (remaining.length > 0) {
      conflictApps = remaining;
      throw new Error($t("conflicts.stillRunning"));
    }
    conflictApps = [];
    await commands.startProfile();
  }

  function openSettings(tab: SettingsTab = "general") {
    settingsTab = tab;
    view = "settings";
  }

  function updateProfile(patch: ProfilePatch): Promise<void> {
    if (!activeProfile) return Promise.resolve();
    const profileId = activeProfile.id;
    const task = profileUpdateQueue.then(async () => {
      const file = get(profilesFile);
      const current = file.profiles.find((profile) => profile.id === profileId);
      if (!current) return;
      await saveProfile(applyProfilePatch(current, patch));
    });
    profileUpdateQueue = task.catch((caught) => {
      error = String(caught);
    });
    return task;
  }

  async function chooseZapretEngine(engine: ZapretEngine) {
    if (!activeProfile || serviceRuntimeLocked || engineTransition) return;
    if (activeProfile.zapretEngine === engine) return;
    engineTransition = engine;
    try {
      await updateProfile({ zapretEngine: engine, zapretPresetId: null });
      presetSearch = "";
      networkTest.selectedPresetIds = [];
      batchRecommendations.set([]);
    } finally {
      engineTransition = null;
    }
  }

  async function configureZapret() {
    openSettings("zapret");
    if (!activeProfile?.zapretEngine) {
      beginEngineChange();
      return;
    }
    await tick();
    document.querySelector<HTMLButtonElement>(".redesign-settings-body .preset-dropdown-button")?.focus();
  }

  function beginEngineChange() {
    if ($testRunning || $testStopping || serviceConfigLocked) return;
    engineDialogOpen = true;
  }

  async function updateSettings(patch: Partial<SettingsModel>) {
    await saveSettings({ ...get(settingsStore), ...patch });
  }

  async function addCustomPresetRoot() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: $t("zapret.addCustomFolder")
    });
    if (!selected || Array.isArray(selected)) return;

    const current = get(settingsStore).customPresetRoots ?? [];
    if (!current.some((path) => path.toLowerCase() === selected.toLowerCase())) {
      await updateSettings({ customPresetRoots: [...current, selected] });
    }
    await Promise.all([loadSettings(), loadPresets(), loadDiagnostics()]);
  }

  async function removeCustomPresetRoot(root: string) {
    const current = get(settingsStore).customPresetRoots ?? [];
    await updateSettings({
      customPresetRoots: current.filter((path) => path.toLowerCase() !== root.toLowerCase())
    });
    await Promise.all([loadSettings(), loadPresets(), loadDiagnostics()]);
  }

  async function saveFlowsealOptions(engine: ZapretEngine, options: NonNullable<TestResult["flowsealOptions"]>) {
    await updateSettings({ flowseal: { ...get(settingsStore).flowseal, [engine]: options } });
  }

  async function selectPreset(preset: Preset) {
    await updateProfile({ zapretEngine: preset.engine, zapretPresetId: preset.id });
  }

  async function useRecommendedPreset(presetId: string) {
    const preset = $presets.find((item) => item.id === presetId);
    if (!preset) {
      error = $t("test.recommendedMissing");
      return;
    }
    await updateProfile({ zapretEngine: preset.engine, zapretPresetId: preset.id });
  }

  async function openTelegramProxyLink() {
    if (!tgProxyLink) return;
    error = null;
    try {
      await commands.openUrl(tgProxyLink);
    } catch (caught) {
      error = String(caught);
    }
  }

  function buildSupportReport() {
    const diagnosticsSnapshot = get(diagnostics);
    const appSnapshot = get(appState);
    const settingsSnapshot = get(settingsStore);
    const logSnapshot = get(logs);
    const lines = [
      `ZUI ${appVersion} support report`,
      `Created: ${new Date().toISOString()}`,
      "",
      "[App]",
      `status=${appSnapshot.status}`,
      `lastError=${appSnapshot.lastError ?? ""}`,
      `activeProfileId=${appSnapshot.activeProfileId}`,
      `zapret=${appSnapshot.zapret.state} pid=${appSnapshot.zapret.pid ?? ""} message=${appSnapshot.zapret.message ?? ""}`,
      `tgWs=${appSnapshot.tgWs.state} message=${redactProxySecret(appSnapshot.tgWs.message ?? "")}`,
      "",
      "[Settings]",
      `theme=${settingsSnapshot.theme}`,
      `accent=${settingsSnapshot.accent}`,
      `language=${settingsSnapshot.language}`,
      `layout=${settingsSnapshot.layoutOrientation}`,
      "",
      "[Profile]",
      `name=${activeProfile?.name ?? ""}`,
      `zapretEnabled=${activeProfile?.zapretEnabled ?? false}`,
      `zapretEngine=${activeProfile?.zapretEngine ?? ""}`,
      `zapretPreset=${selectedPreset?.relativePath ?? activeProfile?.zapretPresetId ?? ""}`,
      `tgWsEnabled=${activeProfile?.tgWsEnabled ?? false}`,
      `tgWs=${activeProfile ? `${activeProfile.tgWsHost}:${activeProfile.tgWsPort}` : ""}`,
      "",
      "[Diagnostics]",
      diagnosticsSnapshot ? `admin=${diagnosticsSnapshot.isAdmin}` : "not loaded",
      diagnosticsSnapshot ? `resources=${diagnosticsSnapshot.resourcesPath}` : "",
      diagnosticsSnapshot ? `data=${diagnosticsSnapshot.dataPath}` : "",
      diagnosticsSnapshot ? `logs=${diagnosticsSnapshot.logsPath}` : "",
      diagnosticsSnapshot ? `presets=${diagnosticsSnapshot.presetCount}` : "",
      diagnosticsSnapshot ? `winwsFound=${diagnosticsSnapshot.winwsFound} winwsRunning=${diagnosticsSnapshot.winwsRunning}` : "",
      diagnosticsSnapshot ? `winws2Found=${diagnosticsSnapshot.winws2Found} winws2Running=${diagnosticsSnapshot.winws2Running}` : "",
      diagnosticsSnapshot ? `tgWsPortAvailable=${diagnosticsSnapshot.tgWsPortAvailable}` : "",
      diagnosticsSnapshot?.warnings.length ? `warnings=${diagnosticsSnapshot.warnings.join(" | ")}` : "warnings=",
      "",
      "[Recent logs]",
      ...logSnapshot.slice(-25).map((line) => `[${line.timestamp}] ${line.source}: ${line.message}`)
    ];
    return redactProxySecret(lines.filter((line) => line !== "").join("\n"));
  }

  async function openReport() {
    if (reportBusy) return;
    reportBusy = true;
    reportCopied = false;
    error = null;
    try {
      await Promise.all([loadAppState(), loadLogs(), loadDiagnostics()]);
      reportText = await commands.collectSupportReport();
      reportOpen = true;
    } catch (caught) {
      error = String(caught);
    } finally {
      reportBusy = false;
    }
  }

  async function copySupportReport() {
    if (!reportText) {
      reportText = buildSupportReport();
    }
    try {
      await navigator.clipboard.writeText(reportText);
      reportCopied = true;
      window.setTimeout(() => (reportCopied = false), 1400);
    } catch (caught) {
      error = String(caught);
    }
  }

  async function startWindowDrag(event: PointerEvent) {
    if ($testStopping) return;
    if (event.button !== 0 || !event.isPrimary || event.defaultPrevented) return;
    const target = event.target;
    if (!(target instanceof Element)) return;
    if (!target.closest("[data-window-drag]")) return;
    if (target.closest("button, input, select, textarea, summary, label, a, [contenteditable], [role=button]")) return;
    try {
      await getCurrentWindow().startDragging();
    } catch {
      // The window can be closing while the native drag starts.
    }
  }

  async function requestMinimize() {
    try {
      if ($settingsStore.minimizeDontAsk) {
        await minimizeUsing($settingsStore.minimizeBehavior);
        return;
      }
      minimizeRememberChoice = false;
      minimizeChoiceOpen = true;
    } catch (caught) {
      error = String(caught);
    }
  }

  function selectActivitySource(source: "app" | "engine" | "tgWs") {
    activitySource = source;
  }

  async function chooseMinimizeBehavior(behavior: "tray" | "taskbar") {
    try {
      await updateSettings({
        minimizeBehavior: behavior,
        minimizeDontAsk: minimizeRememberChoice
      });
      minimizeChoiceOpen = false;
      await minimizeUsing(behavior);
    } catch (caught) {
      error = String(caught);
    }
  }

  async function minimizeUsing(behavior: "tray" | "taskbar") {
    if (behavior === "tray") {
      await commands.minimizeToTray();
    } else {
      await commands.minimizeWindow();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<main class="shell" onpointerdown={startWindowDrag}>
  <section class="utility-window zui-redesign" class:has-custom-background={Boolean($customBackground)}
    style:--custom-background={$customBackground ? 'url("' + $customBackground + '")' : undefined}>
    <AppSidebar {view} collapsed={railCollapsed} onNavigate={(next) => (view = next)} onToggle={() => (railCollapsed = !railCollapsed)} />
    <div class="app-pane">
      <header class="app-chrome" data-window-drag>
        <div class="window-actions">
          <button class="icon-button" type="button" onclick={requestMinimize} title={$t("top.hide")} aria-label={$t("top.hide")}><Minus size={16} /></button>
          <button class="icon-button danger-button" type="button" onclick={() => commands.quitApp()} title={$t("top.close")} aria-label={$t("top.close")}><X size={16} /></button>
        </div>
      </header>
      {#key view}
      <div class="app-screen" class:activity-screen={view === "activity"}>
        <div class="screen-content">
        {#if view === "main"}
          <MainView
        appState={$appState}
        {activeProfile}
        {activeEngine}
        {selectedPreset}
        {zapretConfigured}
        {busy}
        running={servicesRunning}
        {waitingToStart}
        {powerDisabled}
        testing={networkTest.launching || $testRunning || $testStopping}
        testStopping={$testStopping}
        {serviceConfigLocked}
        {tgProxyLink}
        onTogglePower={togglePower}
        onUpdateProfile={updateProfile}
        onConfigureZapret={configureZapret}
        onOpenSettings={openSettings}
        onOpenActivity={() => { selectActivitySource("engine"); view = "activity"; }}
        onOpenTelegramProxy={openTelegramProxyLink}
      />
        {:else if view === "settings"}
          <SettingsView tab={settingsTab} onTabChange={(tab) => (settingsTab = tab)}>
            {#if settingsTab === "general"}
              <GeneralSettings
              {appVersion}
              updateInfo={updater.info}
              updateChecking={updater.checking}
              updateError={updater.error}
              updateLastChecked={updater.lastChecked}
              updateManualChecked={updater.manualChecked}
              updateInstalling={updater.installing}
              updateQueued={updater.queued}
              onUpdateSettings={updateSettings}
              onOpenUpdate={() => (updater.open = true)}
              onCheckUpdates={() => updater.checkManual()}
            />
            {:else}
              <ServicesSettings
              section={settingsTab}
              {activeProfile}
              {activeEngine}
              {enginePresets}
              {showHiddenPresets}
              {serviceConfigLocked}
              diagnostics={$diagnostics}
              {tgProxySecret}
              onUpdateProfile={updateProfile}
              onSaveFlowseal={saveFlowsealOptions}
              onBeginEngineChange={beginEngineChange}
              onConfigureZapret={configureZapret}
              onOpenResources={() => {
                if ($diagnostics) return commands.openPath($diagnostics.resourcesPath);
              }}
              onRescanPresets={() => runAction(loadPresets)}
              onAddCustomRoot={() => runAction(addCustomPresetRoot)}
            />
              {#if settingsTab === "zapret"}<PresetsSettings
              presets={visiblePresets}
              {selectedPreset}
              {activeProfile}
              showHidden={showHiddenPresets}
              favoritesOnly={favoritePresetsOnly}
              search={presetSearch}
              onShowHiddenChange={(value) => (showHiddenPresets = value)}
              onFavoritesOnlyChange={(value) => (favoritePresetsOnly = value)}
              onSearchChange={(value) => (presetSearch = value)}
              onOpenPath={(path) => commands.openPath(path)}
              onRemoveCustomRoot={(root) => runAction(() => removeCustomPresetRoot(root))}
              onRevealPreset={(preset) => commands.revealPath(preset.path)}
              onAddCustomRoot={() => runAction(addCustomPresetRoot)}
              onSelect={(preset) => runAction(() => selectPreset(preset))}
              onFavorite={(preset) => runAction(() => setPresetFavorite(preset.id, !preset.favorite))}
              onHidden={(preset) => runAction(() => setPresetHidden(preset.id, !preset.hidden))}
            />
              {/if}
            {/if}
          </SettingsView>
        {:else if view === "test"}
          <NetworkTestSettings
              {activeEngine}
              flowsealMode={networkTest.flowsealMode}
              onFlowsealModeChange={(mode) => (networkTest.flowsealMode = mode)}
              {engineTransition}
              {serviceConfigLocked}
              launchDisabled={testLaunchBlocked}
              launching={networkTest.launching}
              zapretRunning={$appState.zapret.state === "running"}
              {enginePresets}
              latestResult={latestEngineResult}
              displayedResults={displayedEngineResults}
              effectiveTargets={effectiveTestTargets}
              {targetGroups}
              realityExpanded={networkTest.realityExpanded}
              targetsExpanded={networkTest.targetsExpanded}
              onChooseEngine={(engine) => runAction(() => chooseZapretEngine(engine))}
              onSaveFlowseal={saveFlowsealOptions}
              onBeginEngineChange={beginEngineChange}
              onExport={() => networkTest.exportResults()}
              onImport={() => networkTest.importResults()}
              onDetails={(result) => (networkTest.details = result)}
              onTestAll={() => networkTest.testAll(enginePresets)}
              onChoosePresets={() => networkTest.openSelection(activeProfile ?? null)}
              onStop={() => networkTest.stop()}
              onRealityExpandedChange={(value) => (networkTest.realityExpanded = value)}
              onTargetsExpandedChange={(value) => (networkTest.targetsExpanded = value)}
              onEditTargets={() => networkTest.openTargetEditor(effectiveTestTargets)}
            />
        {:else if view === "status"}
          <DiagnosticsSettings
              diagnostics={$diagnostics}
              onRefresh={() => runAction(loadDiagnostics)}
              onOpenReport={openReport}
              onOpenPath={(path) => commands.openPath(path)}
            />
        {:else if view === "activity"}
          <ActivityView
        source={activitySource}
        lines={activityLines}
        {activeEngine}
        onSelectSource={selectActivitySource}
        onClear={clearLogView}
      />
        {:else}
          <AboutDialog {appVersion} />
        {/if}
        </div>
      </div>
      {/key}
    </div>

    <EngineChoiceDialog
      open={engineDialogOpen}
      engine={activeEngine}
      locked={serviceConfigLocked}
      busy={engineTransition !== null}
      onClose={() => (engineDialogOpen = false)}
      onSave={async (engine) => {
        await runAction(async () => {
          await chooseZapretEngine(engine);
          engineDialogOpen = false;
        });
      }}
    />
    <AppNotifications
      error={reportOpen || updater.open || minimizeChoiceOpen || conflictApps.length > 0 || networkTest.details ? null : error}
      abortReason={$testAbortReason}
      onCloseError={() => (error = null)}
    />

    <SupportReportDialog
      open={reportOpen}
      {appVersion}
      {reportText}
      copied={reportCopied}
      busy={reportBusy}
      {error}
      onRefresh={openReport}
      getReport={buildSupportReport}
      onCopy={copySupportReport}
      onClose={() => { reportOpen = false; error = null; }}
    />

    <UpdateDialog
      open={updater.open && !$testStopping}
      info={updater.info}
      installing={updater.installing}
      progress={updater.progress}
      {error}
      onClose={() => { updater.postpone(); if (!updater.open) error = null; }}
      onOpenRelease={() => updater.openRelease()}
      onOpenPortable={() => updater.openPortableDownload()}
      onInstall={(onExit) => updater.install(onExit)}
    />

    <TestSelectionDialog
      open={networkTest.selectionOpen}
      search={networkTest.selectionSearch}
      presets={selectableTestPresets}
      allPresets={enginePresets}
      engine={activeEngine}
      flowsealMode={networkTest.flowsealMode}
      launching={networkTest.launching}
      {error}
      selectedIds={networkTest.selectedPresetIds}
      onSearchChange={(value) => (networkTest.selectionSearch = value)}
      onToggle={(presetId) => networkTest.togglePreset(presetId)}
      onSelectAll={() => (networkTest.selectedPresetIds = selectableTestPresets.map((preset) => preset.id))}
      onStart={(launch) => networkTest.testSelected(launch, activeEngine)}
      onClose={() => (networkTest.selectionOpen = false)}
    />

    <TestTargetEditorDialog
      open={networkTest.targetEditorOpen}
      targets={networkTest.targetEditorTargets}
      validationError={networkTest.targetEditorError}
      busy={networkTest.targetEditorBusy}
      customService={networkTest.customTargetService}
      customName={networkTest.customTargetName}
      customValue={networkTest.customTargetValue}
      onCustomServiceChange={(value) => (networkTest.customTargetService = value)}
      onCustomNameChange={(value) => (networkTest.customTargetName = value)}
      onCustomValueChange={(value) => (networkTest.customTargetValue = value)}
      onToggle={(index) => networkTest.toggleEditorTarget(index)}
      onRemove={(index) => networkTest.removeEditorTarget(index)}
      onAdd={() => networkTest.addEditorTarget()}
      onReset={() => networkTest.resetTargets()}
      onSave={() => networkTest.saveTargetEditor()}
      onClose={() => (networkTest.targetEditorOpen = false)}
    />

    <MinimizeChoiceDialog
      open={minimizeChoiceOpen}
      {error}
      remember={minimizeRememberChoice}
      onRememberChange={(value) => (minimizeRememberChoice = value)}
      onChoose={chooseMinimizeBehavior}
      onClose={() => { minimizeChoiceOpen = false; error = null; }}
    />

    <ConflictDialog
      conflicts={conflictApps}
      {error}
      {busy}
      onCancel={() => { conflictApps = []; error = null; }}
      onIgnore={() => continueConflictStart(startProfileIgnoringConflicts)}
      onKillAndStart={() => continueConflictStart(killConflictsAndStart)}
    />

    <TestDetailsDialog
      result={networkTest.details}
      {error}
      {busy}
      applyDisabled={serviceConfigLocked || !(networkTest.details && matchesCurrentPreset(networkTest.details))}
      onUse={async (result) => {
        await runAction(async () => {
          if (!matchesCurrentPreset(result)) return;
          if (result.flowsealOptions) await saveFlowsealOptions(result.engine, result.flowsealOptions);
          await useRecommendedPreset(result.presetId);
          networkTest.details = null;
        });
      }}
      onClose={() => { networkTest.details = null; error = null; }}
    />
    {#if $testStopping}<TestStopDialog />{/if}
  </section>
</main>
