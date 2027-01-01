import * as stylex from "@stylexjs/stylex"
import { omit } from "lodash-es"
import { ForwardedRef, forwardRef } from "react"

import { inputStyles } from "@/components/inputStyles"
import { XStyle } from "@/xstyle"

export const EmailInput = forwardRef(
  (
    props: Omit<React.ComponentProps<"input">, "type" | "className"> & {
      error?: boolean
      xstyle?: XStyle
    },
    ref: ForwardedRef<HTMLInputElement>,
  ) => {
    return (
      // oxlint-disable-next-line react/forbid-elements
      <input
        type="email"
        autoComplete="username"
        spellCheck="false"
        autoCapitalize="none"
        {...stylex.props(inputStyles(props))}
        {...omit(props, "xstyle")}
        ref={ref}
      />
    )
  },
)
