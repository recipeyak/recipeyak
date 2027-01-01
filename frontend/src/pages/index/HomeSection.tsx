import * as stylex from "@stylexjs/stylex"
import React from "react"

import { text } from "@/textStyles"
import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    paddingBottom: "0.25rem",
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
    maxWidth: { default: null, [breakpoints.sm]: "350px" },
  },
})

export function SectionTitle({ children }: { children: React.ReactNode }) {
  return <div {...stylex.props(text.base, styles.root)}>{children}</div>
}

export function SectionContainer({ children }: { children: React.ReactNode }) {
  return (
    <div
      {...stylex.props(text.sm, styles.sectionContainer)}
      children={children}
    />
  )
}
