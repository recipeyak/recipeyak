import * as stylex from "@stylexjs/stylex"

import { XStyle } from "@/xstyle"

const styles = stylex.create({
  focusRing: {
    outlineStyle: { default: null, ":focus-visible": "solid" },
    outlineWidth: { default: null, ":focus-visible": "3px" },
    outlineOffset: { default: null, ":focus-visible": "-2px" },
    outlineColor: { default: null, ":focus-visible": "rgb(47,129,247)" },
  },
  noFocusRing: {
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
})

export function focusVisibleStyles(isFocusVisible: boolean): XStyle {
  return isFocusVisible ? styles.focusRing : styles.noFocusRing
}
