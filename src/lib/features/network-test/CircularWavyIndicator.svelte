<script lang="ts">
  import { onMount } from "svelte";

  let active: SVGPathElement;
  let track: SVGPathElement;

  // Material 3's indeterminate sweep uses a six-second cycle. The wave travels
  // through the segment separately, completing one wavelength per second.
  const turn = 2 * Math.PI;
  const radius = 20.5;
  const stroke = 4;
  const gapAngle = (4 + stroke) / radius;
  const amplitude = 1.5;
  const waveCount = 9;

  function point(angle: number, distance: number) {
    return `${(24 + Math.cos(angle) * distance).toFixed(2)} ${(24 + Math.sin(angle) * distance).toFixed(2)}`;
  }

  function standardEase(progress: number) {
    // Solve x for Material's standard cubic-bezier(.2, 0, 0, 1).
    let min = 0;
    let max = 1;
    for (let i = 0; i < 12; i++) {
      const t = (min + max) / 2;
      const x = 0.6 * (1 - t) ** 2 * t + t ** 3;
      if (x < progress) min = t;
      else max = t;
    }
    const t = (min + max) / 2;
    return t * t * (3 - 2 * t);
  }

  function draw(progress: number, phase: number) {
    const sweep = progress * turn;
    const segments = Math.ceil(progress * waveCount * 12);
    let path = "";
    for (let i = 0; i <= segments; i++) {
      const angle = sweep * i / segments;
      const wave = Math.sin(angle * waveCount - phase);
      path += (i === 0 ? "M" : "L") + point(angle - Math.PI / 2, radius + amplitude * wave);
    }
    active.setAttribute("d", path);

    const trackStart = sweep + gapAngle - Math.PI / 2;
    const trackEnd = turn - gapAngle - Math.PI / 2;
    const largeArc = trackEnd - trackStart > Math.PI ? 1 : 0;
    track.setAttribute("d", `M${point(trackStart, radius)} A${radius} ${radius} 0 ${largeArc} 1 ${point(trackEnd, radius)}`);
  }

  onMount(() => {
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const root = document.documentElement;
    let frame = 0;
    let elapsed = 0;
    let previous: number | undefined;

    function animate(now: number) {
      if (previous !== undefined) elapsed += now - previous;
      previous = now;
      const cycle = (elapsed % 6000) / 3000;
      const expansion = cycle <= 1 ? cycle : 1 - standardEase(cycle - 1);
      draw(0.1 + 0.77 * expansion, turn * (elapsed % 1000) / 1000);
      frame = requestAnimationFrame(animate);
    }

    function syncMotion() {
      cancelAnimationFrame(frame);
      previous = undefined;
      if (reducedMotion.matches) {
        draw(0.32, 0);
      } else if (!document.hidden && !root.hasAttribute("data-ui-inactive")) {
        frame = requestAnimationFrame(animate);
      }
    }

    draw(0.1, 0);
    syncMotion();
    const observer = new MutationObserver(syncMotion);
    observer.observe(root, { attributes: true, attributeFilter: ["data-ui-inactive"] });
    document.addEventListener("visibilitychange", syncMotion);
    reducedMotion.addEventListener("change", syncMotion);

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      document.removeEventListener("visibilitychange", syncMotion);
      reducedMotion.removeEventListener("change", syncMotion);
    };
  });
</script>

<svg class="circular-wave" viewBox="0 0 48 48" fill="none" stroke-width={stroke} stroke-linecap="round" aria-hidden="true">
  <g class="rotation">
    <g class="advance">
      <path class="track" bind:this={track} />
      <path class="active" bind:this={active} />
    </g>
  </g>
</svg>

<style>
  .circular-wave { display: block; width: 48px; height: 48px; }
  .track { stroke: color-mix(in srgb, var(--accent) 22%, var(--panel-2)); }
  .active { stroke: var(--accent); }
  .rotation, .advance { transform-origin: 24px 24px; }
  .rotation { animation: rotate 6s linear infinite; }
  .advance { animation: advance 6s linear infinite; }
  @keyframes rotate { to { transform: rotate(3turn); } }
  @keyframes advance {
    0%, 25%, 50%, 75% { animation-timing-function: cubic-bezier(.05, .7, .1, 1); }
    0% { transform: rotate(0deg); }
    5%, 25% { transform: rotate(90deg); }
    30%, 50% { transform: rotate(180deg); }
    55%, 75% { transform: rotate(270deg); }
    80%, 100% { transform: rotate(360deg); }
  }
  :global(html[data-ui-inactive]) :is(.rotation, .advance) { animation-play-state: paused; }
  @media (prefers-reduced-motion: reduce) {
    .rotation, .advance { animation: none; }
  }
</style>
