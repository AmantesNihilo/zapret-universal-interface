<script lang="ts">
  let { checked = false, label = "", ariaLabel, disabled = false, onchange }: {
    checked: boolean;
    label?: string;
    ariaLabel?: string;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
</script>

<label class:disabled class="toggle">
  <input
    type="checkbox"
    role="switch"
    aria-label={ariaLabel}
    checked={checked}
    disabled={disabled}
    onchange={(event) => onchange?.(event.currentTarget.checked)}
  />
  <span aria-hidden="true"></span>
  {#if label}<strong>{label}</strong>{/if}
</label>
