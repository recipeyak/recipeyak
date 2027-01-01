import { setItem } from "@/storage"
import { Theme, ThemeMode } from "@/themeConstants"
import { themeClassNames } from "@/themeStyles"

const THEME_CACHE_KEY = "recipeyak-theme-v4"

export type ThemeSerialized = { day: Theme; night: Theme; mode: ThemeMode }

function darkModeQuery() {
  return window.matchMedia("(prefers-color-scheme: dark)")
}

let appliedClassNames: string[] = []

function applyTheme(args: ThemeSerialized) {
  const html = document.documentElement
  const theme =
    args.mode === "sync_with_system" && darkModeQuery().matches
      ? args.night
      : args.day
  html.classList.remove(...appliedClassNames)
  appliedClassNames = themeClassNames(theme)
  html.classList.add(...appliedClassNames)
}

export function themeSet(args: ThemeSerialized) {
  setItem(THEME_CACHE_KEY, JSON.stringify(args))
  applyTheme(args)
}

export function themeInit() {
  applyTheme(themeGet())
  darkModeQuery().addEventListener("change", () => {
    applyTheme(themeGet())
  })
}

export function themeGet(): ThemeSerialized {
  // oxlint-disable-next-line no-restricted-globals
  const storedValueRaw = localStorage.getItem(THEME_CACHE_KEY)
  if (!storedValueRaw) {
    return { day: "light", night: "dark", mode: "single" }
  }
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const storedValue = JSON.parse(storedValueRaw) as ThemeSerialized | null
  return {
    day: storedValue?.day || "light",
    night: storedValue?.night || "dark",
    mode: storedValue?.mode || "single",
  }
}
