<script lang="ts">
  import { onMount } from "svelte";
  import { ChevronDown } from "@lucide/svelte";
  import type { FlowsealOptions, ZapretEngine } from "$lib/api/types";
  import { commands } from "$lib/api/commands";
  import { settings } from "$lib/stores/settings";
  import { t } from "$lib/stores/i18n";

  let { engine, locked, onSave }: {
    engine: ZapretEngine;
    locked: boolean;
    onSave: (engine: ZapretEngine, options: FlowsealOptions) => Promise<void>;
  } = $props();

  const defaults: FlowsealOptions = {
    gameFilter: "disabled", tcpPorts: "1024-65535", udpPorts: "1024-65535",
    ipSet: "none", youtubeWs: "disorder", discordFake: "", gameFake: ""
  };

  let draft = $state<FlowsealOptions>({ ...defaults });
  let fakes = $state<string[]>([]);
  let expanded = $state(false);
  let saving = $state(false);
  let error = $state("");
  const saved = $derived($settings.flowseal?.[engine] ?? defaults);
  $effect(() => { draft = { ...saved }; });
  const dirty = $derived(Object.entries(draft).some(([key, value]) => value !== saved[key as keyof FlowsealOptions]));

  onMount(() => {
    let mounted = true;
    commands.getFlowsealFakeFiles(engine).then(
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

<section class="settings-card flowseal-options">
  <button type="button" class="flowseal-toggle" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
    <strong>{$t("flowseal.title")}</strong><ChevronDown size={16} />
  </button>
  {#if expanded}
    <p class="muted-text">{$t("flowseal.hint")}</p>
    <form onsubmit={save}>
      <fieldset disabled={locked || saving}>
        <label>GameFilter
          <select aria-label="GameFilter" bind:value={draft.gameFilter}>
            <option value="disabled">{$t("flowseal.off")}</option>
            <option value="tcp">TCP</option>
            <option value="udp">UDP</option>
            <option value="all">TCP + UDP</option>
          </select>
        </label>
        {#if draft.gameFilter === "tcp" || draft.gameFilter === "all"}
          <label>{$t("flowseal.tcpPorts")}<input bind:value={draft.tcpPorts} placeholder="1024-65535" /></label>
        {/if}
        {#if draft.gameFilter === "udp" || draft.gameFilter === "all"}
          <label>{$t("flowseal.udpPorts")}<input bind:value={draft.udpPorts} placeholder="1024-65535" /></label>
        {/if}
        <label>IPSet
          <select aria-label="IPSet" bind:value={draft.ipSet}>
            <option value="none">{$t("flowseal.ipsetNone")}</option>
            <option value="loaded">{$t("flowseal.ipsetLoaded")}</option>
            <option value="any">{$t("flowseal.ipsetAny")}</option>
          </select>
        </label>
        {#if engine === "zapret2"}
          <label>YouTube WS
            <select aria-label="YouTube WS" bind:value={draft.youtubeWs}>
              <option value="disabled">{$t("flowseal.off")}</option>
              <option value="fake">ws-fake</option>
              <option value="disorder">ws-disorder</option>
              <option value="disorder2">ws-disorder2</option>
            </select>
          </label>
        {/if}
        <label>{$t("flowseal.discord")}
          <select aria-label={$t("flowseal.discord")} bind:value={draft.discordFake}>
            <option value="">{$t("flowseal.default")}</option>
            {#each fakes as name (name)}<option value={name}>{name}</option>{/each}
          </select>
        </label>
        <label>{$t("flowseal.game")}
          <select aria-label={$t("flowseal.game")} bind:value={draft.gameFake}>
            <option value="">{$t("flowseal.default")}</option>
            {#each fakes as name (name)}<option value={name}>{name}</option>{/each}
          </select>
        </label>
      </fieldset>
      {#if error}<p class="save-error" role="alert">{error}</p>{/if}
      <button type="submit" class="primary-button" disabled={locked || saving || !dirty}>{$t("common.save")}</button>
    </form>
  {/if}
</section>

<style>
  .flowseal-toggle { display: flex; justify-content: space-between; align-items: center; gap: 10px; text-align: start; color: inherit; background: none; cursor: pointer; }
  .flowseal-toggle[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  p { margin: 0; }
  form, fieldset { display: grid; gap: 9px; min-width: 0; }
  fieldset { padding: 0; margin: 0; border: 0; }
  select { width: 100%; }
  .save-error { color: var(--error-ink); overflow-wrap: anywhere; }
</style>
