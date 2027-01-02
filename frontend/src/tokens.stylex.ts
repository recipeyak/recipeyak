import * as stylex from "@stylexjs/stylex"

export const breakpoints = stylex.defineConsts({
  sm: "@media (min-width: 640px)",
  md: "@media (min-width: 768px)",
  lg: "@media (min-width: 1024px)",
  xl: "@media (min-width: 1280px)",
  print: "@media print",
})

export const colors = stylex.defineVars({
  accent: "rgb(255, 114, 71)",
  background: "white",
  backgroundCalendarDay: "whitesmoke",
  backgroundCard: "white",
  backgroundEmptyImage: "rgb(227, 227, 227)",
  border: "#dbdbdb",
  borderSelectedDay: "#dbdbdb",
  danger: "#ff3860",
  dangerActiveBg: "#c82020",
  dangerActiveBorder: "#dc2626",
  dangerDefaultBg: "#dc2626",
  dangerDefaultBorder: "#dc2626",
  dangerDefaultText: "#fff2f1",
  dangerDisabledBg: "#bd1010",
  dangerDisabledBorder: "#dc2626",
  dangerDisabledText: "#fff2f1",
  dangerHoverBg: "#e14545",
  dangerHoverBorder: "#dc2626",
  dangerHoverText: "#fff2f1",
  inputPlaceholder: "rgb(151, 151, 154)",
  modalBackground: "rgba(10, 10, 10, 0.57)",
  normalActiveBg: "#e6e6e6",
  normalActiveBorder: "#dbdbdb",
  normalActiveText: "#4a4a4a",
  normalDefaultBg: "white",
  normalDefaultBorder: "#dbdbdb",
  normalDefaultText: "#4a4a4a",
  normalDisabledBg: "white",
  normalDisabledBorder: "#dbdbdb",
  normalDisabledText: "#dbdbdb",
  normalHoverBg: "#f2f2f2",
  normalHoverBorder: "#dbdbdb",
  normalHoverText: "#4a4a4a",
  primary: "#e37857",
  primaryActiveBg: "#a75c05",
  primaryActiveBorder: "#d97706",
  primaryActiveText: "white",
  primaryDefaultBg: "#d97706",
  primaryDefaultBorder: "#d97706",
  primaryDefaultText: "white",
  primaryDisabledBg: "#a75c05",
  primaryDisabledBorder: "#d97706",
  primaryDisabledText: "white",
  primaryHoverBg: "#c06905",
  primaryHoverBorder: "#d97706",
  primaryHoverText: "white",
  text: "#4a4a4a",
  textMuted: "rgba(115, 115, 115, 1)",
})

export const palette = stylex.defineConsts({
  bakingPowder: "#60a5fa",
  bakingSoda: "#ef4444",
  diffAdded: "#5ede7aa9",
  diffRemoved: "#f26f6fad",
  favorite: "rgb(255, 48, 64)",
  focusRing: "rgb(47,129,247)",
  imageControl: "rgba(0,0,0,0.46)",
  imageOverlay: "rgba(0, 0, 0, 0.5)",
  lightboxBackdrop: "rgba(0, 0, 0, 0.8)",
  noteHighlight: "rgba(251, 242, 212, 1)",
  primaryImageStar: "#ffbf00",
  reactionHover: "hsla(0,0%,0%,0.04)",
  successBorder: "#16a34a",
  successText: "#22c55e",
  uploadBackground: "#4a4a4a",
  uploadText: "#dbdbdb",
})

export const shadows = stylex.defineConsts({
  card: "0 1px 3px 0 rgba(0, 0, 0, 0.1), 0 1px 2px -1px rgba(0, 0, 0, 0.1)",
  input: "inset 0 1px 2px rgba(10,10,10,0.1)",
  modal:
    "0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 8px 10px -6px rgba(0, 0, 0, 0.1)",
  popover:
    "0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -4px rgba(0, 0, 0, 0.1)",
})

export const fontSizes = stylex.defineConsts({
  xs: "0.75rem",
  sm: "0.875rem",
  base: "1rem",
  lg: "1.125rem",
  xl: "1.25rem",
  "2xl": "1.5rem",
  "3xl": "1.875rem",
  "4xl": "2.25rem",
})

export const lineHeights = stylex.defineConsts({
  xs: "1rem",
  sm: "1.25rem",
  base: "1.5rem",
  lg: "1.75rem",
  xl: "1.75rem",
  "2xl": "2rem",
  "3xl": "2.25rem",
  "4xl": "2.5rem",
})

export const fonts = stylex.defineConsts({
  serif: 'ui-serif, Georgia, Cambria, "Times New Roman", Times, serif',
})

export const durations = stylex.defineConsts({
  fast: "120ms",
})
