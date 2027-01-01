import * as stylex from "@stylexjs/stylex"
import React from "react"

import { breakpoints, colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    paddingBottom: "0.25rem",
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    fontWeight: 500,
  },
  sectionContainer: {
    width: { default: "100%", [breakpoints.sm]: "350px" },
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
    padding: "0.75rem",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    maxWidth: { default: null, [breakpoints.sm]: "350px" },
  },
})

export function SectionTitle({ children }: { children: React.ReactNode }) {
  return <div {...stylex.props(styles.root)}>{children}</div>
}

export function SectionContainer({ children }: { children: React.ReactNode }) {
  return <div {...stylex.props(styles.sectionContainer)} children={children} />
}
