import type { Role, Swatch } from "@api/engine";
import type { CSSProperties } from "react";

export interface ThemeColor {
  role: string;
  swatch: Swatch;
}

const activeSlots: Record<Role, readonly string[]> = {
  background: ["background"],
  text: ["body", "text", "foreground"],
  accent: ["link", "primary", "keyword"],
};

export function isActiveSlot(themeRole: string, activeRole: Role): boolean {
  return activeSlots[activeRole].includes(themeRole);
}

export function themeColors(swatches: Record<string, Swatch>): ThemeColor[] {
  return Object.entries(swatches).map(([key, swatch]) => ({
    role: key.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`),
    swatch,
  }));
}

export function roleLabel(role: string): string {
  return role.charAt(0).toUpperCase() + role.slice(1).replaceAll("-", " ");
}

export function themeStyle(colors: readonly ThemeColor[]): CSSProperties {
  return Object.fromEntries(
    colors.map(({ role, swatch }) => [`--sample-${role}`, swatch.hex]),
  );
}

export function themeCss(colors: readonly ThemeColor[]): string {
  const declarations = colors.map(
    ({ role, swatch }) => `  --${role}: ${swatch.hex};`,
  );
  return [":root {", ...declarations, "}"].join("\n");
}
