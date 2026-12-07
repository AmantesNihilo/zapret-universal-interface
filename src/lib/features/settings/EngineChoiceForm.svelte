<script lang="ts">
  import { ArrowRight, Check, Cpu, LoaderCircle, ShieldCheck } from "@lucide/svelte";
  import type { ZapretEngine } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let { engine, busy = false, locked, onSave, onClose }: {
    engine: ZapretEngine | null;
    busy?: boolean;
    locked: boolean;
    onSave: (engine: ZapretEngine) => void | Promise<void>;
    onClose?: () => void;
  } = $props();

  let selected = $state<ZapretEngine | null>(null);
  $effect(() => { selected = engine; });

  const options = [
    { id: "classic", name: "Zapret Classic", program: "winws", description: "engine.classicShort", Icon: ShieldCheck },
    { id: "zapret2", name: "Zapret 2", program: "winws2", description: "engine.zapret2Short", Icon: Cpu }
  ] as const;
</script>

<div class="engine-picker-options" role="group" aria-label={$t("engine.chooseTitle")}>
  {#each options as option (option.id)}
    <button class="engine-picker-option" type="button" aria-pressed={selected === option.id} aria-label={option.name} disabled={locked} onclick={() => (selected = option.id)}>
      <span class="engine-picker-mark"><option.Icon size={24} /></span>
      <span class="engine-picker-check">{#if selected === option.id}<Check size={15} />{/if}</span>
      <strong>{option.name}</strong>
      <small>{option.program}</small>
      <span class="engine-picker-description">{$t(option.description)}</span>
    </button>
  {/each}
</div>
<footer class="redesign-dialog-actions engine-picker-actions">
  {#if onClose}
    <button type="button" class="secondary-button" disabled={busy} onclick={onClose}>{$t("common.cancel")}</button>
  {/if}
  <button type="button" class="primary-button" disabled={!selected || locked} onclick={() => { if (selected) void onSave(selected); }}>
    {#if busy}<LoaderCircle size={16} class="spin" />{$t("power.working")}{:else}{$t(engine ? "common.save" : "engine.continue")}<ArrowRight size={16} />{/if}
  </button>
</footer>
