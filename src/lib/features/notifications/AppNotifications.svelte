<script lang="ts">
  import { AlertTriangle, X } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";

  let {
    error = null,
    abortReason = null,
    onCloseError
  }: {
    error?: string | null;
    abortReason?: string | null;
    onCloseError: () => void;
  } = $props();

  let dismissedAbort = $state<string | null>(null);
  $effect(() => { if (!abortReason) dismissedAbort = null; });
</script>

<div class="notification-region">
{#if error}
  <div role="alert">
    <article class="app-notification notification-error">
      <span class="notification-icon" aria-hidden="true"><AlertTriangle size={18} /></span>
      <div class="notification-content">
        <strong>{$t("common.error")}</strong>
        <p>{error}</p>
      </div>
      <button class="notification-close" type="button" onclick={onCloseError} aria-label={$t("common.close")} title={$t("common.close")}>
        <X size={15} />
      </button>
    </article>
  </div>
{/if}

{#if abortReason && dismissedAbort !== abortReason}
  <div role="alert">
    <article class="app-notification notification-warning">
      <span class="notification-icon" aria-hidden="true"><AlertTriangle size={18} /></span>
      <div class="notification-content">
        <strong>{$t("test.abortedTitle")}</strong>
        <p>{abortReason === "processExited" ? $t("test.processExitedExternal") : $t("test.abortedGeneric")}</p>
      </div>
      <button class="notification-close" type="button" onclick={() => (dismissedAbort = abortReason)} aria-label={$t("common.close")} title={$t("common.close")}>
        <X size={15} />
      </button>
    </article>
  </div>
{/if}


</div>
