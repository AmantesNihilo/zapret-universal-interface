<script lang="ts">
  import { RotateCw } from "@lucide/svelte";
  import BackgroundSetting from "./BackgroundSetting.svelte";
  import AccentColorDialog from "./AccentColorDialog.svelte";
  import { normalizeAccentHex } from "$lib/shared/lib/accentColor";
  import OptionDropdown, { type DropdownOption } from "$lib/components/OptionDropdown.svelte";
  import type { Settings, UpdateCheck } from "$lib/api/types";
  import { settings } from "$lib/stores/settings";
  import { t } from "$lib/stores/i18n";

  let {
    appVersion,
    updateInfo,
    updateChecking,
    updateError,
    updateLastChecked,
    updateManualChecked,
    updateInstalling,
    updateQueued = false,
    onUpdateSettings,
    onOpenUpdate,
    onCheckUpdates
  }: {
    appVersion: string;
    updateInfo: UpdateCheck | null;
    updateChecking: boolean;
    updateError: string | null;
    updateLastChecked: number;
    updateManualChecked: boolean;
    updateInstalling: boolean;
    updateQueued?: boolean;
    onUpdateSettings: (patch: Partial<Settings>) => void | Promise<void>;
    onOpenUpdate?: () => void;
    onCheckUpdates: () => void | Promise<void>;
  } = $props();

  const themeOptions = $derived.by((): DropdownOption[] => [
    { value: "dark", label: $t("theme.dark"), hint: $t("theme.darkHint") },
    { value: "oled", label: $t("theme.oled"), hint: $t("theme.oledHint") },
    { value: "light", label: $t("theme.light"), hint: $t("theme.lightHint") },
    { value: "system", label: $t("theme.system"), hint: $t("theme.systemHint") }
  ]);
  const languageOptions = $derived.by((): DropdownOption[] => [
    { value: "ru", label: $t("language.ru"), hint: $t("language.ruHint") },
    { value: "en", label: $t("language.en"), hint: $t("language.enHint") }
  ]);
  const minimizeOptions = $derived.by((): DropdownOption[] => [
    { value: "taskbar", label: $t("minimize.taskbar"), hint: $t("minimize.taskbarHint") },
    { value: "tray", label: $t("minimize.tray"), hint: $t("minimize.trayHint") }
  ]);
  let customEditor = $state<string | null>(null);
  const customAccent = $derived(normalizeAccentHex($settings.customAccent));
  const currentAccent = $derived($settings.accent === "custom" && !customAccent ? "coral" : $settings.accent);
  const accentOptions = $derived.by((): DropdownOption[] => [
    { value: "coral", label: $t("accent.coral"), color: "#ff8860" },
    { value: "cyan", label: $t("accent.cyan"), color: "#25c7d9" },
    { value: "teal", label: $t("accent.teal"), color: "#19d3b5" },
    { value: "green", label: $t("accent.green"), color: "#48c774" },
    { value: "lime", label: $t("accent.lime"), color: "#a3e635" },
    { value: "blue", label: $t("accent.blue"), color: "#4c8df6" },
    { value: "violet", label: $t("accent.violet"), color: "#8b5cf6" },
    { value: "pink", label: $t("accent.pink"), color: "#ec5ead" },
    { value: "red", label: $t("accent.red"), color: "#ef5b5b" },
    { value: "orange", label: $t("accent.orange"), color: "#f97316" },
    { value: "amber", label: $t("accent.amber"), color: "#e5ae38" },
    { value: "custom", label: $t("accent.custom"), color: customAccent ?? "#ff8860", hint: customAccent ?? undefined }
  ]);

  function changeAccent(accent: string) {
    if (accent === "custom") {
      customEditor = customAccent ?? normalizeAccentHex(accentOptions.find((item) => item.value === currentAccent)?.color) ?? "#FF8860";
      return;
    }
    return onUpdateSettings({ accent });
  }
</script>

