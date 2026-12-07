<script lang="ts">
  import { ImagePlus, RotateCcw } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";
  import { customBackground, resetBackground, saveBackground } from "$lib/stores/background";
  import { cropBackgroundImage } from "./backgroundImage";

  let picker: HTMLInputElement;
  let busy = $state(false);
  let error = $state("");

  async function choose(event: Event & { currentTarget: HTMLInputElement }) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    if (!file || busy) return;
    busy = true;
    error = "";
    try {
      let image: ArrayBuffer;
      try {
        image = await cropBackgroundImage(file);
      } catch {
        error = $t("background.invalidImage");
        return;
      }
      await saveBackground(image);
    } catch {
      error = $t("background.saveError");
    } finally {
      busy = false;
    }
  }

  async function reset() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await resetBackground();
    } catch {
      error = $t("background.resetError");
    } finally {
      busy = false;
    }
  }
</script>

<div class="setting-dropdown-row">
  <div class="background-label">
    <span>{$t("background.title")}</span>
    <small class="muted-text">{$t($customBackground ? "background.custom" : "background.default")}</small>
  </div>
  <div class="background-controls" aria-busy={busy}>
    {#if $customBackground}<img src={$customBackground} alt="" width="54" height="30" />{/if}
    <input type="file" hidden accept=".png,.jpg,.jpeg,image/png,image/jpeg" bind:this={picker} onchange={choose} />
    <button class="secondary-button" type="button" disabled={busy} onclick={() => picker.click()}>
      <ImagePlus size={16} />
      {$t(busy ? "background.working" : "background.choose")}
    </button>
    {#if $customBackground}
      <button class="icon-button" type="button" disabled={busy} onclick={reset}
        title={$t("background.reset")} aria-label={$t("background.reset")}>
        <RotateCcw size={16} />
      </button>
    {/if}
    {#if error}<small class="background-error" role="alert">{error}</small>{/if}
  </div>
</div>

<style>
  .background-label { display: grid; gap: 3px; }
  .background-controls { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .background-controls img { object-fit: cover; border: 1px solid var(--line); border-radius: 7px; }
  .background-controls .icon-button { flex: none; }
  .background-error { flex-basis: 100%; color: var(--error-ink); }
</style>
