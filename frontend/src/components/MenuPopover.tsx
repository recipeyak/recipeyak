import * as stylex from "@stylexjs/stylex"
import { Popover as AriaPopover } from "react-aria-components"

import { shared } from "@/sharedStyles"
import { colors, shadows } from "@/tokens.stylex"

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
    boxShadow: shadows.popover,
  },
})

export function MenuPopover({ children }: { children: React.ReactNode }) {
  return (
    <AriaPopover {...stylex.props(shared.noOutline, styles.root)}>
      {children}
    </AriaPopover>
  )
}
