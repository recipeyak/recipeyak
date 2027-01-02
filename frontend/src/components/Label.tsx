import * as stylex from "@stylexjs/stylex"
import { ForwardedRef, forwardRef } from "react"

import { text } from "@/textStyles"

const styles = stylex.create({
  label: {
    display: "block",
    fontWeight: 600,
  },
  betterLabel: {
    marginRight: "0.75rem",
    fontWeight: 700,
  },
  draggable: {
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
      {...stylex.props(text.base, styles.label)}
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
        {...stylex.props(
          styles.betterLabel,
          cursor && styles.draggable,
          xstyle,
        )}
        children={children}
        {...props}
      />
    )
  },
)
