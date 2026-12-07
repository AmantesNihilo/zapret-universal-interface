<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { ChevronDown, Minus, X } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";

  let {
    open = false,
    remember = false,
    error = null,
    onRememberChange,
    onChoose,
    onClose
  }: {
    open?: boolean;
    remember?: boolean;
    error?: string | null;
    onRememberChange: (value: boolean) => void;
    onChoose: (behavior: "tray" | "taskbar") => void | Promise<void>;
    onClose: () => void;
  } = $props();
</script>

{#if open}
  <DesktopDialog variant="workflow-dialog minimize-choice-panel" label={$t("minimize.title")} {onClose} backdropClose={false}>
    <header class="dialog-header">
      <div>
        <h3>{$t("minimize.title")}</h3>
        <p>{$t("minimize.text")}</p>
      </div>
      <button class="icon-button" type="button" onclick={onClose} title={$t("common.close")}>
        <X size={18} />
      </button>
    </header>
    <div class="dialog-body minimize-choice-grid">
      <button type="button" onclick={() => onChoose("taskbar")}>
        <span class="minimize-choice-icon"><Minus size={20} /></span>
        <span>
          <strong>{$t("minimize.taskbar")}</strong>
          <small>{$t("minimize.taskbarHint")}</small>
        </span>
      </button>
      <button type="button" onclick={() => onChoose("tray")}>
        <span class="minimize-choice-icon"><ChevronDown size={20} /></span>
        <span>
          <strong>{$t("minimize.tray")}</strong>
          <small>{$t("minimize.trayHint")}</small>
        </span>
      </button>
    </div>
    <footer class="dialog-footer minimize-choice-footer">
      {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}
      <label class="check-row">
        <input
          type="checkbox"
          checked={remember}
          onchange={(event) => onRememberChange(event.currentTarget.checked)}
        />
        {$t("minimize.dontAsk")}
      </label>
    </footer>
  </DesktopDialog>
{/if}
