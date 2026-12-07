<script lang="ts">
  import { ChevronLeft, FlaskConical, HeartPulse, History, House, Info, Settings } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";

  export type AppView = "main" | "test" | "settings" | "activity" | "status" | "info";

  let { view, collapsed, onNavigate, onToggle }: {
    view: AppView;
    collapsed: boolean;
    onNavigate: (view: AppView) => void;
    onToggle: () => void;
  } = $props();

  const primaryItems = [
    { view: "main", label: "home.title", Icon: House },
    { view: "test", label: "navigation.test", Icon: FlaskConical },
    { view: "settings", label: "common.settings", Icon: Settings },
    { view: "activity", label: "activity.title", Icon: History },
    { view: "status", label: "navigation.status", Icon: HeartPulse }
  ] as const;
  const activeIndex = $derived(primaryItems.findIndex((item) => item.view === view));
</script>

<aside class="app-rail" class:collapsed>
  <div class="rail-brand" data-window-drag>
    <strong aria-hidden={collapsed}><img src="/zui-icon.png" width="32" height="32" alt="" />ZUI</strong>
    <button
      class="rail-toggle"
      type="button"
      aria-label={collapsed ? $t("navigation.expand") : $t("navigation.collapse")}
      aria-expanded={!collapsed}
      aria-controls="zui-navigation"
      onclick={onToggle}
    >
      <ChevronLeft size={20} />
    </button>
  </div>

  <nav class="rail-nav" style:--nav-index={activeIndex} id="zui-navigation" aria-label={$t("navigation.label")}>
    <span class="rail-indicator" class:at-bottom={view === "info"} aria-hidden="true"></span>
    {#each primaryItems as item (item.view)}
      <button
        class="rail-link"
        type="button"
        aria-label={$t(item.label)}
        aria-current={view === item.view ? "page" : undefined}
        title={collapsed ? $t(item.label) : undefined}
        onclick={() => onNavigate(item.view)}
      >
        <item.Icon size={20} />
        <span class="rail-label">{$t(item.label)}</span>
      </button>
    {/each}
    <div class="rail-bottom">
      <button
        class="rail-link"
        type="button"
        aria-label={$t("navigation.info")}
        aria-current={view === "info" ? "page" : undefined}
        title={collapsed ? $t("navigation.info") : undefined}
        onclick={() => onNavigate("info")}
      >
        <Info size={20} />
        <span class="rail-label">{$t("navigation.info")}</span>
      </button>
    </div>
  </nav>
</aside>
