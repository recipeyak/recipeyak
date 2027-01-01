import * as stylex from "@stylexjs/stylex"
import { ForwardedRef, forwardRef } from "react"

import { fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  label: {
    display: "block",
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    fontWeight: 600,
  },
  betterLabel: {
    marginRight: "0.75rem",
    fontWeight: 700,
  },
  cursor: {
    cursor: "move",
  },
})

export function Label({
  children,
  htmlFor,
}: {
  children: React.ReactNode
  htmlFor?: string
}) {
  return (
    <label
      htmlFor={htmlFor}
      {...stylex.props(styles.label)}
      children={children}
    />
  )
}

export const BetterLabel = forwardRef(
  (
    {
      children,
      cursor,
      xstyle,
      ...props
    }: {
      htmlFor?: string
      children: React.ReactNode
      cursor?: "move"
      xstyle?: stylex.StyleXStyles
    },
    ref: ForwardedRef<HTMLLabelElement>,
  ) => {
    return (
      <label
        ref={ref}
        {...stylex.props(styles.betterLabel, cursor && styles.cursor, xstyle)}
        children={children}
        {...props}
      />
    )
  },
)
