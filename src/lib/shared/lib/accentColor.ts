type Hsv = { hue: number; saturation: number; value: number };

export function normalizeAccentHex(input: string | null | undefined): string | null {
  const value = input?.trim().replace(/^#/, "");
  return value && /^[0-9a-f]{6}$/i.test(value) ? "#" + value.toUpperCase() : null;
}

function rgbOf(hex: string) {
  return [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16));
}

export function hexToHsv(hex: string, fallbackHue = 0): Hsv {
  const [r = 0, g = 0, b = 0] = rgbOf(hex).map((value) => value / 255);
  const high = Math.max(r, g, b);
  const span = high - Math.min(r, g, b);
  const saturation = high === 0 ? 0 : span / high;
  if (span === 0) return { hue: fallbackHue, saturation, value: high };
  const segment = high === r ? (g - b) / span : high === g ? (b - r) / span + 2 : (r - g) / span + 4;
  return { hue: (segment * 60 + 360) % 360, saturation, value: high };
}

export function hsvToHex({ hue, saturation, value }: Hsv): string {
  const channel = (offset: number) => {
    const k = (offset + hue / 60) % 6;
    const component = value - value * saturation * Math.max(0, Math.min(k, 4 - k, 1));
    return Math.round(component * 255).toString(16).padStart(2, "0");
  };
  return ("#" + channel(5) + channel(3) + channel(1)).toUpperCase();
}

export function accentTextColor(hex: string, mixWith?: string): "#000000" | "#FFFFFF" {
  const background = rgbOf(hex);
  const mix = mixWith ? rgbOf(mixWith) : null;
  const weights = [0.2126, 0.7152, 0.0722];
  const luminance = (channels: number[]) => channels.reduce((sum, value, index) => {
    const linear = value / 255;
    return sum + (weights[index] ?? 0) * (linear <= 0.04045 ? linear / 12.92 : ((linear + 0.055) / 1.055) ** 2.4);
  }, 0);
  const fill = luminance(mix ? background.map((value, index) => value * 0.67 + (mix[index] ?? 0) * 0.33) : background);
  return fill >= Math.sqrt(0.05 * 1.05) - 0.05 ? "#000000" : "#FFFFFF";
}
