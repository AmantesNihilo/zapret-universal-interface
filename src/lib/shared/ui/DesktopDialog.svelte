<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  let { label, variant, children, onClose, busy = false, backdropClose = true }: {
    label: string;
    variant: string;
    children: Snippet;
    onClose?: () => void;
    busy?: boolean;
    backdropClose?: boolean;
  } = $props();

  let dialog: HTMLDialogElement;
  let backdropPressed = false;

  onMount(() => {
    const opener = document.activeElement;
    if (typeof dialog.showModal === "function") {
      dialog.showModal();
    } else {
      dialog.setAttribute("open", "");
    }
    dialog.querySelector<HTMLElement>("[data-dialog-focus]")?.focus({ preventScroll: true });
    return () => {
      if (dialog.open) dialog.close?.();
      queueMicrotask(() => {
        if (opener instanceof HTMLElement && opener.isConnected && document.activeElement === document.body) {
          opener.focus({ preventScroll: true });
        }
      });
    };
  });

  function isBackdrop(event: PointerEvent | MouseEvent) {
    if (event.target !== dialog) return false;
    const box = dialog.getBoundingClientRect();
    return event.clientX < box.left || event.clientX > box.right ||
      event.clientY < box.top || event.clientY > box.bottom;
  }

  function cancel(event: Event) {
    event.preventDefault();
    if (!busy) onClose?.();
  }
</script>

<dialog
  class="desktop-dialog {variant}"
  bind:this={dialog}
  aria-label={label}
  aria-busy={busy || undefined}
  oncancel={cancel}
  onpointerdown={(event) => (backdropPressed = isBackdrop(event))}
  onclick={(event) => {
    if (backdropClose && backdropPressed && isBackdrop(event) && !busy) onClose?.();
    backdropPressed = false;
  }}
>
  {@render children()}
</dialog>
