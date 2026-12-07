<script lang="ts">
  import type { ComponentProps } from "svelte";
  import { Cpu, FolderOpen, RotateCw } from "@lucide/svelte";
  import type { Diagnostics, FlowsealOptions, Preset, Profile, ZapretEngine } from "$lib/api/types";
  import FlowsealSettings from "$lib/features/network-test/FlowsealSettings.svelte";
  import PresetDropdown from "$lib/components/PresetDropdown.svelte";
  import TelegramSettings from "$lib/features/settings/TelegramSettings.svelte";
  import { t } from "$lib/stores/i18n";

  let {
    section,
    activeProfile,
    activeEngine,
    enginePresets,
    showHiddenPresets,
    serviceConfigLocked,
    diagnostics,
    tgProxySecret,
    onUpdateProfile,
    onSaveFlowseal,
    onBeginEngineChange,
    onConfigureZapret,
    onOpenResources,
    onRescanPresets,
    onAddCustomRoot
  }: {
    section: "zapret" | "telegram";
    activeProfile: Profile | null;
    activeEngine: ZapretEngine | null;
    enginePresets: Preset[];
    showHiddenPresets: boolean;
    serviceConfigLocked: boolean;
    diagnostics: Diagnostics | null;
    tgProxySecret: string;
    onUpdateProfile: ComponentProps<typeof TelegramSettings>["onUpdate"];
    onSaveFlowseal: (engine: ZapretEngine, options: FlowsealOptions) => Promise<void>;
    onBeginEngineChange: () => void;
    onConfigureZapret: () => void;
    onOpenResources: () => void | Promise<void>;
    onRescanPresets: () => void | Promise<void>;
    onAddCustomRoot: () => void | Promise<void>;
  } = $props();
</script>

{#if activeProfile && section === "zapret"}
  <section class="settings-card">
    <h3>{$t("settings.zapretTab")}</h3>
    <label class="check-row">
      <input
        type="checkbox"
        checked={activeProfile.zapretEnabled}
        disabled={serviceConfigLocked}
        onchange={(event) => onUpdateProfile({ zapretEnabled: event.currentTarget.checked })}
      />
      {$t("zapret.enablePower")}
    </label>
    <div class="engine-inline-card">
      <span>
        <small>{$t("engine.title")}</small>
        <strong>{activeEngine === "zapret2" ? "Zapret 2" : activeEngine === "classic" ? "Zapret Classic" : $t("engine.notConfigured")}</strong>
      </span>
      <button class="secondary-button compact-button" type="button" disabled={serviceConfigLocked} onclick={onBeginEngineChange}>
        {$t("engine.change")}
      </button>
    </div>
    {#if activeEngine}
      <div class="field-group">
        <span>{$t("zapret.preset")}</span>
        <PresetDropdown
          presets={enginePresets.filter((preset) => showHiddenPresets || !preset.hidden)}
          selectedId={activeProfile.zapretPresetId}
          disabled={serviceConfigLocked}
          emptyText={$t("zapret.noPresetsFolder")}
          onSelect={(presetId) => onUpdateProfile({ zapretPresetId: presetId })}
        />
      </div>
      <FlowsealSettings engine={activeEngine} locked={serviceConfigLocked} onSave={onSaveFlowseal} embedded />
    {:else}
      <button class="primary-button" type="button" onclick={onConfigureZapret}>
        <Cpu size={16} /> {$t("engine.configure")}
      </button>
    {/if}
    {#if activeEngine && enginePresets.length === 0}
      <div class="empty-callout">
        <span>{$t("zapret.noPresets")}</span>
        <button class="secondary-button" type="button" disabled={!diagnostics} onclick={onOpenResources}>
          <FolderOpen size={16} /> {$t("zapret.openFolder")}
        </button>
      </div>
    {/if}
    <button class="secondary-button" type="button" onclick={onRescanPresets}>
      <RotateCw size={16} /> {$t("zapret.rescan")}
    </button>
    <button class="secondary-button" type="button" onclick={onAddCustomRoot}>
      <FolderOpen size={16} /> {$t("zapret.addCustom")}
    </button>
  </section>

{:else if activeProfile}
  <TelegramSettings
    profile={activeProfile}
    locked={serviceConfigLocked}
    secretPreview={tgProxySecret}
    onUpdate={onUpdateProfile}
  />
{:else}
  <section class="settings-card">
    <h3>{$t(section === "zapret" ? "settings.zapretTab" : "settings.telegramTab")}</h3>
    <p class="muted-text">{$t("settings.noProfile")}</p>
  </section>
{/if}
