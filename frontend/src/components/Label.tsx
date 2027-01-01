import * as stylex from "@stylexjs/stylex"
import { ForwardedRef, forwardRef } from "react"

import { XStyle } from "@/xstyle"

const styles = stylex.create({
  label: {
    display: "block",
    fontSize: "1rem",
    lineHeight: "1.5rem",
    fontWeight: 600,
  },
  betterLabelLabel: {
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
      xstyle?: XStyle
    },
    ref: ForwardedRef<HTMLLabelElement>,
  ) => {
    return (
      <label
        ref={ref}
        {...stylex.props(
          styles.betterLabelLabel,
          cursor && styles.cursor,
          xstyle,
        )}
        children={children}
        {...props}
      />
    )
  },
)
