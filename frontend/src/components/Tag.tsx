import * as stylex from "@stylexjs/stylex"

import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  text: {
    display: "inline-flex",
    height: "2em",
    alignItems: "center",
    justifyContent: "center",
    whiteSpace: "nowrap",
    borderRadius: "290486px",
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.875em",
    fontSize: "0.75rem",
    lineHeight: 1.5,
    color: colors.text,
  },
  fontWeight: {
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
        styles.text,
        fontWeight && styles.fontWeight,
        selectable && styles.selectable,
      )}
    >
      {children}
    </span>
  )
}
