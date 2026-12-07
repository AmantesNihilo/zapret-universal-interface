import { writable } from "svelte/store";
import { commands } from "$lib/api/commands";
import type { Settings } from "$lib/api/types";

export const settings = writable<Settings>({
  theme: "dark",
  accent: "coral",
  language: "ru",
  layoutOrientation: "landscape",
  launchMinimized: false,
  closeToTray: false,
  minimizeBehavior: "taskbar",
  minimizeDontAsk: false,
  startWithWindows: false,
  startWithWindowsInTray: true,
  autoStartActiveProfileOnLaunch: false,
  checkUpdatesOnLaunch: true,
  customPresetRoots: [],
  testTargets: [],
  testTargetsSchema: 2
});

export async function loadSettings() {
  settings.set(await commands.getSettings());
}

export async function saveSettings(value: Settings) {
  settings.set(await commands.saveSettings(value));
}
