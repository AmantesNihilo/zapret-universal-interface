import { writable } from "svelte/store";
import { commands } from "$lib/api/commands";

let currentUrl: string | null = null;
let revision = 0;
const background = writable<string | null>(null);
export const customBackground = { subscribe: background.subscribe };

function showBackground(bytes?: ArrayBuffer) {
  const previous = currentUrl;
  currentUrl = bytes?.byteLength ? URL.createObjectURL(new Blob([bytes], { type: "image/png" })) : null;
  background.set(currentUrl);
  if (previous) URL.revokeObjectURL(previous);
}

export async function loadBackground() {
  const requestedRevision = revision;
  const bytes = await commands.getCustomBackground();
  if (requestedRevision === revision) showBackground(bytes);
}

export async function saveBackground(bytes: ArrayBuffer) {
  await commands.setCustomBackground(bytes);
  revision += 1;
  showBackground(bytes);
}

export async function resetBackground() {
  await commands.resetCustomBackground();
  revision += 1;
  showBackground();
}
