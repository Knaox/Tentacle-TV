import type { IconName } from "@/kit";

const ICONS: Readonly<Record<string, IconName>> = {
  tv: "television-regular", mobile: "device_mobile-regular", desktop: "monitor-regular", web: "globe-regular",
};

/** Le signe d'une sorte d'appareil ; une sorte que cette app ne connaît pas encore : un appareil, sans plus. */
export const kindIcon = (kind: string): IconName => ICONS[kind] ?? "devices-regular";
