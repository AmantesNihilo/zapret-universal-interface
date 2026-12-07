<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { Check, Plus, Trash2, X } from "@lucide/svelte";
  import type { TestTargetConfig } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let {
    open = false,
    targets = [],
    customService = "",
    customName = "",
    customValue = "",
    validationError = null,
    busy = false,
    onCustomServiceChange,
    onCustomNameChange,
    onCustomValueChange,
    onToggle,
    onRemove,
    onAdd,
    onReset,
    onSave,
    onClose
  }: {
    open?: boolean;
    targets?: TestTargetConfig[];
    customService?: string;
    customName?: string;
    customValue?: string;
    validationError?: string | null;
    busy?: boolean;
    onCustomServiceChange: (value: string) => void;
    onCustomNameChange: (value: string) => void;
    onCustomValueChange: (value: string) => void;
    onToggle: (index: number) => void;
    onRemove: (index: number) => void;
    onAdd: () => void | Promise<void>;
    onReset: () => void | Promise<void>;
    onSave: () => void | Promise<void>;
    onClose: () => void;
  } = $props();

  const groupedTargets = $derived.by(() => {
    const groups = new Map<string, { target: TestTargetConfig; index: number }[]>();
    targets.forEach((target, index) => {
      const items = groups.get(target.service) ?? [];
      items.push({ target, index });
      groups.set(target.service, items);
    });
    return [...groups];
  });
</script>

{#if open}
  <DesktopDialog variant="workflow-dialog target-editor-panel" label={$t("test.editTargets")} {onClose} {busy}>
    <header class="dialog-header">
      <div>
        <h3>{$t("test.editTargets")}</h3>
        <p>{$t("test.editTargetsHint")}</p>
      </div>
      <button class="icon-button" type="button" disabled={busy} onclick={onClose} title={$t("common.close")}>
        <X size={18} />
      </button>
    </header>
    <div class="dialog-body target-dialog-body">
      <div class="target-editor-list">
        {#each groupedTargets as [service, items] (service)}
          <section class="target-editor-group">
            <h4>{service}</h4>
            {#each items as { target, index }}
              <article class:disabled={!target.enabled}>
                <button class="target-enable-button" type="button" disabled={busy} aria-label={target.name} aria-pressed={target.enabled} onclick={() => onToggle(index)}>
                  <span>{#if target.enabled}<Check size={13} />{/if}</span>
                </button>
                <div>
                  <strong>{target.name}</strong>
                  <small>{target.value}</small>
                </div>
                <button class="icon-button" type="button" disabled={busy} aria-label={$t("test.removeTarget")} title={$t("test.removeTarget")} onclick={() => onRemove(index)}>
                  <Trash2 size={15} />
                </button>
              </article>
            {/each}
          </section>
        {/each}
      </div>
      <form class="custom-target-form" onsubmit={(event) => { event.preventDefault(); void onAdd(); }}>
        <strong>{$t("test.addTarget")}</strong>
        <div class="form-row target-form-row">
          <label>
            {$t("test.service")}
            <input disabled={busy} value={customService} oninput={(event) => onCustomServiceChange(event.currentTarget.value)} />
          </label>
          <label>
            {$t("test.targetName")}
            <input disabled={busy} value={customName} oninput={(event) => onCustomNameChange(event.currentTarget.value)} />
          </label>
        </div>
        <label>
          HTTP(S) / DNS / PING
          <input
            disabled={busy}
            value={customValue}
            placeholder="https://example.com"
            oninput={(event) => onCustomValueChange(event.currentTarget.value)}
          />
        </label>
        <button class="secondary-button" type="submit" disabled={busy}>
          <Plus size={16} /> {$t("test.addTarget")}
        </button>
      </form>
    </div>
    <footer class="dialog-footer">
      {#if validationError}<p class="workflow-error" role="alert">{validationError}</p>{/if}
      <div class="modal-action-row">
        <button class="secondary-button" type="button" disabled={busy} onclick={onReset}>
          {$t("test.resetTargets")}
        </button>
        <button class="primary-button" type="button" disabled={busy} onclick={onSave}>
          {$t("common.save")}
        </button>
      </div>
    </footer>
  </DesktopDialog>
{/if}
