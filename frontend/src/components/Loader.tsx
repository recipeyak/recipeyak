import * as stylex from "@stylexjs/stylex"

import { text } from "@/textStyles"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  loading: {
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
        text.sm,
        styles.loading,
        align === "center" && styles.center,
        align === "left" && styles.left,
      )}
    >
      loading...
    </p>
  )
}
