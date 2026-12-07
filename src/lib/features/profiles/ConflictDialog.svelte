<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { AlertTriangle } from "@lucide/svelte";
  import type { ConflictProcess } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let {
    conflicts = [],
    error = null,
    busy = false,
    onCancel,
    onIgnore,
    onKillAndStart
  }: {
    conflicts?: ConflictProcess[];
    error?: string | null;
    busy?: boolean;
    onCancel: () => void;
    onIgnore: () => void | Promise<void>;
    onKillAndStart: () => void | Promise<void>;
  } = $props();
</script>

{#if conflicts.length > 0}
  <DesktopDialog variant="conflict-panel" label={$t("conflicts.title")} onClose={onCancel} backdropClose={false} {busy}>
    <header class="conflict-heading">
      <span class="workflow-warning-mark"><AlertTriangle size={20} /></span>
      <div><h3>{$t("conflicts.title")}</h3>
      <p>{$t("conflicts.text")}</p>
      </div>
    </header>
    <div class="conflict-list">
      {#each conflicts as process (process.pid)}
        <div class="conflict-row">
          <strong>{process.image}</strong>
          <span>PID {process.pid}{process.title ? ` - ${process.title}` : ""}</span>
        </div>
      {/each}
    </div>
    {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}
    <div class="conflict-actions">
      <button class="secondary-button" type="button" disabled={busy} onclick={onCancel}>
        {$t("common.cancel")}
      </button>
      <button class="secondary-button" type="button" disabled={busy} onclick={onIgnore}>
        {$t("common.ignore")}
      </button>
      <button class="primary-button" type="button" disabled={busy} onclick={onKillAndStart}>
        {$t("conflicts.killStart")}
      </button>
    </div>
  </DesktopDialog>
{/if}
