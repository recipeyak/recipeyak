export type Theme = keyof typeof THEME_META
export type ThemeMode = "single" | "sync_with_system"

export const THEME_META = {
  light: {
    displayName: "Light",
    bgFill: "#FFFFFF",
    fgFill: "#4A4A4A",
  },
  dark: {
    displayName: "Dark",
    bgFill: "#0D1116",
    fgFill: "#E6EDF3",
  },
  dark_dimmed: {
    displayName: "Dark Dimmed",
    fgFill: "#ACBAC7",
    bgFill: "rgb(28, 33, 40)",
  },
  autumn: {
    displayName: "Autumn",
    fgFill: "#EDEDED",
    bgFill: "#B96E34",
  },
  solarized: {
    displayName: "Solarized",
    fgFill: "#4A4A4A",
    bgFill: "#FDF6E3",
  },
} satisfies Record<
  string,
  { displayName: string; bgFill: string; fgFill: string }
>

// oxlint-disable-next-line typescript/consistent-type-assertions
export const THEME_IDS = Object.keys(THEME_META) as Theme[]
