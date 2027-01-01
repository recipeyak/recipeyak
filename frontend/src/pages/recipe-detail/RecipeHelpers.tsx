import * as stylex from "@stylexjs/stylex"
import React from "react"

import { text } from "@/textStyles"

const styles = stylex.create({
  title: {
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
  return (
    <h2 {...stylex.props(text["2xl"], styles.title, xstyle)}>{children}</h2>
  )
}
