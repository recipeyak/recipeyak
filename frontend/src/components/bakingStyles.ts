import * as stylex from "@stylexjs/stylex"

import { palette } from "@/tokens.stylex"

export const bakingStyles = stylex.create({
  soda: {
    fontWeight: 500,
    color: palette.bakingSoda,
  },
  powder: {
    fontWeight: 500,
    color: palette.bakingPowder,
  },
})
