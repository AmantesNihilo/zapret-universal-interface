<script lang="ts">
  import { fade, fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { motionDuration } from "$lib/uiActivity";
  import { ChevronDown, Cpu, Download, FileText, SlidersHorizontal, Upload, X } from "@lucide/svelte";
  import OptionDropdown, { type DropdownOption } from "$lib/components/OptionDropdown.svelte";
  import type { FlowsealTestMode, FlowsealOptions, Preset, TestResult, TestTargetConfig, ZapretEngine } from "$lib/api/types";
  import FlowsealSettings from "./FlowsealSettings.svelte";
  import EngineChoiceForm from "$lib/features/settings/EngineChoiceForm.svelte";
  import { scoreTone } from "./model";
  import TestSummary from "$lib/components/TestSummary.svelte";
  import { currentProgress, currentTargets, testAbortReason, testCancelled, testResults, testRunning, testStopping } from "$lib/stores/tests";
  import { t } from "$lib/stores/i18n";

  type TargetGroup = { service: string; targets: TestTargetConfig[] };

  let {
    activeEngine,
    flowsealMode,
    onFlowsealModeChange,
    engineTransition,
    serviceConfigLocked,
    launchDisabled,
    launching,
    zapretRunning,
    enginePresets,
    latestResult,
    displayedResults,
    effectiveTargets,
    targetGroups,
    realityExpanded,
    targetsExpanded,
    onChooseEngine,
    onSaveFlowseal,
    onBeginEngineChange,
    onExport,
    onImport,
    onDetails,
    onTestAll,
    onChoosePresets,
    onStop,
    onRealityExpandedChange,
    onTargetsExpandedChange,
    onEditTargets
  }: {
    activeEngine: ZapretEngine | null;
    flowsealMode: FlowsealTestMode;
    onFlowsealModeChange: (mode: FlowsealTestMode) => void;
    engineTransition: ZapretEngine | null;
    serviceConfigLocked: boolean;
    launchDisabled: boolean;
    launching: boolean;
    zapretRunning: boolean;
    enginePresets: Preset[];
    latestResult: TestResult | null;
    displayedResults: TestResult[];
    effectiveTargets: TestTargetConfig[];
    targetGroups: TargetGroup[];
    realityExpanded: boolean;
    targetsExpanded: boolean;
    onSaveFlowseal: (engine: ZapretEngine, options: FlowsealOptions) => Promise<void>;
    onChooseEngine: (engine: ZapretEngine) => void | Promise<void>;
    onBeginEngineChange: () => void;
    onExport: () => void | Promise<void>;
    onImport: () => void | Promise<void>;
    onDetails: (result: TestResult) => void;
    onTestAll: () => void | Promise<void>;
    onChoosePresets: () => void;
    onStop: () => void | Promise<void>;
    onRealityExpandedChange: (value: boolean) => void;
    onTargetsExpandedChange: (value: boolean) => void;
    onEditTargets: () => void;
  } = $props();

  const modeLabelId = $props.id();
  const flowsealModes = $derived<DropdownOption<FlowsealTestMode>[]>([
    { value: "standard", label: $t("test.flowsealStandard") },
    { value: "dpi", label: $t("test.flowsealDpi") }
  ]);
  const withFlowsealResults = $derived(displayedResults.some((result) => result.flowsealTest));
</script>

<section class="test-section">
  <header class="test-board-header" data-window-drag>
    <div>
      <h2 class="screen-title" data-window-drag>{$t("test.screenTitle")}</h2>
      {#if activeEngine}
        <div class="test-engine-caption" in:slide={{ duration: motionDuration(220), easing: cubicOut }}>
          <p class="muted-text">{activeEngine === "zapret2" ? "Zapret 2" : "Zapret Classic"} · {enginePresets.length} {$t("engine.presetsAvailable")}</p>
        </div>
      {/if}
    </div>
    {#if activeEngine}
      <button class="secondary-button compact-button" type="button" disabled={serviceConfigLocked} onclick={onBeginEngineChange} in:fade={{ duration: motionDuration(210) }}><Cpu size={15} /> {$t("engine.change")}</button>
    {/if}
  </header>
  <div class="test-workspace">
    {#if !activeEngine}
      <section class="settings-card engine-picker-panel engine-picker-inline" out:fly={{ y: -8, duration: motionDuration(160) }}>
        <header>
          <h3>{$t("engine.chooseTitle")}</h3>
          <p class="muted-text">{$t("engine.chooseText")}</p>
        </header>
        <EngineChoiceForm engine={null} locked={serviceConfigLocked} busy={engineTransition !== null} onSave={onChooseEngine} />
      </section>
    {:else}
      <div class="test-board-grid" in:fly={{ y: 12, delay: motionDuration(50), duration: motionDuration(245), easing: cubicOut }}>
        <div class="test-controls">
          <section class="settings-card test-progress-card">
            <h3>{$t("test.progressTitle")}</h3>
            <TestSummary
              {launching}
              running={$testRunning}
              stopping={$testStopping}
              cancelled={$testCancelled}
              abortReason={$testAbortReason}
              progress={$currentProgress}
              targets={$currentTargets}
              {latestResult}
            />
          </section>
          <section class="settings-card">
            <h3>{$t(launching || $testRunning || $testStopping ? "test.runControls" : "test.launchTitle")}</h3>
            {#if zapretRunning && !$testRunning}<small class="muted-text">{$t("test.stopZapretFirst")}</small>{/if}
            {#if activeEngine === "zapret2"}
              <div class="field-group">
                <span id={modeLabelId}>{$t("test.mode")}</span>
                <OptionDropdown options={flowsealModes} value={flowsealMode} labelledBy={modeLabelId}
                  disabled={launching || $testRunning || $testStopping} onChange={onFlowsealModeChange} />
                {#if flowsealMode === "dpi"}<small class="muted-text">{$t("test.flowsealDpiIpSet")}</small>{/if}
              </div>
            {/if}
            <div class="test-board-actions">
              {#if launching || $testRunning || $testStopping}
                <button class="secondary-button test-stop-action" type="button" disabled={!$testRunning || $testStopping} onclick={onStop}>
                  <X size={16} /> {$testStopping ? $t("test.stopping") : $t("test.stop")}
                </button>
              {:else}
                <button class="primary-button" type="button" disabled={launchDisabled || enginePresets.length === 0} onclick={onTestAll}>{$t("test.allPresets")}</button>
                <button class="secondary-button" type="button" disabled={launchDisabled || enginePresets.length === 0} onclick={onChoosePresets}>{$t("test.pickPresets")}</button>
              {/if}
            </div>
          </section>
          {#key activeEngine}
            <FlowsealSettings engine={activeEngine} locked={launchDisabled || launching || $testRunning || $testStopping} onSave={onSaveFlowseal} />
          {/key}
          {#if activeEngine === "zapret2"}
            <section class="settings-card test-board-targets">
              <h3>{$t("test.targets")}</h3>
              <p class="muted-text">{$t(flowsealMode === "dpi" ? "test.flowsealDpiTargets" : "test.flowsealStandardTargets")}</p>
            </section>
          {:else}
          <section class="settings-card test-board-targets">
            <div class="section-title-row">
              <div><h3>{$t("test.targets")}</h3><small class="muted-text">{$t("test.enabledCount", { count: effectiveTargets.filter((target) => target.enabled).length })}</small></div>
              <button class="icon-button" type="button" title={$t("test.editTargets")} aria-label={$t("test.editTargets")} disabled={$testRunning || $testStopping} onclick={onEditTargets}><SlidersHorizontal size={17} /></button>
            </div>
            {#if targetGroups.length > 0}
              <details open={targetsExpanded} ontoggle={(event) => onTargetsExpandedChange(event.currentTarget.open)}>
                <summary>{$t("common.details")} <ChevronDown size={14} /></summary>
                <ul>{#each targetGroups as group (group.service)}<li>{group.service} · {group.targets.filter((target) => target.enabled).length}/{group.targets.length}</li>{/each}</ul>
              </details>
            {/if}
          </section>
          {/if}
          <details class="test-caveat" open={realityExpanded} ontoggle={(event) => onRealityExpandedChange(event.currentTarget.open)}>
            <summary>{$t("test.realityTitle")}</summary>
            <p>{$t("test.realityText")}</p>
          </details>
        </div>
        <section class="test-board-results">
          <header class="section-title-row">
            <div><h3>{$t("test.recentResults")}</h3><small class="muted-text">{$t(withFlowsealResults ? "test.flowsealResults" : "test.scoreOutOf100")}</small></div>
            <div class="test-head-actions">
              <button class="icon-button" type="button" title={$t("test.export")} aria-label={$t("test.export")} disabled={$testRunning || $testStopping || $testResults.length === 0} onclick={onExport}><Download size={16} /></button>
              <button class="icon-button" type="button" title={$t("test.import")} aria-label={$t("test.import")} disabled={$testRunning || $testStopping} onclick={onImport}><Upload size={16} /></button>
            </div>
          </header>
          {#if displayedResults.length === 0}
            <p class="test-board-empty muted-text">{$t("test.noResults")}</p>
          {:else}
            <div class="test-board-table-head"><span>{$t("test.presetColumn")}</span><span>{$t(withFlowsealResults ? "common.ok" : "test.score")}</span></div>
            <ul class="test-board-rows">
              {#each displayedResults as result}
                <li>
                  <span title={result.presetName}>
                    {result.presetName}
                    {#if result.flowsealCombination}<small> · #{result.id.split("-").at(-1)}</small>{/if}
                  </span>
                  <strong class="semantic-chip" data-tone={scoreTone(result.score)}>{result.flowsealTest?.ok ?? (withFlowsealResults ? "—" : result.score)}</strong>
                  <button class="icon-button" type="button" title={$t("test.details")} aria-label={$t("test.details") + ": " + result.presetName} onclick={() => onDetails(result)}><FileText size={17} /></button>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      </div>
    {/if}
  </div>
</section>
