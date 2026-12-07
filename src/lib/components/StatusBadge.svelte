<script lang="ts">
  import { CircleAlert, CircleCheck, CirclePause, FlaskConical, LoaderCircle, Square } from "@lucide/svelte";
  import type { AppStatus, ServiceState } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";

  let { state, testing = false }: { state: AppStatus | ServiceState; testing?: boolean } = $props();

  const states = {
    on: { label: "common.on", tone: "success", Icon: CircleCheck },
    off: { label: "common.off", tone: "neutral", Icon: CirclePause },
    running: { label: "common.running", tone: "success", Icon: CircleCheck },
    stopped: { label: "common.stopped", tone: "neutral", Icon: CirclePause },
    starting: { label: "common.starting", tone: "activity", Icon: LoaderCircle },
    stopping: { label: "common.stopping", tone: "warning", Icon: Square },
    testing: { label: "common.testing", tone: "activity", Icon: FlaskConical },
    error: { label: "common.error", tone: "error", Icon: CircleAlert }
  } as const;
  const key = $derived(testing ? "testing" : state);
  const badge = $derived(states[key]);
</script>

{#key key}
  <span class={"state-pill status-" + key} data-tone={badge.tone}>
    <span class="state-pill-icon" aria-hidden="true"><badge.Icon size={14} /></span>
    {$t(badge.label)}
  </span>
{/key}
