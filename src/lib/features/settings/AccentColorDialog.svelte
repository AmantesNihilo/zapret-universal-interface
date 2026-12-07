<script lang="ts">
  import { Check, X } from "@lucide/svelte";
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { accentTextColor, hexToHsv, hsvToHex, normalizeAccentHex } from "$lib/shared/lib/accentColor";
  import { t } from "$lib/stores/i18n";
  import { untrack } from "svelte";

  let { initialColor, onApply, onClose }: {
    initialColor: string;
    onApply: (color: string) => void | Promise<void>;
    onClose: () => void;
  } = $props();

  let hsv = $state(untrack(() => hexToHsv(initialColor)));
  let input = $state(untrack(() => initialColor));
  let busy = $state(false);
  let error = $state("");
  const parsed = $derived(normalizeAccentHex(input));
  const currentColor = $derived(hsvToHex(hsv));
  const clamp = (value: number) => Math.max(0, Math.min(1, value));

  function editHex(value: string) {
    input = value;
    const valid = normalizeAccentHex(value);
    if (valid) hsv = hexToHsv(valid, hsv.hue);
  }

  function selectColor(saturation: number, value: number) {
    hsv = { ...hsv, saturation: clamp(saturation), value: clamp(value) };
    input = hsvToHex(hsv);
  }

  function point(event: PointerEvent) {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    selectColor((event.clientX - box.left) / box.width, 1 - (event.clientY - box.top) / box.height);
  }

  function moveByKey(event: KeyboardEvent) {
    const step = event.shiftKey ? 0.1 : 0.01;
    switch (event.key) {
      case "ArrowLeft": selectColor(hsv.saturation - step, hsv.value); break;
      case "ArrowRight": selectColor(hsv.saturation + step, hsv.value); break;
      case "ArrowDown": selectColor(hsv.saturation, hsv.value - step); break;
      case "ArrowUp": selectColor(hsv.saturation, hsv.value + step); break;
      default: return;
    }
    event.preventDefault();
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!parsed || busy) return;
    busy = true;
    error = "";
    try {
      await onApply(parsed);
      onClose();
    } catch (reason) {
      error = String(reason);
    } finally {
      busy = false;
    }
  }
</script>

<DesktopDialog variant="accent-color-dialog" label={$t("accent.custom")} {onClose} {busy}>
  <form class="accent-editor" onsubmit={save}
    style:--picker-color={currentColor} style:--picker-ink={accentTextColor(currentColor)}>
    <header>
      <h3>{$t("accent.custom")}</h3>
      <button class="icon-button" type="button" disabled={busy} onclick={onClose} aria-label={$t("common.close")}>
        <X size={17} />
      </button>
    </header>

    <button class="color-plane" type="button" disabled={busy}
      aria-label={$t("accent.colorPlane", { saturation: Math.round(hsv.saturation * 100), brightness: Math.round(hsv.value * 100) })}
      style:--hue-color={"hsl(" + hsv.hue + " 100% 50%)"}
      onpointerdown={(event) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        point(event);
      }}
      onpointermove={(event) => {
        if (event.currentTarget.hasPointerCapture(event.pointerId)) point(event);
      }}
      onkeydown={moveByKey}
    >
      <span class="color-marker" style:left={hsv.saturation * 100 + "%"} style:top={(1 - hsv.value) * 100 + "%"}></span>
    </button>

    <label class="hue-control">
      <span>{$t("accent.hue")}</span>
      <input type="range" min="0" max="359" step="1" value={Math.min(359, Math.round(hsv.hue))} disabled={busy}
        oninput={(event) => {
          hsv = { ...hsv, hue: event.currentTarget.valueAsNumber };
          input = hsvToHex(hsv);
        }} />
    </label>

    <label class="hex-control">
      <span class="color-swatch" aria-hidden="true"></span>
      <span>HEX</span>
      <input type="text" value={input} placeholder="#FF8860" maxlength="7" autocomplete="off" spellcheck="false"
        data-dialog-focus disabled={busy} aria-invalid={!parsed || undefined}
        oninput={(event) => editHex(event.currentTarget.value)} />
    </label>
    {#if !parsed}<small class="field-error">{$t("accent.invalidHex")}</small>{/if}
    {#if error}<p class="workflow-error" role="alert">{error}</p>{/if}

    <footer class="redesign-dialog-actions">
      <button class="secondary-button" type="button" disabled={busy} onclick={onClose}>{$t("common.cancel")}</button>
      <button class="primary-button apply-color" type="submit" disabled={busy || !parsed}><Check size={16} /> {$t("accent.apply")}</button>
    </footer>
  </form>
</DesktopDialog>

<style>
  :global(.desktop-dialog.accent-color-dialog) {
    width: 366px;
    padding: 0;
    background: var(--panel);
  }
  .accent-editor { display: grid; gap: 12px; padding: 15px; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  h3 { margin: 0; font-size: 19px; }
  .color-plane {
    position: relative;
    display: block;
    width: 100%;
    height: clamp(100px, 29dvh, 171px);
    padding: 0;
    border: 0;
    border-radius: var(--radius-small);
    background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, var(--hue-color));
    cursor: crosshair;
    touch-action: none;
  }
  .color-marker {
    position: absolute;
    width: 16px;
    height: 16px;
    border: 2px solid #fff;
    border-radius: 50%;
    background: var(--picker-color);
    box-shadow: 0 0 0 1px #0009;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
  .hue-control { display: grid; gap: 6px; }
  .hue-control span { color: var(--muted); font-size: 12px; }
  .hue-control input {
    appearance: none;
    width: 100%;
    height: 12px;
    min-height: 0;
    margin: 2px 0;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: linear-gradient(90deg, red, yellow, lime, cyan, blue, magenta, red);
    cursor: ew-resize;
  }
  .hue-control input::-webkit-slider-thumb {
    appearance: none;
    width: 17px;
    height: 17px;
    border: 2px solid #fff;
    border-radius: 50%;
    background: var(--picker-color);
    box-shadow: 0 0 0 1px #0008;
  }
  .hex-control {
    display: grid;
    grid-template-columns: 22px 1fr minmax(0, 108px);
    align-items: center;
    gap: 9px;
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius-small);
    background: var(--tile);
    font-weight: 600;
  }
  .hex-control input { width: 100%; min-width: 0; text-align: center; font-variant-numeric: tabular-nums; }
  .color-swatch { width: 22px; height: 22px; border: 1px solid var(--line-strong); border-radius: 7px; background: var(--picker-color); }
  .field-error { color: var(--error-ink); }
  .accent-editor .apply-color:not(:disabled) { background: var(--picker-color); color: var(--picker-ink); border-color: var(--line-strong); }
  .accent-editor .workflow-error { margin: 0; }
</style>
