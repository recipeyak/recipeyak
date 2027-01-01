import * as stylex from "@stylexjs/stylex"

import { Theme } from "@/themeConstants"
import { colors } from "@/tokens.stylex"

const dark = stylex.createTheme(colors, {
  accent: colors.text,
  background: "#000000",
  backgroundCalendarDay: colors.backgroundCard,
  backgroundCard: "#0f1011",
  backgroundEmptyImage: "#382e27",
  border: "rgb(38, 38, 38)",
  borderSelectedDay: colors.border,
  danger: "#dc2626",
  normalActiveBg: "#242c38",
  normalActiveBorder: "#3a424a",
  normalActiveText: colors.text,
  normalDefaultBg: "#161b22",
  normalDefaultBorder: colors.border,
  normalDefaultText: colors.text,
  normalDisabledBg: "#12161c",
  normalDisabledBorder: colors.normalDefaultBorder,
  normalDisabledText: "rgb(114, 120, 128)",
  normalHoverBg: "#202731",
  normalHoverBorder: colors.normalDefaultBorder,
  normalHoverText: colors.text,
  primary: "#d97706",
  text: "rgb(230, 237, 243)",
  textMuted: `color-mix(in srgb, ${colors.text} 75%, transparent)`,
})

const darkDimmed = stylex.createTheme(colors, {
  accent: colors.text,
  background: "rgb(28, 33, 40)",
  backgroundCalendarDay: colors.backgroundCard,
  backgroundCard: "rgb(34, 39, 46)",
  backgroundEmptyImage: "#382e27",
  border: "rgb(68, 76, 86)",
  borderSelectedDay: colors.background,
  danger: "#fb5274",
  normalActiveBg: "#2b323d",
  normalActiveBorder: colors.border,
  normalActiveText: colors.text,
  normalDefaultBg: "rgb(28, 33, 40)",
  normalDefaultBorder: colors.border,
  normalDefaultText: colors.text,
  normalDisabledBg: "#181c22",
  normalDisabledBorder: colors.normalDefaultBorder,
  normalDisabledText: "rgb(114, 120, 128)",
  normalHoverBg: "#272d37",
  normalHoverBorder: colors.normalDefaultBorder,
  normalHoverText: colors.text,
  primary: "#854d0e",
  text: "rgb(173, 186, 199)",
  textMuted: `color-mix(in srgb, ${colors.text} 75%, transparent)`,
})

const autumn = stylex.createTheme(colors, {
  accent: "hsla(15, 50%, 82%, 0.865)",
  background: "rgb(185, 110, 52)",
  backgroundCalendarDay: colors.backgroundCard,
  backgroundCard: "rgb(188, 133, 92)",
  backgroundEmptyImage: colors.accent,
  borderSelectedDay: colors.accent,
  danger: "#fb5274",
  inputPlaceholder: "rgb(208, 197, 180)",
  normalActiveBg: "#9d5d2c",
  normalActiveText: colors.normalDefaultText,
  normalDefaultBg: colors.background,
  normalDefaultText: colors.text,
  normalDisabledBg: colors.normalDefaultBg,
  normalHoverBg: "#ad6731",
  normalHoverText: colors.normalDefaultText,
  text: "rgb(237, 237, 237)",
  textMuted: colors.text,
})

const solarized = stylex.createTheme(colors, {
  accent: "#657b83",
  background: "#fdf6e3",
  backgroundCalendarDay: "#eee8d5",
  backgroundCard: colors.background,
  backgroundEmptyImage: colors.accent,
  border: "#93a1a1",
  borderSelectedDay: colors.backgroundCalendarDay,
  danger: "#dc322f",
  inputPlaceholder: "#b1b1b1",
  normalActiveBg: "#fbeecb",
  normalActiveBorder: colors.normalDefaultBorder,
  normalDefaultBg: colors.background,
  normalDefaultBorder: colors.border,
  normalDisabledBg: colors.normalDefaultBg,
  normalDisabledBorder: colors.normalDefaultBorder,
  normalDisabledText: colors.normalDefaultBorder,
  normalHoverBg: "#fcf1d5",
  normalHoverBorder: colors.normalDefaultBorder,
  primary: "#b58900",
})

const styles = stylex.create({
  page: {
    color: colors.text,
    backgroundColor: colors.background,
  },
})

const THEMES = {
  light: null,
  dark,
  dark_dimmed: darkDimmed,
  autumn,
  solarized,
} satisfies Record<Theme, unknown>

export function themeClassNames(theme: Theme): string[] {
  return stylex.props(THEMES[theme], styles.page).className?.split(" ") ?? []
}
