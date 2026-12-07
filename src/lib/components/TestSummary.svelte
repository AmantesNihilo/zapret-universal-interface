<script lang="ts">
  import { Activity, CircleAlert, CircleCheck, FlaskConical, LoaderCircle, Square } from "@lucide/svelte";
  import type { TestProgress, TestResult, TestTargetResult } from "$lib/api/types";
  import { formatUnixTime } from "$lib/shared/lib/date";
  import { settings } from "$lib/stores/settings";
  import { t } from "$lib/stores/i18n";

  let { launching, running, stopping, cancelled, abortReason, progress, targets, latestResult }: {
    launching: boolean;
    running: boolean;
    stopping: boolean;
    cancelled: boolean;
    abortReason: string | null;
    progress: TestProgress | null;
    targets: TestTargetResult[];
    latestResult: TestResult | null;
  } = $props();

  const live = $derived(launching || running || stopping);
  const tone = $derived(stopping || cancelled || abortReason ? "warning" : live ? "activity" : latestResult ? "success" : "neutral");
  const phase = $derived.by(() => {
    if (stopping) return "test.stoppingTitle";
    if (live) {
      if (!progress) return "test.preparing";
      if (progress.phase === "baseline") return "test.phaseBaseline";
      if (progress.phase === "starting") return "test.phaseStarting";
      if (progress.phase === "warmup") return "test.phaseWarmup";
      if (progress.phase === "finishing") return "test.phaseFinishing";
      return "test.phaseChecking";
    }
    if (abortReason || cancelled) return "test.abortedTitle";
    return latestResult ? "test.lastCompleted" : "test.ready";
  });

  const hint = $derived.by(() => {
    if (stopping) return $t("test.stoppingText");
    if (live) return progress?.currentTarget ?? "";
    if (abortReason === "processExited") return $t("test.processExitedExternal");
    if (abortReason?.startsWith("Flowseal: ")) return abortReason;
    if (abortReason) return $t("test.abortedGeneric");
    if (cancelled) return $t("test.cancelledByUser");
    if (latestResult) return $t("test.completedAt", { time: formatUnixTime(latestResult.finishedAt, $settings.language) });
    return $t("test.readyHint");
  });

  const total = $derived(progress?.totalChecks ?? 0);
  const completed = $derived(progress?.completedChecks ?? 0);
  const ratio = $derived(total > 0 ? Math.min(1, Math.max(0, completed / total)) : 0);
</script>

<div class="test-progress-content" data-tone={tone}>
  <div class="test-phase" role="status">
    <span class="test-phase-icon" aria-hidden="true">
      {#if stopping}<Square size={17} />
      {:else if abortReason && !live}<CircleAlert size={19} />
      {:else if cancelled && !live}<Square size={17} />
      {:else if live && total === 0}<LoaderCircle class="spin" size={19} />
      {:else if live}<Activity size={19} />
      {:else if latestResult}<CircleCheck size={19} />
      {:else}<FlaskConical size={19} />{/if}
    </span>
    <div>
      {#key phase}<strong class="test-phase-title" title={$t(phase)}>{$t(phase)}</strong>{/key}
      {#if hint}<p title={hint}>{hint}</p>{/if}
    </div>
  </div>

  {#if live}
    <div class="test-progress-live">
      {#if progress}
        <div class="test-progress-meta">
          <span title={progress.presetName}>{progress.presetName}</span>
          {#if progress.presetCount > 0}<small>{$t("test.presetPosition", { current: progress.presetIndex, total: progress.presetCount })}</small>{/if}
        </div>
      {/if}
      <div
        class="test-progress-track"
        class:indeterminate={total === 0 && !stopping}
        data-stopping={stopping || undefined}
        data-complete={ratio === 1 || undefined}
        style:--progress-width={`${ratio * 100}%`}
        style:--track-start={ratio > 0 ? `calc(${ratio * 100}% + var(--track-gap))` : undefined}
        role="progressbar"
        aria-label={$t("test.progressTitle")}
        aria-valuenow={total > 0 ? Math.round(ratio * 100) : undefined}
      >
        <span class="test-progress-fill" aria-hidden="true"></span>
      </div>
      {#if total > 0}
        <div class="test-progress-counts">
          <small>{$t("test.completed", { completed, total })}</small>
          <span class="semantic-chip" data-tone="success">{$t("test.successCount", { count: progress?.passedChecks ?? 0 })}</span>
          <span class="semantic-chip" data-tone="error">{$t("test.failureCount", { count: progress?.failedChecks ?? 0 })}</span>
          {#if progress?.inconclusiveChecks}
            <span class="semantic-chip" data-tone="neutral">{$t("test.inconclusiveCount", { count: progress.inconclusiveChecks })}</span>
          {/if}
        </div>
      {/if}
      {#if targets.length > 0 && !stopping}
        <div class="test-progress-targets">
          {#each targets.slice(-2) as target}
            <span title={target.label} data-outcome={target.probeStatus}>{target.label}</span>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
