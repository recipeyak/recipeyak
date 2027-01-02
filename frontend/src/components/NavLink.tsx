import * as stylex from "@stylexjs/stylex"
import { Link } from "react-aria-components"

import { shared } from "@/sharedStyles"
import { colors, durations, fontSizes, palette } from "@/tokens.stylex"

const styles = stylex.create({
  link: {
    display: "flex",
    flexShrink: 0,
    flexGrow: 0,
    cursor: "pointer",
    alignItems: "center",
    justifyContent: "center",
    gap: "0.5rem",
    borderRadius: "0.375rem",
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
    fontSize: fontSizes.sm,
    fontWeight: 500,
    lineHeight: 1.5,
    color: colors.text,
    transitionProperty: "background",
    transitionTimingFunction: "ease-out",
    transitionDuration: durations.fast,
  },
  hovered: {
    backgroundColor: colors.backgroundCalendarDay,
  },
  pressed: {
    backgroundColor: colors.border,
  },
  focusVisible: {
    outlineWidth: { default: null, ":focus-visible": "3px" },
    outlineOffset: { default: null, ":focus-visible": "-2px" },
    outlineColor: { default: null, ":focus-visible": palette.focusRing },
  },
})

export const NavLink = ({
  to,
  children,
  xstyle,
}: {
  to: string
  children?: React.ReactNode
  xstyle?: stylex.StyleXStyles
}) => {
  return (
    <Link
      href={to}
      className={(p) =>
        stylex.props(
          styles.link,
          p.isHovered && styles.hovered,
          p.isPressed && styles.pressed,
          p.isFocusVisible ? styles.focusVisible : shared.noOutline,
          xstyle,
        ).className ?? ""
      }
      children={children}
    />
  )
}
