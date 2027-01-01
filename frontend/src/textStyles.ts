import * as stylex from "@stylexjs/stylex"

import { fontSizes, lineHeights } from "@/tokens.stylex"

export const text = stylex.create({
  xs: {
    fontSize: fontSizes.xs,
    lineHeight: lineHeights.xs,
  },
  sm: {
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
  },
  base: {
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
  },
  lg: {
    fontSize: fontSizes.lg,
    lineHeight: lineHeights.lg,
  },
  xl: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
  },
  "2xl": {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
  "3xl": {
    fontSize: fontSizes["3xl"],
    lineHeight: lineHeights["3xl"],
  },
  "4xl": {
    fontSize: fontSizes["4xl"],
    lineHeight: lineHeights["4xl"],
  },
})
