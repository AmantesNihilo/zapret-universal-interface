import { expect, test, type Page } from "@playwright/test";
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

async function mockTauri(page: Page, overrides: Record<string, unknown> = {}) {
  await page.addInitScript((responses: Record<string, unknown>) => {
    let nextId = 0;
    // Chromium runs the real UI without the Tauri host.
    Object.defineProperty(window, "__TAURI_INTERNALS__", {
      value: {
        transformCallback: () => ++nextId,
        async invoke(command: string, args?: { settingsPayload: Settings } | ArrayBuffer) {
          if (command === "save_settings" && args && "settingsPayload" in args) {
            responses.get_settings = args.settingsPayload;
            sessionStorage.setItem("mock-settings", JSON.stringify(args.settingsPayload));
            return args.settingsPayload;
          }
          if (command === "set_custom_background" && args instanceof ArrayBuffer) {
            sessionStorage.setItem("mock-background", Array.from(new Uint8Array(args)).join(","));
            return;
          }
          if (command === "get_custom_background") {
            const saved = sessionStorage.getItem("mock-background");
            return new Uint8Array(saved ? saved.split(",").map(Number) : []).buffer;
          }
          if (command === "reset_custom_background") {
            sessionStorage.removeItem("mock-background");
            return;
          }
          if (command === "get_settings") {
            const saved = sessionStorage.getItem("mock-settings");
            if (saved) return JSON.parse(saved);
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
    get_test_target_manifest: [],
    validate_test_targets: null,
    ...overrides
  });
}

test("localizes the sidebar when the language changes", async ({ page }) => {
  await mockTauri(page);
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

test("keeps the add-target form below the full target list", async ({ page }) => {
  await page.setViewportSize({ width: 1120, height: 620 });
  const targets = Array.from({ length: 24 }, (_, index) => ({
    service: index < 12 ? "Discord" : "YouTube",
    name: `Target ${index + 1}`,
    value: `https://example.com/target/${index + 1}`,
    enabled: true
  }));
  await mockTauri(page, {
    get_settings: { ...settings, testTargets: targets },
    get_profiles: {
      activeProfileId: "default",
      profiles: [{ id: "default", name: "Default", zapretEngine: "classic" }]
    }
  });

  await page.goto("/");
  await page.getByRole("button", { name: "Тесты", exact: true }).click();
  await page.getByRole("button", { name: "Изменить цели тестов" }).click();
  const dialog = page.getByRole("dialog", { name: "Изменить цели тестов" });
  const form = dialog.locator(".custom-target-form");
  const lastTarget = dialog.locator("article").last();

  await expect.poll(async () => {
    const lastBox = await lastTarget.boundingBox();
    const formBox = await form.boundingBox();
    return lastBox && formBox ? formBox.y - (lastBox.y + lastBox.height) : -1;
  }).toBeGreaterThanOrEqual(0);

  await form.getByLabel("Название", { exact: true }).fill("My target");
  await form.getByPlaceholder("https://example.com").fill("https://example.com/custom");
  await form.getByRole("button", { name: "Добавить цель" }).click();
  await expect(dialog.getByRole("button", { name: "My target", exact: true })).toHaveAttribute("aria-pressed", "true");
  await dialog.getByRole("button", { name: "Сохранить", exact: true }).click();
  await expect(dialog).toBeHidden();
});

test("previews, persists and remembers a custom accent", async ({ page }) => {
  await page.setViewportSize({ width: 1120, height: 620 });
  await mockTauri(page);
  await page.goto("/");
  const root = page.locator("html");
  const accent = page.getByRole("button", { name: /^Акцент / });
  const menu = page.locator(".option-dropdown-menu");
  const dialog = page.getByRole("dialog", { name: "Свой цвет" });
  const hex = dialog.getByRole("textbox", { name: "HEX" });

  await page.getByRole("button", { name: "Настройки", exact: true }).click();
  await accent.click();
  await expect(menu.getByRole("button").last()).toHaveText("Свой цвет");
  await menu.getByRole("button", { name: "Свой цвет", exact: true }).click();
  await expect(hex).toHaveValue("#25C7D9");

  const slider = dialog.getByRole("slider", { name: "Оттенок" });
  await slider.press("ArrowRight");
  await expect(hex).not.toHaveValue("#25C7D9");
  const plane = dialog.getByRole("button", { name: /^Насыщенность/ });
  await plane.click({ position: { x: 40, y: 40 } });

  await hex.fill("invalid");
  await expect(dialog.getByRole("button", { name: "Применить" })).toBeDisabled();
  await hex.fill("#042142");
  await expect(root).toHaveAttribute("data-accent", "cyan");
  await dialog.getByRole("button", { name: "Применить" }).click();
  await expect(dialog).toBeHidden();
  await expect(root).toHaveAttribute("data-accent", "custom");
  await expect(root).toHaveCSS("--accent", "#042142");
  await expect(root).toHaveCSS("--accent-contrast", "#FFFFFF");

  await page.reload();
  await expect(root).toHaveCSS("--accent", "#042142");
  await page.getByRole("button", { name: "Настройки", exact: true }).click();
  await accent.click();
  await menu.getByRole("button", { name: "Коралловый", exact: true }).click();
  await expect(root).toHaveAttribute("data-accent", "coral");
  await expect(root).toHaveCSS("--accent", "#ff8860");

  await accent.click();
  await menu.getByRole("button", { name: /^Свой цвет/ }).click();
  await expect(hex).toHaveValue("#042142");
  await hex.fill("#FFFFFF");
  await dialog.getByRole("button", { name: "Отмена" }).click();
  await expect(root).toHaveAttribute("data-accent", "coral");
});

test("crops a custom background and restores the standard background", async ({ page }) => {
  await page.setViewportSize({ width: 1120, height: 620 });
  await mockTauri(page);
  await page.goto("/");
  const app = page.locator(".utility-window");
  const settingsButton = page.getByRole("button", { name: "Настройки", exact: true });
  await expect(app).not.toHaveClass(/has-custom-background/);
  await settingsButton.click();
  await expect(page.locator(".setting-dropdown-row").first().locator("+ .setting-dropdown-row"))
    .toContainText("Фон приложения");

  const fileInput = page.locator('input[type="file"]');
  const thumbnail = page.locator(".background-controls img");
  let previousSource = "";
  for (const format of ["png", "jpeg"]) {
    const image = await page.evaluate((format) => {
      const canvas = document.createElement("canvas");
      canvas.width = 80;
      canvas.height = 160;
      const context = canvas.getContext("2d")!;
      context.fillStyle = "#ff0000";
      context.fillRect(0, 0, 80, 160);
      context.fillStyle = "#0000ff";
      context.fillRect(0, 50, 80, 60);
      return canvas.toDataURL("image/" + format).split(",")[1]!;
    }, format);
    await fileInput.setInputFiles({
      name: format === "png" ? "portrait.png" : "portrait.jpg",
      mimeType: "image/" + format,
      buffer: Buffer.from(image, "base64")
    });
    await expect(thumbnail).toBeVisible();
    await expect(thumbnail).not.toHaveAttribute("src", previousSource);
    previousSource = await thumbnail.getAttribute("src") ?? "";
    const pixels = await thumbnail.evaluate(async (image: HTMLImageElement) => {
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.naturalWidth;
      canvas.height = image.naturalHeight;
      const context = canvas.getContext("2d")!;
      context.drawImage(image, 0, 0);
      return [canvas.width, canvas.height, context.getImageData(0, 0, 1, 1).data[2]];
    });
    expect(pixels.slice(0, 2)).toEqual([1120, 620]);
    expect(pixels[2]).toBeGreaterThan(240);
  }
  await fileInput.setInputFiles({ name: "broken.png", mimeType: "image/png", buffer: Buffer.from("invalid") });
  await expect(page.getByRole("alert")).toContainText("Выберите действительный PNG или JPG");
  await expect(app).toHaveClass(/has-custom-background/);

  await page.reload();
  await expect(app).toHaveClass(/has-custom-background/);
  await settingsButton.click();
  await page.getByRole("button", { name: "Вернуть стандартный фон" }).click();
  await expect(app).not.toHaveClass(/has-custom-background/);
  await page.reload();
  await expect(app).not.toHaveClass(/has-custom-background/);
});
