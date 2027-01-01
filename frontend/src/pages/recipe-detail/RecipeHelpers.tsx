import * as stylex from "@stylexjs/stylex"
import React from "react"

import { fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  title: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
    fontWeight: 700,
  },
})

export function SectionTitle({
  children,
  xstyle,
}: {
  children: React.ReactNode
  xstyle?: stylex.StyleXStyles
}) {
  return <h2 {...stylex.props(styles.title, xstyle)}>{children}</h2>
}
