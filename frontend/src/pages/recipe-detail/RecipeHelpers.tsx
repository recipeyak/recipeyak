import * as stylex from "@stylexjs/stylex"
import React from "react"

import { XStyle } from "@/xstyle"

const styles = stylex.create({
  title: {
    fontSize: "1.5rem",
    lineHeight: "2rem",
    fontWeight: 700,
  },
})

export function SectionTitle({
  children,
  xstyle,
}: {
  children: React.ReactNode
  xstyle?: XStyle
}) {
  return <h2 {...stylex.props(styles.title, xstyle)}>{children}</h2>
}
