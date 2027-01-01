import * as stylex from "@stylexjs/stylex"
import { omit } from "lodash-es"
import { ForwardedRef, forwardRef } from "react"

import { inputStyles } from "@/components/inputStyles"
import { XStyle } from "@/xstyle"

export const SearchInput = forwardRef(
  (
    props: Omit<
      React.ComponentProps<"input">,
      | "type"
      | "className"
      | "autoComplete"
      | "spellCheck"
      | "autoCapitalize"
      | "autoCorrect"
    > & {
      error?: boolean
      xstyle?: XStyle
    },
    ref: ForwardedRef<HTMLInputElement>,
  ) => {
    return (
      // oxlint-disable-next-line react/forbid-elements
      <input
        {...omit(props, "xstyle")}
        type="search"
        autoComplete="off"
        autoCapitalize="off"
        autoCorrect="off"
        spellCheck="false"
        {...stylex.props(props.xstyle ?? inputStyles(props))}
        ref={ref}
      />
    )
  },
)
