import * as stylex from "@stylexjs/stylex"
import { Popover as AriaPopover } from "react-aria-components"

import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    width: "14rem",
    transformOrigin: "top left",
    overflow: "auto",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
    padding: "0.5rem",
    boxShadow:
      "0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -4px rgba(0, 0, 0, 0.1)",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
})

export function MenuPopover({ children }: { children: React.ReactNode }) {
  return <AriaPopover {...stylex.props(styles.root)}>{children}</AriaPopover>
}
