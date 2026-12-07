<script lang="ts">
  import { ExternalLink, Shield } from "@lucide/svelte";
  import { commands } from "$lib/api/commands";
  import { t } from "$lib/stores/i18n";

  let { appVersion }: { appVersion: string } = $props();

  const projects = [
    { name: "bol-van/zapret", description: "about.zapretRole" },
    { name: "bol-van/zapret2", description: "about.zapret2Role" },
    { name: "Flowseal/tg-ws-proxy", description: "about.tgProxyRole" },
    { name: "Flowseal/zapret-discord-youtube", description: "about.flowsealRole" },
    { name: "hyperion-cs/dpi-checkers", description: "about.testSuiteRole" }
  ];
</script>

<section class="info-screen">
  <h2 class="screen-title" data-window-drag>{$t("about.screenTitle")}</h2>
  <header class="info-hero">
    <img src="/zui-icon.png" width="56" height="56" alt="" />
    <div>
      <strong>ZUI <span>v{appVersion}</span></strong>
      <p>{$t("about.tagline")}</p>
    </div>
  </header>
  <div class="info-columns">
    <section class="info-card">
      <span class="info-eyebrow">{$t("about.developer")}</span>
      <h3>amantesnihilo</h3>
      <button type="button" class="info-link" onclick={() => commands.openUrl("https://github.com/AmantesNihilo")}>
        github.com/AmantesNihilo <ExternalLink size={13} />
      </button>
      <p>{$t("about.developerRole")}</p>
    </section>
    <section class="info-card">
      <span class="info-eyebrow">Open source</span>
      <h3>{$t("about.usedProjects")}</h3>
      <ul class="info-credits">
        {#each projects as project (project.name)}
          <li>
            <button type="button" class="info-link" onclick={() => commands.openUrl(`https://github.com/${project.name}`)}>{project.name} <ExternalLink size={13} /></button>
            <p>{$t(project.description)}</p>
          </li>
        {/each}
      </ul>
    </section>
  </div>
  <p class="info-note"><Shield size={17} /> {$t("about.openSourceNote")}</p>
</section>