<section class="settings-card general-settings-card">
  <h3>{$t("settings.general")}</h3>
  <div class="setting-dropdown-row">
    <span id="setting-theme">{$t("settings.theme")}</span>
    <OptionDropdown
      labelledBy="setting-theme"
      options={themeOptions}
      value={$settings.theme}
      onChange={(theme) => onUpdateSettings({ theme: theme as Settings["theme"] })}
    />
  </div>
  <BackgroundSetting />
  <div class="setting-dropdown-row">
    <span id="setting-language">{$t("settings.language")}</span>
    <OptionDropdown
      labelledBy="setting-language"
      options={languageOptions}
      value={$settings.language}
      onChange={(language) => onUpdateSettings({ language })}
    />
  </div>
  <div class="settings-subsection minimize-settings">
    <div>
      <strong>{$t("minimize.settingsTitle")}</strong>
      <span>{$t("minimize.settingsHint")}</span>
    </div>
    <div class="setting-dropdown-row">
      <span id="setting-defaultAction">{$t("minimize.defaultAction")}</span>
      <OptionDropdown
        labelledBy="setting-defaultAction"
        options={minimizeOptions}
        value={$settings.minimizeBehavior}
        onChange={(minimizeBehavior) => onUpdateSettings({
          minimizeBehavior: minimizeBehavior as Settings["minimizeBehavior"]
        })}
      />
    </div>
    <label class="check-row">
      <input
        type="checkbox"
        checked={$settings.minimizeDontAsk}
        onchange={(event) => onUpdateSettings({ minimizeDontAsk: event.currentTarget.checked })}
      />
      {$t("minimize.dontAsk")}
    </label>
  </div>
  <div class="setting-dropdown-row">
    <span id="setting-accent">{$t("settings.accent")}</span>
    <OptionDropdown
      labelledBy="setting-accent"
      options={accentOptions}
      value={currentAccent}
      onChange={changeAccent}
    />
  </div>
  <label class="check-row">
    <input
      type="checkbox"
      checked={$settings.startWithWindows}
      onchange={(event) => onUpdateSettings({ startWithWindows: event.currentTarget.checked })}
    />
    {$t("settings.startWithWindows")}
  </label>
  <label class="check-row startup-tray-option" class:disabled={!$settings.startWithWindows}>
    <input
      type="checkbox"
      checked={$settings.startWithWindowsInTray}
      disabled={!$settings.startWithWindows}
      onchange={(event) => onUpdateSettings({ startWithWindowsInTray: event.currentTarget.checked })}
    />
    <span>
      {$t("settings.startWithWindowsInTray")}
      <small>{$t("settings.startWithWindowsInTrayHint")}</small>
    </span>
  </label>
  <label class="check-row">
    <input
      type="checkbox"
      checked={$settings.autoStartActiveProfileOnLaunch}
      onchange={(event) => onUpdateSettings({ autoStartActiveProfileOnLaunch: event.currentTarget.checked })}
    />
    {$t("settings.autoStart")}
  </label>
  <label class="check-row">
    <input
      type="checkbox"
      checked={$settings.checkUpdatesOnLaunch}
      onchange={(event) => onUpdateSettings({ checkUpdatesOnLaunch: event.currentTarget.checked })}
    />
    {$t("settings.checkUpdatesOnLaunch")}
  </label>
</section>

{#if customEditor}
  <AccentColorDialog initialColor={customEditor}
    onApply={(color) => onUpdateSettings({ accent: "custom", customAccent: color })}
    onClose={() => (customEditor = null)} />
{/if}

<section class="settings-card update-card">
    <div>
      <h3>{$t("update.title")}</h3>
      <p class="muted-text">{$t("update.current", { version: appVersion })}</p>
      <span>
        {#if updateQueued}
          {$t("update.queued")}
        {:else if updateInstalling}
          {$t("update.installing")}
        {:else if updateChecking}
          {$t("update.checking")}
        {:else if updateError}
          {$t("update.failed")}: {updateError}
        {:else if updateManualChecked && updateInfo && !updateInfo.updateAvailable}
          {$t("update.none", { version: updateInfo.currentVersion })}
        {:else if updateInfo?.updateAvailable}
          {$t("update.availableShort", { version: updateInfo.latestVersion ?? "" })}
        {:else}
          {$t("update.startupHint")}
        {/if}
      </span>
      {#if updateLastChecked > 0 && updateError}
        <small class="muted-text">{$t("update.lastSuccess", {
          time: new Date(updateLastChecked).toLocaleString($settings.language === "ru" ? "ru-RU" : "en-US")
        })}</small>
      {/if}
    </div>
    <div class="update-card-actions">
      {#if updateInfo?.updateAvailable && !updateError && onOpenUpdate}
        <button class="primary-button" type="button" disabled={updateChecking || updateInstalling} onclick={onOpenUpdate}>{$t("update.install")}</button>
      {/if}
      <button class="secondary-button" type="button" disabled={updateChecking || updateInstalling} onclick={onCheckUpdates}>
        <RotateCw size={16} /> {updateChecking ? $t("update.checking") : $t("update.check")}
      </button>
    </div>
</section>
