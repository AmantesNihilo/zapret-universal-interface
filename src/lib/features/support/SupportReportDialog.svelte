<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { Clipboard, RotateCw, Shield, X } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";

  let {
    open = false,
    appVersion,
    reportText = "",
    copied = false,
    busy = false,
    error = null,
    getReport,
    onCopy,
    onRefresh,
    onClose
  }: {
    open?: boolean;
    appVersion: string;
    reportText?: string;
    copied?: boolean;
    busy?: boolean;
    error?: string | null;
    getReport: () => string;
    onRefresh: () => Promise<void>;
    onCopy: () => void | Promise<void>;
    onClose: () => void;
  } = $props();
</script>

{#if open}
  <DesktopDialog variant="about-panel report-panel" label={$t("report.title")} {onClose} {busy}>
    <header>
      <div>
        <h3>{$t("report.title")}</h3>
        <p>ZUI {appVersion}</p>
      </div>
      <button class="icon-button" type="button" disabled={busy} onclick={onClose} title={$t("common.close")}>
        <X size={18} />
      </button>
    </header>
    <p class="report-privacy"><Shield size={17} /> {$t("report.privacy")}</p>
    <textarea readonly rows="18" aria-label={$t("report.title")} value={reportText || getReport()}></textarea>
    {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}
    <footer class="redesign-dialog-actions">
      <button class="secondary-button" type="button" disabled={busy} onclick={onRefresh}><RotateCw size={16} /> {$t("report.refresh")}</button>
      <button class="primary-button" type="button" disabled={busy} onclick={onCopy}><Clipboard size={16} /> {copied ? $t("report.copied") : $t("report.copy")}</button>
    </footer>
  </DesktopDialog>
{/if}
