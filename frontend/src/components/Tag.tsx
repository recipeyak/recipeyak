import * as stylex from "@stylexjs/stylex"

import { colors, fontSizes } from "@/tokens.stylex"

const styles = stylex.create({
  tag: {
    display: "inline-flex",
    height: "2em",
    alignItems: "center",
    justifyContent: "center",
    whiteSpace: "nowrap",
    borderRadius: "9999px",
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.875em",
    fontSize: fontSizes.xs,
    lineHeight: 1.5,
    color: colors.text,
  },
  normalWeight: {
    fontWeight: 400,
  },
  selectable: {
    cursor: "auto",
    userSelect: "text",
  },
})

export function Tag({
  children,
  fontWeight,
  selectable,
}: {
  children: React.ReactNode
  fontWeight?: "normal"
  selectable?: boolean
}) {
  return (
    <span
      {...stylex.props(
        styles.tag,
        fontWeight && styles.normalWeight,
        selectable && styles.selectable,
      )}
    >
      {children}
    </span>
  )
}
