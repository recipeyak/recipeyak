import * as stylex from "@stylexjs/stylex"
// oxlint-disable-next-line no-restricted-imports
import { MenuItem as AriaMenuItem, MenuItemProps } from "react-aria-components"

import { shared } from "@/sharedStyles"
import { colors, durations, palette } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    borderRadius: "0.25rem",
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
  },
  notInfo: {
    cursor: "pointer",
    transitionProperty: "background",
    transitionDuration: durations.fast,
    transitionTimingFunction: "ease-out",
    backgroundColor: { default: null, ":hover": colors.border },
  },
  focusVisible: {
    outlineWidth: { default: null, ":focus-visible": "3px" },
    outlineOffset: { default: null, ":focus-visible": "-2px" },
    outlineColor: { default: null, ":focus-visible": palette.focusRing },
  },
  destructive: {
    color: colors.danger,
  },
})

export function MenuItem(
  props: Omit<MenuItemProps, "className"> & {
    isInfo?: boolean
    isDestructive?: boolean
  },
) {
  return (
    <AriaMenuItem
      {...props}
      className={(p) =>
        stylex.props(
          styles.root,
          !props.isInfo && styles.notInfo,
          p.isFocusVisible ? styles.focusVisible : shared.noOutline,
          props.isDestructive && styles.destructive,
        ).className ?? ""
      }
    />
  )
}
