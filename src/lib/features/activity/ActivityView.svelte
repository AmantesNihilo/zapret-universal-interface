<script lang="ts">
  import type { LogLine, ZapretEngine } from "$lib/api/types";
  import LogViewer from "$lib/components/LogViewer.svelte";
  import { t } from "$lib/stores/i18n";

  let {
    source,
    lines,
    activeEngine,
    onSelectSource,
    onClear
  }: {
    source: "app" | "engine" | "tgWs";
    lines: LogLine[];
    activeEngine: ZapretEngine | null;
    onSelectSource: (source: "app" | "engine" | "tgWs") => void;
    onClear: () => void;
  } = $props();
</script>

<section class="redesign-activity">
  <h2 class="screen-title" data-window-drag>{$t("activity.title")}</h2>
  <nav class="screen-segments" aria-label={$t("activity.title")}>
    <button type="button" aria-current={source === "app" ? "page" : undefined} onclick={() => onSelectSource("app")}>App</button>
    <button type="button" aria-current={source === "engine" ? "page" : undefined} onclick={() => onSelectSource("engine")}>
      {activeEngine === "zapret2" ? "Zapret 2" : "Zapret"}
    </button>
    <button type="button" aria-current={source === "tgWs" ? "page" : undefined} onclick={() => onSelectSource("tgWs")}>Proxy</button>
  </nav>
  {#key source}
  <section class="activity-journal">
    <div class="activity-log-head">
      <h3>{$t("activity.journal", { source: source === "app" ? "App" : source === "engine" ? "Zapret" : "Proxy" })}</h3>
      <button class="secondary-button compact-button" type="button" disabled={lines.length === 0} onclick={onClear}>{$t("activity.clear")}</button>
    </div>
    <div class="activity-table-head" aria-hidden="true"><span>{$t("activity.time")}</span><span>{$t("activity.message")}</span></div>
    <LogViewer {lines} emptyText={$t("activity.channelEmpty")} />
  </section>
  {/key}
</section>
