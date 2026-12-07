<script lang="ts">
  import DesktopDialog from "$lib/shared/ui/DesktopDialog.svelte";
  import { Check, X } from "@lucide/svelte";
  import type { ProbeCapability, ProbeStatus, TestResult, TestTargetResult } from "$lib/api/types";
  import { t } from "$lib/stores/i18n";
  import { settings } from "$lib/stores/settings";
  import { formatUnixTime } from "$lib/shared/lib/date";

  import { scoreTone } from "./model";

  let {
    applyDisabled = false,
    busy = false,
    error = null,
    onUse,
    result = null,
    onClose
  }: {
    result?: TestResult | null;
    applyDisabled?: boolean;
    busy?: boolean;
    error?: string | null;
    onUse?: (result: TestResult) => void | Promise<void>;
    onClose: () => void;
  } = $props();

  function capabilityLabel(capability: ProbeCapability) {
    const labels: Record<ProbeCapability, string> = {
      webApi: $t("test.capabilityWebApi"),
      cdnMedia: $t("test.capabilityCdnMedia"),
      websocket: "WebSocket",
      udpVoice: $t("test.capabilityUdpVoice"),
      http3: "HTTP/3",
      dns: "DNS",
      transport: $t("test.capabilityTransport"),
      generic: $t("common.check")
    };
    return labels[capability] ?? $t("common.check");
  }

  function targetMeta(target: TestTargetResult) {
    const parts = [capabilityLabel(target.capability)];
    if (target.status) parts.push(`HTTP ${target.status}`);
    if (target.negotiatedProtocol) parts.push(target.negotiatedProtocol);
    if (target.tlsVersion) parts.push(target.tlsVersion);
    if (target.alpn) parts.push(`ALPN ${target.alpn}`);
    if (target.latencyMs != null) parts.push(`${target.latencyMs} ms`);
    if (target.failureStage) parts.push(target.failureStage.toUpperCase());
    return parts.join(" / ");
  }

  function capabilityStatus(targets: TestTargetResult[], capability: ProbeCapability): ProbeStatus | null {
    const matching = targets.filter((target) => target.capability === capability);
    if (matching.length === 0) return null;
    if (matching.some((target) => target.probeStatus === "failed")) return "failed";
    if (matching.some((target) => target.probeStatus === "inconclusive" || target.probeStatus === "cancelled")) return "inconclusive";
    return "passed";
  }

  const matrixCapabilities: ProbeCapability[] = ["webApi", "cdnMedia", "websocket", "udpVoice", "http3", "dns", "transport", "generic"];

  function probeStatusLabel(status: string) {
    if (status === "passed") return $t("common.ok");
    if (status === "inconclusive") return $t("test.inconclusive");
    if (status === "cancelled") return $t("test.cancelled");
    return $t("common.fail");
  }

  function changeLabel(change: string) {
    if (change === "unblocked") return $t("test.changeUnblocked");
    if (change === "unchangedAvailable") return $t("test.changeUnchangedAvailable");
    if (change === "unchangedBlocked") return $t("test.changeUnchangedBlocked");
    if (change === "regressed") return $t("test.changeRegressed");
    if (change === "inconclusive") return $t("test.inconclusive");
    return "";
  }

  function recommendationLabel(value: TestResult["recommendation"]) {
    if (value === "recommended") return $t("test.recommended");
    if (value === "partial") return $t("test.partial");
    return $t("test.notRecommended");
  }

  function modeLabel(value: TestResult["mode"]) {
    return value === "all" ? $t("test.modeAll") : $t("test.modeSelected");
  }

</script>

