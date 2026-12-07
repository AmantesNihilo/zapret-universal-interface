import { expect, test } from "@playwright/test";
import type { AppState, Settings } from "../../src/lib/api/types";

const settings: Settings = {
  theme: "dark",
  accent: "cyan",
  language: "ru",
  layoutOrientation: "portrait",
  launchMinimized: false,
  closeToTray: false,
  minimizeBehavior: "taskbar",
  minimizeDontAsk: false,
  startWithWindows: false,
  startWithWindowsInTray: true,
  autoStartActiveProfileOnLaunch: false,
  checkUpdatesOnLaunch: false,
  customPresetRoots: [],
  testTargets: [],
  testTargetsSchema: 2
};

const state: AppState = {
  status: "off",
  activeProfileId: "default",
  zapret: { service: "zapret", state: "stopped" },
  tgWs: { service: "tg-ws", state: "stopped" },
  lastError: null
};

test("localizes the sidebar when the language changes", async ({ page }) => {
  await page.addInitScript((responses: Record<string, unknown>) => {
    let nextId = 0;
    // Chromium runs the real UI without the Tauri host.
    Object.defineProperty(window, "__TAURI_INTERNALS__", {
      value: {
        transformCallback: () => ++nextId,
        async invoke(command: string, args?: { settingsPayload: Settings }) {
          if (command === "save_settings" && args) {
            responses.get_settings = args.settingsPayload;
            return args.settingsPayload;
          }
          if (command === "plugin:event|listen") return ++nextId;
          if (command === "plugin:event|unlisten") return;
          if (Object.hasOwn(responses, command)) return responses[command];
          throw new Error(`Unexpected Tauri command: ${command}`);
        }
      }
    });
    Object.defineProperty(window, "__TAURI_EVENT_PLUGIN_INTERNALS__", {
      value: { unregisterListener() {} }
    });
  }, {
    get_app_version: "2.2.4",
    get_app_state: state,
    get_settings: settings,
    get_profiles: { activeProfileId: "default", profiles: [] },
    get_diagnostics: null,
    list_presets: [],
    get_logs: [],
    get_test_results: [],
    get_test_target_manifest: []
  });

  await page.goto("/");
  const openSettings = page.getByRole("button", { name: "Настройки", exact: true });
  const settingsHeading = page.getByRole("heading", { name: "Настройки", exact: true });

  await openSettings.click();
  await expect(settingsHeading).toBeVisible();
  await expect(openSettings).toHaveAttribute("aria-current", "page");

  await page.getByRole("button", { name: "Главная", exact: true }).click();
  await expect(settingsHeading).toHaveCount(0);
  await expect(openSettings).toBeVisible();

  const rail = page.getByRole("navigation", { name: "Разделы" });
  const russian = ["Главная", "Тесты", "Настройки", "Активность", "Состояние", "О ZUI"];
  for (const label of russian) {
    await expect(rail.getByRole("button", { name: label, exact: true })).toBeVisible();
  }
  await page.getByRole("button", { name: "Свернуть меню" }).click();
  for (const label of russian) {
    await expect(rail.getByRole("button", { name: label, exact: true })).toHaveAttribute("title", label);
  }

  await openSettings.click();
  await expect(settingsHeading).toBeVisible();
  const languageButton = page.getByRole("button", { name: /Язык Русский/ });
  await page.locator("#setting-language").hover();
  await expect(languageButton).toHaveAttribute("aria-expanded", "false");
  await page.locator("#setting-language").click();
  await expect(languageButton).toHaveAttribute("aria-expanded", "false");
  await languageButton.click();
  await page.locator(".option-dropdown-menu").getByRole("button", { name: /English/ }).click();
  const englishRail = page.getByRole("navigation", { name: "Sections" });
  const english = ["Home", "Test", "Settings", "Activity", "Status", "Info"];
  for (const label of english) {
    await expect(englishRail.getByRole("button", { name: label, exact: true })).toHaveAttribute("title", label);
  }
  await page.getByRole("button", { name: "Expand sidebar" }).click();
  for (const label of english) {
    await expect(englishRail.getByRole("button", { name: label, exact: true })).toBeVisible();
  }
});
