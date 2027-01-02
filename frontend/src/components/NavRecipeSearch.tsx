import * as stylex from "@stylexjs/stylex"

import { Button } from "@/components/Buttons"
import { SearchIcon } from "@/components/SearchPalette"
import { isInputFocused } from "@/input"
import {
  breakpoints,
  colors,
  durations,
  fontSizes,
  palette,
} from "@/tokens.stylex"
import { useGlobalEvent } from "@/useGlobalEvent"
import { useMedia } from "@/useMedia"

const styles = stylex.create({
  root: {
    gridColumnStart: "2",
    gridColumnEnd: "3",
    display: "flex",
    width: { default: null, [breakpoints.sm]: "100%" },
  },
  placeholder: {
    display: { default: "none", [breakpoints.sm]: "block" },
  },
  button: {
    position: "relative",
    display: { default: "inline-flex", [breakpoints.print]: "none" },
    width: "100%",
    cursor: {
      default: "pointer",
      ":disabled": "default",
      [breakpoints.sm]: "text",
    },
    userSelect: "none",
    alignItems: "center",
    justifyContent: "flex-start",
    gap: "0.5rem",
    whiteSpace: "nowrap",
    borderRadius: "0.375rem",
    textAlign: "center",
    verticalAlign: "top",
    fontSize: fontSizes.base,
    lineHeight: 1.5,
    fontWeight: 400,
    color: colors.text,
    textDecorationLine: "none",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: {
      default: "transparent",
      ":focus-within": palette.focusRing,
    },
    outlineOffset: "-1px",
    transitionProperty: "background-color",
    transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
    transitionDuration: durations.fast,
  },
  inputButton: {
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: {
      default: colors.backgroundCard,
      ":hover": colors.backgroundCalendarDay,
    },
    paddingLeft: "0.5rem",
    paddingRight: "0.75rem",
    paddingBlock: "5px",
  },
  compactButton: {
    borderStyle: "none",
    backgroundColor: {
      default: "inherit",
      ":hover": colors.backgroundCalendarDay,
    },
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
  },
})

export function NavRecipeSearch({
  size,
  setShowPopover,
  triggerRef,
}: {
  size: number
  setShowPopover: React.Dispatch<React.SetStateAction<boolean>>
  triggerRef: React.RefObject<HTMLButtonElement | null>
}) {
  useGlobalEvent({
    keyDown(e) {
      if (e.key === "/" && !isInputFocused()) {
        e.preventDefault()
        setShowPopover(true)
      }
    },
  })

  const isSmallerOrGreater = useMedia("(min-width: 640px)")

  return (
    <div {...stylex.props(styles.root)}>
      <Button
        ref={triggerRef}
        onKeyDown={(e) => {
          if (e.key === "/") {
            // the other event handler takes care of this
            e.preventDefault()
            setShowPopover(true)
            return
          }
          // Only want to open the search for keys that would result in an input
          // in a search box since we're trying to mimic a <intut type="search"
          // /> with our button.
          // So if someone only presses a modifier, we don't want to open the
          // popover.
          //
          // Not sure this is a complete list.
          if (
            e.key === "Alt" ||
            e.key === "Control" ||
            e.key === "Meta" ||
            e.key === "Shift" ||
            e.key === "Tab" ||
            e.key === "Escape" ||
            e.key === "Delete" ||
            e.key === "Backspace" ||
            e.key === "CapsLock" ||
            // trying to trigger command palette
            (e.key === "k" && e.metaKey)
          ) {
            return
          }
          setShowPopover(true)
        }}
        onClick={() => {
          setShowPopover((s) => !s)
        }}
        children={
          <>
            <SearchIcon size={size} />
            <span {...stylex.props(styles.placeholder)}>Press / to search</span>
          </>
        }
        variant="nostyle"
        xstyle={[
          styles.button,
          isSmallerOrGreater ? styles.inputButton : styles.compactButton,
        ]}
      />
    </div>
  )
}
