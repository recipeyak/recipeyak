import * as stylex from "@stylexjs/stylex"

import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  loading: {
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    color: colors.textMuted,
  },
  center: {
    textAlign: "center",
  },
  left: {
    textAlign: "left",
  },
})

export function Loader({ align = "center" }: { align?: "center" | "left" }) {
  return (
    // oxlint-disable-next-line react/forbid-elements
    <p
      {...stylex.props(
        styles.loading,
        align === "center" && styles.center,
        align === "left" && styles.left,
      )}
    >
      loading...
    </p>
  )
}
