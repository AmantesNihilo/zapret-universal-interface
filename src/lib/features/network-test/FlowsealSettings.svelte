<script lang="ts">
  import { ChevronDown } from "@lucide/svelte";
  import type { FlowsealOptions, ZapretEngine } from "$lib/api/types";
  import { commands } from "$lib/api/commands";
  import { settings } from "$lib/stores/settings";
  import FlowsealOptionFields from "./FlowsealOptionFields.svelte";
  import { flowsealDefaults } from "./flowsealRun";
  import { t } from "$lib/stores/i18n";

  let { engine, locked, onSave, embedded = false }: {
    engine: ZapretEngine;
    locked: boolean;
    embedded?: boolean;
    onSave: (engine: ZapretEngine, options: FlowsealOptions) => Promise<void>;
  } = $props();

  let draft = $state<FlowsealOptions>({ ...flowsealDefaults });
  let fakes = $state<string[]>([]);
  let expanded = $state(false);
  let saving = $state(false);
  let error = $state("");
  const saved = $derived($settings.flowseal?.[engine] ?? flowsealDefaults);
  $effect(() => { draft = { ...saved }; });
  const dirty = $derived(Object.entries(draft).some(([key, value]) => value !== saved[key as keyof FlowsealOptions]));

  $effect(() => {
    const currentEngine = engine;
    if (!expanded) return;
    let mounted = true;
    fakes = [];
    error = "";
    commands.getFlowsealFakeFiles(currentEngine).then(
      (files) => { if (mounted) fakes = files; },
      (reason) => { if (mounted) error = String(reason); }
    );
    return () => { mounted = false; };
  });

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (locked || saving || !dirty) return;
    saving = true;
    error = "";
    try {
      await onSave(engine, { ...draft, tcpPorts: draft.tcpPorts.trim(), udpPorts: draft.udpPorts.trim() });
    } catch (reason) {
      error = String(reason);
    } finally {
      saving = false;
    }
  }
</script>

<section class="flowseal-options" class:settings-card={!embedded} class:embedded>
  <button type="button" class="flowseal-toggle" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
    <strong>{$t("flowseal.title")}</strong><ChevronDown size={16} />
  </button>
  {#if expanded}
    <p class="muted-text">{$t("flowseal.hint")}</p>
    <form onsubmit={save}>
      <FlowsealOptionFields bind:draft {engine} {fakes} disabled={locked || saving} />
      {#if error}<p class="save-error" role="alert">{error}</p>{/if}
      <button type="submit" class="primary-button" disabled={locked || saving || !dirty}>{$t("common.save")}</button>
    </form>
  {/if}
</section>

<style>
  .embedded { display: grid; min-width: 0; gap: 10px; padding: 10px 0; border-block: 1px solid var(--line-soft); }
  .flowseal-toggle { display: flex; justify-content: space-between; align-items: center; gap: 10px; text-align: start; color: inherit; background: none; cursor: pointer; }
  .flowseal-toggle[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  p { margin: 0; }
  form { display: grid; gap: 9px; min-width: 0; }
  .save-error { color: var(--error-ink); overflow-wrap: anywhere; }
</style>
