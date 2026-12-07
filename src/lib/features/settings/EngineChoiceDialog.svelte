<script lang="ts">
  import { X } from "@lucide/svelte";
  import { fade } from "svelte/transition";
  import { motionDuration } from "$lib/uiActivity";
  import type { ZapretEngine } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";
  import EngineChoiceForm from "./EngineChoiceForm.svelte";

  let { open, engine, locked, busy, onClose, onSave }: {
    open: boolean;
    engine: ZapretEngine | null;
    locked: boolean;
    busy: boolean;
    onClose: () => void;
    onSave: (engine: ZapretEngine) => Promise<void>;
  } = $props();
</script>

<svelte:window onkeydown={(event) => { if (open && !busy && event.key === "Escape") onClose(); }} />

{#if open}
  <div class="about-overlay" out:fade={{ duration: motionDuration(145) }} role="presentation" onclick={(event) => { if (event.target === event.currentTarget && !busy) onClose(); }}>
    <div class="about-panel engine-dialog engine-picker-panel" role="dialog" aria-modal="true" aria-labelledby="choose-engine-title">
      <header class="section-title-row">
        <div>
          <h2 id="choose-engine-title">{$t(engine ? "engine.change" : "engine.chooseTitle")}</h2>
          <p class="muted-text">{$t("engine.chooseText")}</p>
        </div>
        <button class="icon-button" type="button" title={$t("common.close")} disabled={busy} onclick={onClose}><X size={18} /></button>
      </header>
      <EngineChoiceForm {engine} {locked} {busy} {onSave} {onClose} />
    </div>
  </div>
{/if}
