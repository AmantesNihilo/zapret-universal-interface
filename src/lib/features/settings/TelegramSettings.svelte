<script lang="ts">
  import { ChevronRight, Globe, Network, SlidersHorizontal, X } from "@lucide/svelte";
  import TgWsSettings from "$lib/components/TgWsSettings.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import type { Profile } from "$lib/api/types";
  import { applyProfilePatch, type ProfilePatch } from "$lib/features/profiles/model";
  import { motionDuration } from "$lib/uiActivity";
  import { t } from "$lib/stores/i18n";

  let { profile, locked, secretPreview, onUpdate }: {
    profile: Profile;
    locked: boolean;
    secretPreview: string;
    onUpdate: (patch: ProfilePatch) => void | Promise<void>;
  } = $props();

  const groups = [
    { key: "transport", title: "tg.transportAndDomain", Icon: Globe },
    { key: "routes", title: "tg.dcRoutes", Icon: Network },
    { key: "advanced", title: "tg.advancedRouting", Icon: SlidersHorizontal }
  ] as const;
  type Group = typeof groups[number];
  let group = $state<Group | null>(null);
  let draft = $state<ProfilePatch>({});
  let saving = $state(false);
  let closing = $state(false);
  let saveError = $state<string | null>(null);
  let dialog = $state<HTMLDialogElement>();
  const draftProfile = $derived(applyProfilePatch(profile, draft));

  $effect(() => {
    if (group && dialog && !dialog.open) dialog.showModal();
  });

  function openGroup(item: Group) {
    draft = {};
    saveError = null;
    group = item;
  }

  async function close() {
    if (saving || closing) return;
    closing = true;
    const duration = motionDuration(130);
    if (dialog?.animate && duration > 0) {
      await dialog.animate(
        [{ opacity: 1, transform: "none" }, { opacity: 0, transform: "translateY(6px) scale(.987)" }],
        { duration, easing: "ease-in", fill: "forwards" }
      ).finished.catch(() => {});
    }
    dialog?.close();
    group = null;
    draft = {};
    saveError = null;
    closing = false;
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (saving || locked || dialog?.querySelector('[aria-invalid="true"]')) return;
    saving = true;
    saveError = null;
    try {
      if (Object.keys(draft).length > 0) await onUpdate($state.snapshot(draft));
      saving = false;
      await close();
    } catch (caught) {
      saveError = String(caught);
    } finally {
      saving = false;
    }
  }
</script>

<section class="settings-card">
  <div class="section-title-row">
    <h3>{$t("home.proxy")}</h3>
    <Toggle checked={profile.tgWsEnabled} label={$t("home.selectOnStart")} ariaLabel={$t("home.selectProxy")} disabled={locked} onchange={(value) => { void onUpdate({ tgWsEnabled: value }); }} />
  </div>
  <TgWsSettings {profile} {locked} {secretPreview} {onUpdate} group="connection" />
  <div class="telegram-groups">
    {#each groups as item (item.key)}
      <button type="button" class="telegram-group" onclick={() => openGroup(item)}>
        <item.Icon size={19} /> <span>{$t(item.title)}</span> <ChevronRight size={17} />
      </button>
    {/each}
  </div>
</section>

{#if group}
  <dialog class="telegram-dialog" bind:this={dialog} aria-labelledby="telegram-group-title" oncancel={(event) => { event.preventDefault(); close(); }}>
    <form onsubmit={save} inert={closing}>
      <div class="section-title-row">
        <h2 id="telegram-group-title">{$t(group.title)}</h2>
        <button type="button" class="icon-button" title={$t("common.close")} disabled={saving} onclick={close}><X size={18} /></button>
      </div>
      <div class="telegram-dialog-body">
        <TgWsSettings profile={draftProfile} locked={locked || saving} {secretPreview} group={group.key} onUpdate={(patch) => { draft = { ...draft, ...patch }; }} />
      </div>
      {#if saveError}<p role="alert">{$t("form.saveFailed", { message: saveError })}</p>{/if}
      <footer class="redesign-dialog-actions">
        <button type="button" class="secondary-button" disabled={saving} onclick={close}>{$t("common.cancel")}</button>
        <button type="submit" class="primary-button" disabled={locked || saving}>{$t("common.save")}</button>
      </footer>
    </form>
  </dialog>
{/if}
