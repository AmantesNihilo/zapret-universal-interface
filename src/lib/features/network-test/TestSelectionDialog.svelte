<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { Check, RotateCw, X } from "@lucide/svelte";
  import FlowsealOptionFields from "./FlowsealOptionFields.svelte";
  import { flowsealAxes, flowsealDefaults, flowsealVariantCount } from "./flowsealRun";
  import { settings } from "$lib/stores/settings";
  import { commands } from "$lib/api/commands";
  import { untrack } from "svelte";
  import type { FlowsealAxis, FlowsealTestMode, FlowsealTestLaunch, FlowsealOptions, ZapretEngine, Preset } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let {
    open = false,
    search = "",
    presets = [],
    allPresets = [],
    engine = null,
    flowsealMode = "standard",
    launching = false,
    error = null,
    selectedIds = [],
    onSearchChange,
    onToggle,
    onSelectAll,
    onStart,
    onClose
  }: {
    open?: boolean;
    search?: string;
    presets?: Preset[];
    allPresets?: Preset[];
    engine?: ZapretEngine | null;
    flowsealMode?: FlowsealTestMode;
    launching?: boolean;
    error?: string | null;
    selectedIds?: string[];
    onSearchChange: (value: string) => void;
    onToggle: (presetId: string) => void;
    onSelectAll: () => void;
    onStart: (launch?: FlowsealTestLaunch) => void | Promise<void>;
    onClose: () => void;
  } = $props();

  let draft = $state<FlowsealOptions>({ ...flowsealDefaults });
  let axes = $state<FlowsealAxis[]>([]);
  let expanded = $state(false);
  let fakes = $state<string[]>([]);
  let filesReady = $state(false);
  let fileError = $state("");
  const dpi = $derived(engine === "zapret2" && flowsealMode === "dpi");
  const availableAxes = $derived(engine ? flowsealAxes(engine).filter((axis) => !dpi || axis !== "ipSet") : []);
  const selected = $derived(allPresets.filter((preset) => selectedIds.includes(preset.id)));
  const supported = $derived(selected.filter((preset) =>
    preset.engine === "zapret2" || preset.presetVersion?.startsWith("flowseal/")
  ).length);
  const runCount = $derived(selected.length - supported + supported * flowsealVariantCount(draft, axes, fakes.length));
  const axisLabels = $derived<Record<FlowsealAxis, string>>({
    gameFilter: "GameFilter",
    ipSet: "IPSet",
    youtubeWs: "YouTube WS",
    discordFake: $t("flowseal.discord"),
    gameFake: $t("flowseal.game")
  });

  $effect(() => {
    if (!open || !engine) return;
    draft = untrack(() => ({ ...($settings.flowseal?.[engine] ?? flowsealDefaults) }));
    axes = [];
    fakes = [];
    filesReady = false;
    fileError = "";
    expanded = false;
    let mounted = true;
    commands.getFlowsealFakeFiles(engine).then(
      (files) => { if (mounted) { fakes = files; filesReady = true; } },
      (reason) => { if (mounted) fileError = String(reason); }
    );
    return () => { mounted = false; };
  });

  function start() {
    const options = { ...draft, tcpPorts: draft.tcpPorts.trim(), udpPorts: draft.udpPorts.trim() };
    return onStart(supported ? { options, axes: [...axes] } : undefined);
  }
</script>

{#if open}
  <DesktopDialog variant="workflow-dialog test-selection-panel" label={$t("test.choosePresets")} busy={launching} {onClose}>
    <header class="dialog-header">
      <div>
        <h3>{$t("test.choosePresets")}</h3>
        <p>{$t("test.selectedCount", { count: selectedIds.length })}</p>
      </div>
      <button class="icon-button" type="button" disabled={launching} onclick={onClose} title={$t("common.close")}>
        <X size={18} />
      </button>
    </header>
    <div class="dialog-body preset-dialog-body" data-dropdown-viewport>
      <label class="modal-search">
        {$t("common.search")}
        <input
          data-dialog-focus
          value={search}
          placeholder={$t("presets.search")}
          oninput={(event) => onSearchChange(event.currentTarget.value)}
        />
      </label>
      {#if engine && supported > 0}
        <section class="settings-card launch-options">
          <button class="secondary-button" type="button" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
            {$t("flowseal.testLaunch")}
          </button>
          {#if expanded}
            <p class="muted-text">{$t("flowseal.testHint")}</p>
            <FlowsealOptionFields bind:draft {engine} {fakes} disabled={launching} forceAnyIpSet={dpi} showAllPorts={axes.includes("gameFilter")} />
            <div class="combination-controls">
              <button class="secondary-button" type="button" disabled={!filesReady || launching}
                aria-pressed={axes.length === availableAxes.length}
                onclick={() => (axes = axes.length === availableAxes.length ? [] : availableAxes)}>
                {axes.length === availableAxes.length ? $t("flowseal.clearCombinations") : $t("flowseal.allCombinations")}
              </button>
              <div class="combination-axes" role="group" aria-label={$t("flowseal.axes")}>
                {#each availableAxes as axis (axis)}
                  <label>
                    <input type="checkbox" value={axis} bind:group={axes}
                      disabled={launching || (!filesReady && (axis === "discordFake" || axis === "gameFake"))} />
                    {axisLabels[axis]}
                  </label>
                {/each}
              </div>
            </div>
            {#if fileError}<p role="alert">{fileError}</p>{/if}
          {/if}
          {#if supported < selected.length}<p class="muted-text">{$t("flowseal.customPresetHint")}</p>{/if}
        </section>
      {/if}
      {#if supported === 0 && selected.length > 0}
        <p class="muted-text">{$t("flowseal.customPresetHint")}</p>
      {/if}
      <div class="test-preset-picker">
        {#if presets.length === 0}<p class="workflow-empty">{$t("presets.noMatch")}</p>{/if}
        {#each presets as preset (preset.id)}
          <button
            class:active={selectedIds.includes(preset.id)}
            aria-pressed={selectedIds.includes(preset.id)}
            type="button"
            onclick={() => onToggle(preset.id)}
          >
            <span class="picker-check">
              {#if selectedIds.includes(preset.id)}<Check size={14} />{/if}
            </span>
            <span>
              <strong>{preset.name}</strong>
              <small>{preset.relativePath}</small>
            </span>
          </button>
        {/each}
      </div>
    </div>
    <footer class="dialog-footer">
      {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}
      {#if runCount > 100}<small class="muted-text">{$t("flowseal.largeRun")}</small>{/if}
      <div class="modal-action-row">
        <button class="secondary-button" type="button" disabled={presets.length === 0} onclick={onSelectAll}>
          {$t("test.selectAll")}
        </button>
        <button class="primary-button" type="button" disabled={selected.length === 0 || launching} onclick={start}>
          <RotateCw size={16} /> {$t("test.startSelected", { count: runCount.toLocaleString() })}
        </button>
      </div>
    </footer>
  </DesktopDialog>
{/if}

<style>
  .launch-options { display: grid; gap: 10px; padding: 12px; }
  .launch-options p { margin: 0; }
  .launch-options > button { justify-self: start; }
  .combination-controls { display: grid; justify-items: start; gap: 8px; }
  .combination-axes { display: flex; flex-wrap: wrap; gap: 6px 14px; }
  .combination-axes label { display: inline-flex; align-items: center; gap: 6px; }
  .preset-dialog-body { display: flex; flex-direction: column; overflow-y: auto; }
  .preset-dialog-body > * { flex: 0 0 auto; }
  .preset-dialog-body :global(.test-preset-picker) { min-height: 145px; max-height: 270px; }
</style>
