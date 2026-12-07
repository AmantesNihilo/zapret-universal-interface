<script lang="ts">
  import type { Snippet } from "svelte";
  import { ArrowRight, Send, Settings, ShieldCheck } from "@lucide/svelte";
  import type { AppStatus, ServiceState } from "$lib/api/types";
  import StatusBadge from "$lib/components/StatusBadge.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import { t } from "$lib/stores/i18n";

  let { kind, title, subtitle, subtitleTitle, selected, locked, state, testing = false, needsSetup = false, onSettings, onToggle, onSetup, actions }: {
    kind: "zapret" | "telegram";
    title: string;
    subtitle: string;
    subtitleTitle?: string;
    selected: boolean;
    locked: boolean;
    state: AppStatus | ServiceState;
    testing?: boolean;
    needsSetup?: boolean;
    onSettings: () => void;
    onToggle: (selected: boolean) => void;
    onSetup?: () => void;
    actions?: Snippet;
  } = $props();
</script>

<article class="home-service" class:selected={selected && !needsSetup} class:needs-setup={needsSetup} data-service={kind}>
  <header>
    <span class="service-mark" aria-hidden="true">
      {#if kind === "zapret"}<ShieldCheck size={25} />{:else}<Send size={25} />{/if}
    </span>
    <div>
      <h3>{title}</h3>
      <p title={subtitleTitle}>{subtitle}</p>
    </div>
    <button class="icon-button service-settings" type="button" aria-label={$t(kind === "zapret" ? "home.zapretSettings" : "home.proxySettings")} title={$t("common.settings")} onclick={onSettings}>
      <Settings size={18} />
    </button>
  </header>

  {#if needsSetup}
    <div class="service-setup">
      <button type="button" class="primary-button" disabled={locked} onclick={onSetup}>
        {$t("home.configureZapret")} <ArrowRight size={16} />
      </button>
    </div>
  {:else}
    <div class="home-service-state">
      <StatusBadge {state} {testing} />
      {@render actions?.()}
    </div>
  {/if}

  <Toggle
    checked={selected && !needsSetup}
    label={$t("home.selectOnStart")}
    ariaLabel={$t(kind === "zapret" ? "home.selectZapret" : "home.selectProxy")}
    disabled={locked || needsSetup}
    onchange={onToggle}
  />
</article>
