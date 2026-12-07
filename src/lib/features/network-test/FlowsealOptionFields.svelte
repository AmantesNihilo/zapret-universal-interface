<script lang="ts">
  import OptionDropdown, { type DropdownOption } from "$lib/components/OptionDropdown.svelte";
  import type { FlowsealOptions, ZapretEngine } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let { draft = $bindable(), engine, fakes, disabled = false, showAllPorts = false, forceAnyIpSet = false }: {
    draft: FlowsealOptions;
    engine: ZapretEngine;
    fakes: string[];
    disabled?: boolean;
    showAllPorts?: boolean;
    forceAnyIpSet?: boolean;
  } = $props();

  const id = $props.id();
  const gameOptions = $derived<DropdownOption<FlowsealOptions["gameFilter"]>[]>([
    { value: "disabled", label: $t("flowseal.off") },
    { value: "tcp", label: "TCP" },
    { value: "udp", label: "UDP" },
    { value: "all", label: "TCP + UDP" }
  ]);
  const ipOptions = $derived<DropdownOption<FlowsealOptions["ipSet"]>[]>([
    { value: "none", label: $t("flowseal.ipsetNone"), hint: $t("flowseal.ipsetNoneHint") },
    { value: "loaded", label: $t("flowseal.ipsetLoaded"), hint: $t("flowseal.ipsetLoadedHint") },
    { value: "any", label: $t("flowseal.ipsetAny"), hint: $t("flowseal.ipsetAnyHint") }
  ]);
  const youtubeOptions = $derived<DropdownOption<FlowsealOptions["youtubeWs"]>[]>([
    { value: "disabled", label: $t("flowseal.off") },
    { value: "fake", label: "ws-fake" },
    { value: "disorder", label: "ws-disorder" },
    { value: "disorder2", label: "ws-disorder2" }
  ]);
  const fakeOptions = $derived([
    { value: "", label: $t("flowseal.default") },
    ...fakes.map((name) => ({ value: name, label: name }))
  ]);
</script>

<fieldset {disabled}>
  <div class="field">
    <span id={id + "-game"}>GameFilter</span>
    <OptionDropdown options={gameOptions} value={draft.gameFilter} labelledBy={id + "-game"}
      {disabled} onChange={(value) => (draft.gameFilter = value)} />
  </div>
  {#if showAllPorts || draft.gameFilter === "tcp" || draft.gameFilter === "all"}
    <label class="field">{$t("flowseal.tcpPorts")}<input bind:value={draft.tcpPorts} placeholder="1024-65535" /></label>
  {/if}
  {#if showAllPorts || draft.gameFilter === "udp" || draft.gameFilter === "all"}
    <label class="field">{$t("flowseal.udpPorts")}<input bind:value={draft.udpPorts} placeholder="1024-65535" /></label>
  {/if}
  <div class="field">
    <span id={id + "-ipset"}>IPSet</span>
    <OptionDropdown options={ipOptions} value={forceAnyIpSet ? "any" : draft.ipSet} labelledBy={id + "-ipset"}
      compact disabled={disabled || forceAnyIpSet} onChange={(value) => (draft.ipSet = value)} />
  </div>
  {#if engine === "zapret2"}
    <div class="field">
      <span id={id + "-youtube"}>YouTube WS</span>
      <OptionDropdown options={youtubeOptions} value={draft.youtubeWs} labelledBy={id + "-youtube"}
        {disabled} onChange={(value) => (draft.youtubeWs = value)} />
    </div>
  {/if}
  <div class="field">
    <span id={id + "-discord"}>{$t("flowseal.discord")}</span>
    <OptionDropdown options={fakeOptions} value={draft.discordFake} labelledBy={id + "-discord"}
      {disabled} onChange={(value) => (draft.discordFake = value)} />
  </div>
  <div class="field">
    <span id={id + "-game-fake"}>{$t("flowseal.game")}</span>
    <OptionDropdown options={fakeOptions} value={draft.gameFake} labelledBy={id + "-game-fake"}
      {disabled} onChange={(value) => (draft.gameFake = value)} />
  </div>
</fieldset>

<style>
  fieldset {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(185px, 100%), 1fr));
    align-items: end;
    gap: 10px;
    min-width: 0;
    padding: 0;
    margin: 0;
    border: 0;
  }
  .field { display: grid; gap: 5px; min-width: 0; }
  .field > span { color: var(--muted); }
  .field :global(.option-dropdown-menu .option-copy > *) {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  input { width: 100%; min-width: 0; }
</style>
