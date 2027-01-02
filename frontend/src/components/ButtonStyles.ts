import * as stylex from "@stylexjs/stylex"

import { shared } from "@/sharedStyles"
import { palette } from "@/tokens.stylex"

const styles = stylex.create({
  focusRing: {
    outlineStyle: { default: null, ":focus-visible": "solid" },
    outlineWidth: { default: null, ":focus-visible": "3px" },
    outlineOffset: { default: null, ":focus-visible": "-2px" },
    outlineColor: { default: null, ":focus-visible": palette.focusRing },
  },
})

export function focusVisibleStyles(
  isFocusVisible: boolean,
): stylex.StyleXStyles {
  return isFocusVisible ? styles.focusRing : shared.noOutline
}