{#if result}
  <DesktopDialog variant="test-details-panel" label={$t("test.details")} {onClose} {busy}>
    <div class="test-details-head">
      <div>
        <h3 title={result.presetName}>{result.presetName}</h3>
        <p><span class="semantic-chip" data-tone={result.recommendation === "recommended" ? "success" : result.recommendation === "partial" ? "warning" : "error"}>{recommendationLabel(result.recommendation)}</span> · {modeLabel(result.mode)}</p>
      </div>
      <button class="icon-button" type="button" disabled={busy} onclick={onClose} title={$t("common.close")}>
        <X size={18} />
      </button>
    </div>

    <!-- svelte-ignore a11y_no_noninteractive_tabindex (The report scrolls independently and must be reachable by keyboard.) -->
    <div class="test-details-scroll" tabindex="0" role="region" aria-label={$t("test.details")}>
      <div class="test-details-overview" class:with-baseline={Boolean(result.baseline)}>
        <div class="test-details-score">
          <div class="score-ring semantic-chip" data-tone={scoreTone(result.score)}>{result.score}</div>
          <div>
            <strong>{$t("test.overall")}</strong>
            <span>{$t("test.passed", { ok: result.ok, total: result.total })}</span>
            {#if result.inconclusive > 0}<small>{$t("test.inconclusiveCount", { count: result.inconclusive })}</small>{/if}
            {#if result.regressions > 0}<small>{$t("test.regressionCount", { count: result.regressions })}</small>{/if}
          </div>
        </div>

        {#if result.baseline}
          <div class="test-details-score baseline-summary">
            <div class="score-ring muted">B</div>
            <div>
              <strong>{$t("test.baseline")}</strong>
              <span>{$t("test.baselineSummary", { passed: result.baseline.passed, failed: result.baseline.failed, inconclusive: result.baseline.inconclusive })}</span>
              <small>{$t("test.networkFingerprint", { value: result.baseline.networkFingerprint })}</small>
              <small>{formatUnixTime(result.baseline.capturedAt, $settings.language)}</small>
            </div>
          </div>
        {/if}
      </div>

      <div class="test-details-meta">
        <span><strong>{$t("test.version")}</strong>{result.presetVersion || "-"}</span>
        <span><strong>{$t("test.cachedAt")}</strong>{formatUnixTime(result.cachedAt || result.finishedAt, $settings.language)}</span>
        <span><strong>{$t("test.mode")}</strong>{modeLabel(result.mode)}</span>
        <span><strong>{$t("engine.title")}</strong>{result.engine === "zapret2" ? "Zapret 2" : "Zapret Classic"}</span>
        <span><strong>{$t("test.startedAtLabel")}</strong>{formatUnixTime(result.startedAt, $settings.language)}</span>
        <span><strong>{$t("test.finishedAtLabel")}</strong>{formatUnixTime(result.finishedAt, $settings.language)}</span>
        <span><strong>{$t("test.processLabel")}</strong>{$t(result.processOk ? "common.ok" : "common.fail")}</span>
      </div>

      <div class="test-details-list">
        {#each result.services as service}
          <article class="test-service-card">
            <header>
              <strong>{service.name}</strong>
              <span class:passed={service.status === "passed"} class:partial={service.status === "partial"} class:failed={service.status === "failed"}>
                {service.ok}/{service.total}
              </span>
            </header>
            {#if service.errors.length > 0}
              <p class="failed">{service.errors.join(" · ")}</p>
            {/if}
            <div class="capability-matrix" aria-label={$t("test.capabilityMatrix")}>
              {#each matrixCapabilities as capability}
                {@const status = capabilityStatus(service.targets, capability)}
                {#if status}
                  <div class:passed={status === "passed"} class:failed={status === "failed"} class:inconclusive={status === "inconclusive"}>
                    <span>{capabilityLabel(capability)}</span>
                    <strong>{probeStatusLabel(status)}</strong>
                  </div>
                {/if}
              {/each}
            </div>
            <div>
              {#each service.targets as target}
                {@const baseline = result.baseline?.targets.find((probe) => probe.targetId === target.targetId)}
                <div class:failed={target.probeStatus === "failed"} class:inconclusive={target.probeStatus === "inconclusive"} class="target-row">
                  <span class="semantic-chip" data-tone={target.probeStatus === "passed" ? "success" : target.probeStatus === "failed" ? "error" : target.probeStatus === "inconclusive" ? "warning" : "neutral"}>{probeStatusLabel(target.probeStatus)}</span>
                  <div class="target-body">
                    <div class="target-title-line">
                      <strong>{target.label || target.url}</strong>
                      <small class="protocol-chip">{capabilityLabel(target.capability)}</small>
                    </div>
                    <small>{target.url}</small>
                    {#if target.finalUrl && target.finalUrl !== target.url}<small>{$t("test.finalUrl")}: {target.finalUrl}</small>{/if}
                    <small>{targetMeta(target)}</small>
                    <small>
                      {$t("test.probeWeight")}: {target.weight}
                      {#if target.required} · {$t("test.requiredProbe")}{/if}
                      {#if target.diagnostic} · {$t("test.diagnosticProbe")}{/if}
                    </small>
                    {#if target.reasonCode}<small>{$t("test.reasonCode")}: {target.reasonCode}</small>{/if}
                    {#if baseline}
                      <details class="baseline-probe">
                        <summary>{$t("test.beforePreset")} · {probeStatusLabel(baseline.probeStatus)}</summary>
                        <small>{baseline.url}</small>
                        {#if baseline.finalUrl && baseline.finalUrl !== baseline.url}<small>{$t("test.finalUrl")}: {baseline.finalUrl}</small>{/if}
                        <small>{targetMeta(baseline)}</small>
                        {#if baseline.contentType || baseline.bytesRead != null}<small>{baseline.contentType}{baseline.bytesRead != null ? ` · ${baseline.bytesRead} B` : ""}</small>{/if}
                        {#if baseline.reasonCode}<small>{$t("test.reasonCode")}: {baseline.reasonCode}</small>{/if}
                        {#if baseline.error}<small class="failed">{baseline.error}</small>{/if}
                        {#each baseline.steps ?? [] as step}
                          <small>{step.stage.toUpperCase()} · {step.detail}{step.latencyMs != null ? " · " + step.latencyMs + " ms" : ""}</small>
                        {/each}
                      </details>
                    {/if}
                    {#if target.contentType || target.bytesRead != null}<small>{target.contentType}{target.bytesRead != null ? ` · ${target.bytesRead} B` : ""}</small>{/if}
                    {#if changeLabel(target.change)}<small class:failed={target.change === "regressed"}>{changeLabel(target.change)}</small>{/if}
                    {#if target.steps?.length}
                      <div class="probe-steps">
                        {#each target.steps as step}
                          <span class:passed={step.status === "passed"} class:failed={step.status === "failed"} class:inconclusive={step.status === "inconclusive"}>
                            <strong>{step.stage.toUpperCase()}</strong>
                            <small>{step.detail}{step.latencyMs != null ? ` · ${step.latencyMs} ms` : ""}</small>
                          </span>
                        {/each}
                      </div>
                    {/if}
                  </div>
                  {#if target.error}
                    <em>{target.error}</em>
                  {/if}
                </div>
              {/each}
            </div>
          </article>
        {/each}
      </div>
    </div>
    {#if error}<p class="workflow-error test-details-error" role="alert">{error}</p>{/if}
    {#if onUse}
      {@const current = result}
      <footer class="redesign-dialog-actions">
        <button class="primary-button" type="button" disabled={applyDisabled || busy} onclick={() => onUse?.(current)}><Check size={16} /> {$t("test.applyPreset")}</button>
      </footer>
    {/if}
  </DesktopDialog>
{/if}
