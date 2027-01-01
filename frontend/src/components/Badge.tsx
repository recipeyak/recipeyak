import * as stylex from "@stylexjs/stylex"

import { fontSizes, lineHeights, palette } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    borderRadius: "1.5rem",
    borderWidth: "1px",
    borderStyle: "solid",
    paddingInline: "0.5rem",
    paddingBlock: 0,
    textAlign: "center",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 500,
  },
  success: {
    borderColor: palette.successBorder,
    color: palette.successText,
  },
  error: {
    borderColor: palette.errorBorder,
    color: palette.errorText,
  },
})

export function Badge({
  status,
  children,
}: {
  status: "success" | "error"
  children: React.ReactNode
}) {
  return (
    <div
      {...stylex.props(
        styles.root,
        status === "success" && styles.success,
        status === "error" && styles.error,
      )}
    >
      {children}
    </div>
  )
}
