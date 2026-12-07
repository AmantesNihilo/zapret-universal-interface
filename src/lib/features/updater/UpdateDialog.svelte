<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { Download, ExternalLink, X } from "@lucide/svelte";
  import type { UpdateCheck, UpdateProgress } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let {
    open = false,
    info = null,
    installing = false,
    progress = null,
    error = null,
    onClose,
    onOpenRelease,
    onOpenPortable,
    onInstall
  }: {
    open?: boolean;
    info?: UpdateCheck | null;
    installing?: boolean;
    progress?: UpdateProgress | null;
    error?: string | null;
    onClose: () => void;
    onOpenRelease: () => void | Promise<void>;
    onOpenPortable: () => void | Promise<void>;
    onInstall: (onExit?: boolean) => void | Promise<void>;
  } = $props();

  function formatBytes(bytes?: number | null) {
    if (!bytes || bytes <= 0) return "";
    const units = ["B", "KB", "MB", "GB"];
    let size = bytes;
    let unit = 0;
    while (size >= 1024 && unit < units.length - 1) {
      size /= 1024;
      unit += 1;
    }
    return `${size.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
  }

  const percent = $derived(progress?.total ? Math.min(100, 100 * progress.downloaded / progress.total) : null);
  const phase = $derived(progress?.phase === "verifying" ? "update.verifying"
    : progress?.phase === "installing" ? "update.restarting" : "update.installing");
</script>

{#if installing}
  <DesktopDialog variant="update-progress-panel" label={$t("update.progressTitle")} busy backdropClose={false}>
    <div class="update-progress-content" role="status" aria-live="polite">
      <h3>{$t("update.progressTitle")}</h3>
      <p>{$t("update.progressHint")}</p>
      <progress max="100" value={percent ?? undefined} aria-label={$t(phase)}></progress>
      <div class="update-progress-meta">
        <span>{$t(phase)}</span>
        {#if progress?.total}<span>{formatBytes(progress.downloaded)} / {formatBytes(progress.total)}</span>{/if}
      </div>
    </div>
  </DesktopDialog>
{:else if open && info}
  <DesktopDialog variant="about-panel update-panel" label={$t("update.available")} {onClose} busy={installing}>
    <header>
      <div class="about-mark" aria-hidden="true">
        <img src="/zui-icon.png" alt="" />
      </div>
      <div>
        <h3>{$t("update.available")}</h3>
        <p>
          {$t("update.versionLine", {
            current: info.currentVersion,
            latest: info.latestVersion ?? ""
          })}
        </p>
      </div>
      <button class="icon-button" type="button" disabled={installing} onclick={onClose} title={$t("update.later")}>
        <X size={18} />
      </button>
    </header>

    <section class="update-summary">
      <div>
        <strong>{info.releaseName ?? `ZUI ${info.latestVersion ?? ""}`}</strong>
        <span>
          {#if info.distribution === "portable"}
            {$t("update.portableText")}
          {:else if info.distribution === "development"}
            {$t("update.developmentText")}
          {:else if info.canInstall}
            {$t("update.installedText")}
          {:else}
            {$t("update.noInstaller")}
          {/if}
        </span>
      </div>
      {#if info.installerAsset || info.portableAsset}
        <div class="update-assets">
          {#if info.installerAsset}
            <span>{info.installerAsset.name} {formatBytes(info.installerAsset.size)}</span>
          {/if}
          {#if info.portableAsset}
            <span>{info.portableAsset.name} {formatBytes(info.portableAsset.size)}</span>
          {/if}
        </div>
      {/if}
    </section>

    {#if info.releaseNotes}
      <pre class="update-notes">{info.releaseNotes}</pre>
    {/if}

    {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}
    <div class="update-actions">
      <button class="secondary-button" type="button" disabled={installing} onclick={onClose}>
        {$t("update.later")}
      </button>
      <button
        class="secondary-button"
        type="button"
        disabled={installing || (!info.releaseUrl && !info.portableAsset)}
        onclick={info.distribution === "portable" ? onOpenPortable : onOpenRelease}
      >
        <ExternalLink size={16} /> {$t("update.openRelease")}
      </button>
      {#if info.canInstall}
        <button class="secondary-button" type="button" onclick={() => onInstall(true)}>{$t("update.onExit")}</button>
        <button class="primary-button" type="button" onclick={() => onInstall(false)}>
          <Download size={16} /> {installing ? $t("update.installing") : $t("update.install")}
        </button>
      {/if}
    </div>
  </DesktopDialog>
{/if}

<style>
  :global(.desktop-dialog.update-progress-panel) { width: min(470px, calc(100vw - 32px)); padding: 24px; outline: none; }
  h3 { margin: 0; font-size: 22px; }
  p { margin: 6px 0 18px; color: var(--muted); }
  progress { display: block; width: 100%; height: 8px; accent-color: var(--accent); }
  progress[value] { appearance: none; }
  progress[value]::-webkit-progress-bar { border-radius: 999px; background: var(--panel-2); }
  progress[value]::-webkit-progress-value { border-radius: 999px; background: var(--accent); }
  .update-progress-meta { display: flex; justify-content: space-between; gap: 12px; margin-top: 8px; color: var(--muted); }
</style>
