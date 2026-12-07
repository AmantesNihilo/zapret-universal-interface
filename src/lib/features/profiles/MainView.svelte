<script lang="ts">
  import { FileText, Send } from "@lucide/svelte";
  import type { AppState, Preset, Profile, ZapretEngine } from "$lib/api/types";
  import type { ProfilePatch } from "./model";
  import HomeServiceCard from "./HomeServiceCard.svelte";
  import HomePowerButton, { type PowerOperation } from "./HomePowerButton.svelte";
  import { t } from "$lib/stores/i18n";

  let {
    appState, activeProfile, activeEngine, selectedPreset, zapretConfigured,
    busy, running, waitingToStart, powerDisabled, serviceConfigLocked, tgProxyLink, testing, testStopping,
    onTogglePower, onUpdateProfile, onConfigureZapret, onOpenSettings,
    onOpenActivity, onOpenTelegramProxy
  }: {
    appState: AppState;
    activeProfile: Profile | null;
    activeEngine: ZapretEngine | null;
    selectedPreset: Preset | null;
    zapretConfigured: boolean;
    busy: boolean;
    running: boolean;
    waitingToStart: boolean;
    powerDisabled: boolean;
    serviceConfigLocked: boolean;
    tgProxyLink: string | null;
    testing: boolean;
    testStopping: boolean;
    onTogglePower: () => void | Promise<void>;
    onUpdateProfile: (patch: ProfilePatch) => void | Promise<void>;
    onConfigureZapret: () => void;
    onOpenSettings: (tab: "zapret" | "telegram") => void;
    onOpenActivity: () => void;
    onOpenTelegramProxy: () => void | Promise<void>;
  } = $props();

  let powerOperation = $state<PowerOperation | null>(null);

  const partial = $derived(
    (appState.zapret.state === "running" && appState.tgWs.state === "error") ||
    (appState.tgWs.state === "running" && appState.zapret.state === "error")
  );
  const headline = $derived.by(() => {
    if (testStopping) return $t("test.stoppingTitle");
    if (testing) return $t("common.testing");
    if (powerOperation === "start" || appState.status === "starting") return $t("home.startingServices");
    if (powerOperation === "stop" || appState.status === "stopping") return $t("common.stopping");
    if (partial) return $t("home.partial");
    if (appState.status === "error") return $t("home.failed");
    return $t(appState.status === "on" ? "home.on" : "home.off");
  });
  const hint = $derived.by(() => {
    if (!activeProfile) return $t("settings.noProfile");
    if (partial || appState.status === "error") return $t("home.errorHint");
    if (powerOperation || appState.status !== "off" || testing) return "";
    if (activeProfile.zapretEnabled && !zapretConfigured && !activeProfile.tgWsEnabled) return $t("engine.configureHint");
    const zapret = activeProfile.zapretEnabled && zapretConfigured;
    if (zapret && activeProfile.tgWsEnabled) return $t("home.startBoth");
    if (zapret) return $t("home.startZapret");
    if (activeProfile.tgWsEnabled) return $t("home.startProxy");
    return $t("power.selectService");
  });
</script>

<section class="home-screen">
  <h2 class="screen-title" data-window-drag>{$t("home.title")}</h2>
  <div class="home-hero" class:waves-idle={appState.status === "off" && !running && !testing && !busy && !powerOperation}>
    <div aria-live="polite">
      {#key headline}
        <div class="home-hero-copy">
          <h3>{headline}</h3>
          {#if hint}<p>{hint}</p>{/if}
        </div>
      {/key}
    </div>
    <HomePowerButton {running} {busy} bind:operation={powerOperation} starting={waitingToStart || appState.status === "starting"} stopping={appState.status === "stopping"} disabled={powerDisabled} blockedLabel={testing ? $t(testStopping ? "common.stopping" : "common.testing") : undefined} onToggle={onTogglePower} />
  </div>

  {#if activeProfile}
    <div class="home-services">
      <HomeServiceCard
        kind="zapret"
        title="Zapret"
        subtitle={zapretConfigured && selectedPreset
          ? (activeEngine === "zapret2" ? "Zapret 2" : "Classic") + " · " + selectedPreset.name
          : $t("engine.configureHint")}
        subtitleTitle={selectedPreset?.relativePath}
        selected={activeProfile.zapretEnabled}
        locked={serviceConfigLocked}
        state={testStopping ? "stopping" : appState.zapret.state}
        testing={testing && !testStopping}
        needsSetup={!zapretConfigured}
        onSetup={onConfigureZapret}
        onSettings={() => onOpenSettings("zapret")}
        onToggle={(zapretEnabled) => { void onUpdateProfile({ zapretEnabled }); }}
      >
        {#snippet actions()}
          <button type="button" class="icon-button service-shortcut" title={$t("common.logs")} aria-label={$t("common.logs")} onclick={onOpenActivity}><FileText size={16} /></button>
        {/snippet}
      </HomeServiceCard>

      <HomeServiceCard
        kind="telegram"
        title={$t("home.proxy")}
        subtitle={activeProfile.tgWsHost + ":" + activeProfile.tgWsPort}
        selected={activeProfile.tgWsEnabled}
        locked={serviceConfigLocked}
        state={appState.tgWs.state}
        onSettings={() => onOpenSettings("telegram")}
        onToggle={(tgWsEnabled) => { void onUpdateProfile({ tgWsEnabled }); }}
      >
        {#snippet actions()}
          {#if tgProxyLink}
            <button type="button" class="secondary-button compact-button" onclick={onOpenTelegramProxy}>
              <Send size={15} /> {$t("service.telegram")}
            </button>
          {/if}
        {/snippet}
      </HomeServiceCard>
    </div>
  {/if}
</section>
