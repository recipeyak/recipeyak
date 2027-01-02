import * as stylex from "@stylexjs/stylex"

import { breakpoints, colors } from "@/tokens.stylex"

export const shared = stylex.create({
  noOutline: {
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  menuDivider: {
    marginBlock: "0.25rem",
    height: "1px",
    backgroundColor: colors.border,
  },
  linkButton: {
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    fontWeight: 500,
  },
  authPanel: {
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    backgroundColor: colors.background,
    padding: "0.75rem",
    color: colors.text,
  },
})
