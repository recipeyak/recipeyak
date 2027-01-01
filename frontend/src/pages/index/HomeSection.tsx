import * as stylex from "@stylexjs/stylex"
import React from "react"

import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    paddingBottom: "0.25rem",
    fontSize: "1rem",
    lineHeight: "1.5rem",
    fontWeight: 500,
  },
  sectionContainerRoot: {
    width: { default: "100%", [breakpoints.sm]: "350px" },
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
    padding: "0.75rem",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    maxWidth: { default: null, [breakpoints.sm]: "350px" },
  },
})

export function SectionTitle({ children }: { children: React.ReactNode }) {
  return <div {...stylex.props(styles.root)}>{children}</div>
}

export function SectionContainer({ children }: { children: React.ReactNode }) {
  return (
    <div {...stylex.props(styles.sectionContainerRoot)} children={children} />
  )
}
