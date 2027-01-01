import * as stylex from "@stylexjs/stylex"
import * as React from "react"
import { useEffect, useRef } from "react"
// oxlint-disable-next-line no-restricted-imports
import TextareaAutosize from "react-textarea-autosize"

import { colors, fontSizes, lineHeights, shadows } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    position: "relative",
    zIndex: 1,
    display: "block",
    width: "100%",
    minWidth: "100%",
    maxWidth: "100%",
    resize: "vertical",
    appearance: "none",
    alignItems: "center",
    justifyContent: "flex-start",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.75rem",
    paddingBlock: "0.5rem",
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    color: colors.text,
    boxShadow: shadows.input,
    transitionProperty: "border-color,box-shadow",
    transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
    transitionDuration: "200ms",
    "::placeholder": { color: colors.inputPlaceholder },
  },
  error: {
    borderColor: colors.danger,
  },
  notMinimized: {
    maxHeight: "600px",
    minHeight: "120px",
    lineHeight: 1.5,
  },
  bottomFlat: {
    borderBottomRightRadius: "unset",
    borderBottomLeftRadius: "unset",
  },
})

/** only run the function once on mount */
function useOnMount(cb: () => void) {
  const isMounted = useRef(false)
  const cbRef = useRef(cb)
  useEffect(() => {
    if (!isMounted.current) {
      cbRef.current()
      isMounted.current = true
    }
  }, [])
}

export function Textarea({
  isError,
  minimized,
  bottomFlat,
  inputRef,
  ...props
}: Omit<
  React.ComponentProps<typeof TextareaAutosize>,
  "className" | "ref" | "inputRef" | "value" | "defaultValue"
> & {
  isError?: boolean
  minimized?: boolean
  bottomFlat?: boolean
  inputRef?: React.RefObject<HTMLTextAreaElement | null>
  value?: string
  defaultValue?: string
}) {
  const inputRef_ = useRef<HTMLTextAreaElement>(null)
  const ref = inputRef ?? inputRef_
  useOnMount(() => {
    // workaround for https://stackoverflow.com/q/4360542/3720597 onfocus not
    // being called when autoFocus is used to focus the element
    const val = props.value ?? props.defaultValue
    if (props.autoFocus && val != null) {
      // Move cursor to the end of the input when we mount the text area -- it's
      // a nicer experience than the default of the start of the textarea
      ref.current?.setSelectionRange(val.length, val.length)
    }
  })
  return (
    <TextareaAutosize
      // Without explicit hints iOS Safari guesses the field type and can offer
      // credit card AutoFill instead of normal prose typing behavior.
      //
      // Safari ignores autocomplete="off". Putting "search" in the name is a
      // reported workaround for Safari AutoFill (tested for address fields):
      // https://bytes.grubhub.com/disabling-safari-autofill-for-a-single-line-address-input-b83137b5b1c7
      name="search"
      autoComplete="off"
      autoCorrect="on"
      autoCapitalize="sentences"
      spellCheck
      {...props}
      ref={ref}
      {...stylex.props(
        styles.root,
        isError && styles.error,
        !minimized && styles.notMinimized,
        bottomFlat && styles.bottomFlat,
      )}
    />
  )
}
