<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "$lib/stores/i18n";
  import type { SettingsTab } from "./types";

  let { tab, children, onTabChange }: {
    tab: SettingsTab;
    children: Snippet;
    onTabChange: (tab: SettingsTab) => void;
  } = $props();

  const sections = [
    { id: "general", label: "settings.general" },
    { id: "zapret", label: "settings.zapretTab" },
    { id: "telegram", label: "settings.telegramTab" }
  ] as const;
</script>

<section class="redesign-settings">
  <h2 class="screen-title" data-window-drag>{$t("common.settings")}</h2>
  <nav class="screen-segments" aria-label={$t("common.settings")}>
    {#each sections as section (section.id)}
      <button type="button" aria-current={tab === section.id ? "page" : undefined} onclick={() => onTabChange(section.id)}>
        {$t(section.label)}
      </button>
    {/each}
  </nav>
  {#key tab}
  <div class="redesign-settings-body">
    {@render children()}
  </div>
  {/key}
</section>
