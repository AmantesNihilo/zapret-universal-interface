<script lang="ts">
  import CircularWavyIndicator from "./CircularWavyIndicator.svelte";
  import { t } from "$lib/stores/i18n";
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
</script>

<DesktopDialog variant="test-stop-dialog" label={$t("test.stoppingTitle")} busy backdropClose={false}>
  <div aria-live="polite">
    <CircularWavyIndicator />
    <h2>{$t("test.stoppingTitle")}…</h2>
    <p>{$t("test.stoppingText")}</p>
  </div>
</DesktopDialog>

<style>
  div { display: grid; justify-items: center; gap: 8px; }
  h2 { margin: 1px 0 0; font-size: 20px; }
  p { margin: 0; color: var(--muted); }
</style>
