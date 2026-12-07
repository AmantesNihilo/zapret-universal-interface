<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { Power } from "@lucide/svelte";
  import { t } from "$lib/stores/i18n";
  import { motionDuration } from "$lib/uiActivity";

  export type PowerOperation = "start" | "stop";

  let { running, starting, stopping, busy, disabled, blockedLabel, onToggle, operation = $bindable(null) }: {
    running: boolean;
    starting: boolean;
    stopping: boolean;
    busy: boolean;
    disabled: boolean;
    blockedLabel?: string;
    onToggle: () => void | Promise<void>;
    operation?: PowerOperation | null;
  } = $props();

  // Matching cubic segments let Chromium interpolate the button into the rounded four-lobed mark.
  const flat = "M54 5C99 2 154 4 202 2C230 1 257 4 264 21C271 39 265 60 248 68C235 74 217 74 198 73C150 74.33 102 75.67 54 77C30 78 7 76 3 62C-1 49 9 29 24 16C33 9 43 6 54 5Z";
  const bloom = "M134.00 19.09C141.18 19.09 147.53 11.30 154.50 19.50C162.70 26.88 155.11 33.03 155.11 40.00C155.11 46.97 162.70 53.12 154.50 60.50C147.53 68.70 141.18 60.91 134.00 60.91C126.83 60.91 120.47 68.70 113.50 60.50C105.30 53.12 112.89 46.97 112.89 40.00C112.89 33.03 105.30 26.88 113.50 19.50C120.47 11.30 126.83 19.09 134.00 19.09Z";
  const round = "M134.00 17.00C140.10 17.00 145.95 19.42 150.26 23.74C154.58 28.05 157.00 33.90 157.00 40.00C157.00 46.10 154.58 51.95 150.26 56.26C145.95 60.58 140.10 63.00 134.00 63.00C127.90 63.00 122.05 60.58 117.74 56.26C113.42 51.95 111.00 46.10 111.00 40.00C111.00 33.90 113.42 28.05 117.74 23.74C122.05 19.42 127.90 17.00 134.00 17.00Z";
  const minimumSpinMs = 550;

  let outline: SVGPathElement;
  let rotor: SVGGElement;
  let launchShape = $state<string>();
  let releaseAngle = $state(0);
  let releaseShape = $state<string>();
  let requested = $state<PowerOperation | null>(null);
  let firstTurn = $state<PowerOperation | null>(null);
  let lastOperation = $state<PowerOperation>("start");
  let spinTimer: ReturnType<typeof setTimeout> | undefined;
  let wasPending = false;
  let returning = $state(false);

  const pending = $derived(requested ?? firstTurn ?? (starting ? "start" : stopping ? "stop" : null));
  const phase = $derived(pending ? "pending" : returning ? "returning" : running ? "on" : disabled ? "unavailable" : "idle");
  const action = $derived($t(running ? "power.turnOff" : "power.turnOn"));
  const progress = $derived($t((pending ?? lastOperation) === "stop" ? "common.stopping" : "common.starting"));
  const label = $derived(pending ? progress : blockedLabel ?? (busy ? $t("power.working") : action));
  const caption = $derived(pending ? $t(pending === "stop" ? "power.turnOff" : "power.turnOn") : label);

  $effect(() => { operation = pending; });

  $effect.pre(() => {
    if (pending) lastOperation = pending;
    if (!pending && wasPending && motionDuration(240) > 0) {
      releaseShape = readOutline();
      const matrix = rotor && getComputedStyle(rotor).transform;
      if (matrix && matrix !== "none") {
        const rotation = new DOMMatrixReadOnly(matrix);
        const angle = Math.atan2(rotation.b, rotation.a) * 180 / Math.PI;
        releaseAngle = angle;
      } else {
        releaseAngle = 0;
      }
      returning = true;
    }
    wasPending = pending !== null;
  });

  onMount(() => {
    outline.addEventListener("animationcancel", finishReturn);
    return () => outline.removeEventListener("animationcancel", finishReturn);
  });
  onDestroy(() => clearTimeout(spinTimer));

  function finishReturn(event: AnimationEvent) {
    if (event.animationName.includes("power-release")) returning = false;
  }

  function readOutline() {
    const shape = getComputedStyle(outline).getPropertyValue("d");
    return shape.startsWith("path(") ? shape : undefined;
  }

  async function activate() {
    if (disabled || pending || returning) return;
    const next = running ? "stop" : "start";
    launchShape = readOutline();
    returning = false;
    requested = next;

    const duration = document.hasFocus() ? motionDuration(minimumSpinMs) : 0;
    if (duration > 0) {
      firstTurn = next;
      spinTimer = setTimeout(() => (firstTurn = null), duration);
    }
    try {
      await onToggle();
    } finally {
      requested = null;
    }
  }
</script>

