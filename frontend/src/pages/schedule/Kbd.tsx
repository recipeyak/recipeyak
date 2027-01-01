import * as stylex from "@stylexjs/stylex"

import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    borderRadius: "0.25rem",
    borderTopWidth: "1px",
    borderRightWidth: "1px",
    borderBottomWidth: "2px",
    borderLeftWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.background,
    paddingInline: "0.2rem",
    paddingBlock: "0.1rem",
    color: colors.text,
  },
})

export function Kbd({ children }: { children: React.ReactNode }) {
  return <kbd {...stylex.props(styles.root)}>{children}</kbd>
}
