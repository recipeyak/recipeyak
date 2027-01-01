import * as stylex from "@stylexjs/stylex"
import * as React from "react"

import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    position: "relative",
    display: "inline-block",
    height: "2.25em",
    maxWidth: "max-content",
    borderRadius: "0.375rem",
    verticalAlign: "top",
    fontSize: fontSizes.xs,
    lineHeight: lineHeights.xs,
    "::after": {
      content: "' '",
      pointerEvents: "none",
      position: "absolute",
      right: "1.125em",
      top: "50%",
      zIndex: 4,
      marginTop: "-0.375em",
      display: "block",
      height: "0.5em",
      width: "0.5em",
      transform: "rotate(-45deg)",
      borderTopWidth: 0,
      borderRightWidth: 0,
      borderBottomWidth: "1px",
      borderLeftWidth: "1px",
      borderStyle: "solid",
      borderColor: colors.accent,
    },
  },
  select: {
    position: "relative",
    display: "block",
    height: "2.25em",
    maxWidth: "100%",
    cursor: "pointer",
    appearance: "none",
    alignItems: "center",
    justifyContent: "flex-start",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingLeft: "calc(0.625em - 1px)",
    paddingRight: "2.5em",
    paddingBlock: "calc(0.375em - 1px)",
    verticalAlign: "top",
    fontSize: fontSizes.xs,
    lineHeight: 1.5,
    fontWeight: 600,
    color: colors.text,
    boxShadow: "none",
  },
})

export function Select(props: {
  id?: string
  value: number | string
  onChange: (e: React.ChangeEvent<HTMLSelectElement>) => void
  disabled?: boolean
  children?: React.ReactNode
}) {
  return (
    <div {...stylex.props(styles.root)}>
      {/* oxlint-disable-next-line react/forbid-elements */}
      <select {...props} {...stylex.props(styles.select)} />
    </div>
  )
}