<button
  class="home-power"
  data-phase={phase}
  class:testing={blockedLabel !== undefined && !pending}
  data-operation={pending ?? undefined}
  type="button"
  disabled={disabled || pending !== null || returning}
  aria-label={label}
  aria-busy={pending !== null || busy}
  style:--power-flat={"path('" + flat + "')"}
  style:--power-bloom={"path('" + bloom + "')"}
  style:--power-round={"path('" + round + "')"}
  style:--power-release-shape={releaseShape}
  style:--power-launch={launchShape}
  style:--power-release-angle={releaseAngle + "deg"}
  onclick={activate}
>
  <svg class="power-outline" viewBox="0 0 268 80" aria-hidden="true">
    <g class="power-rotor" bind:this={rotor}>
      <path d={flat} bind:this={outline} onanimationend={finishReturn} />
    </g>
  </svg>
  <span class="power-caption" aria-hidden="true">
    <Power size={26} />
    {caption}
  </span>
  <span class="power-reduced-caption" aria-hidden="true">{progress}…</span>
</button>

<style>
  .home-power {
    --power-axis: 50%;
    --power-return-turn: 80ms;
  }

  .power-outline {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
    z-index: -1;
    fill: var(--accent);
    transition: fill var(--motion-control) ease;
  }

  .home-power:hover:not(:disabled) .power-outline {
    fill: color-mix(in srgb, var(--accent) 94%, var(--text));
  }

  .power-caption {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 13px;
    transition: opacity 125ms ease, transform 205ms var(--motion-ease);
  }

  .power-reduced-caption { display: none; }

  .home-power.testing { color: var(--neutral-ink); font-size: clamp(15px, 2vw, 21px); opacity: 1; }
  .home-power.testing .power-outline { fill: var(--neutral-bg); }

  .home-power[data-phase="idle"] path { animation: power-idle 10s ease-in-out infinite; }
  .home-power:is([data-phase="pending"], [data-phase="returning"]) { opacity: 1; }

  .home-power[data-phase="pending"] .power-caption {
    opacity: 0;
    transform: scale(.86);
    transition-duration: 120ms;
  }

  .home-power[data-phase="pending"] path {
    d: var(--power-bloom);
    animation: power-gather 270ms cubic-bezier(.24, .72, .27, 1) backwards,
      power-morph 550ms ease-in-out 270ms infinite alternate;
  }

  .power-rotor { transform-origin: var(--power-axis) 50%; }

  .home-power[data-phase="pending"] .power-rotor {
    animation: power-loop 1350ms linear 195ms infinite;
  }

  .home-power[data-phase="returning"] path {
    animation: power-release 220ms var(--motion-ease) var(--power-return-turn) both;
  }

  .home-power[data-phase="returning"] .power-rotor {
    animation: power-settle var(--power-return-turn) ease-out backwards;
  }

  .home-power[data-phase="returning"] .power-caption {
    animation: power-caption-in 130ms ease-out 155ms both;
  }

  @keyframes power-settle {
    from { transform: rotate(var(--power-release-angle)); }
    to { transform: rotate(0deg); }
  }

  @keyframes power-caption-in {
    from { opacity: 0; transform: translateX(-3px); }
    to { opacity: 1; transform: none; }
  }

  @keyframes power-idle {
    0%, 100% { d: var(--power-flat); }
    32% {
      d: path("M56 7C99 4 154 6 202 3C231 1 254 6 264 22C272 39 264 59 247 68C235 73 216 74 197 73C149 73 102 76 54 77C31 78 8 75 4 62C0 49 10 29 24 17C33 10 44 7 56 7Z");
    }
    67% {
      d: path("M54 4C99 4 155 2 202 3C230 3 256 4 264 22C270 40 266 60 248 69C235 75 215 74 197 74C150 76 102 74 54 76C30 77 8 76 3 62C-1 49 9 28 24 16C33 9 43 5 54 4Z");
    }
  }

  @keyframes power-gather {
    from { d: var(--power-launch, var(--power-flat)); }
    to { d: var(--power-bloom); }
  }

  @keyframes power-release {
    from { d: var(--power-release-shape, var(--power-bloom)); }
    to { d: var(--power-flat); }
  }

  @keyframes power-morph { from { d: var(--power-bloom); } to { d: var(--power-round); } }
  @keyframes power-loop { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

  :global(html[data-ui-inactive]) .home-power[data-phase="idle"] path,
  :global(html[data-ui-inactive]) .home-power[data-phase="pending"] path,
  :global(html[data-ui-inactive]) .home-power[data-phase="pending"] .power-rotor {
    animation-play-state: paused;
  }

  @media (prefers-reduced-motion: reduce) {
    .home-power[data-phase] path, .home-power[data-phase] .power-rotor { animation: none; }
    .home-power[data-phase="pending"] path { d: var(--power-flat); }
    .home-power[data-phase="pending"] .power-caption { display: none; }
    .home-power[data-phase="pending"] .power-reduced-caption { display: inline; }
  }
</style>
