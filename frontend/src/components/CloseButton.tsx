import * as stylex from "@stylexjs/stylex"
import { X } from "lucide-react"

import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    cursor: "pointer",
    borderStyle: "none",
    backgroundColor: "unset",
    padding: 0,
    boxShadow: "none",
  },
  container: {
    borderRadius: "9999px",
    backgroundColor: colors.backgroundCard,
    padding: "0.25rem",
    color: colors.text,
  },
  modalCloseButtonRoot: {
    position: "relative",
    display: "flex",
    width: "30px",
    height: "30px",
    flexShrink: 0,
    cursor: "pointer",
    alignItems: "center",
    justifyContent: "center",
    borderRadius: "9999px",
    borderStyle: "none",
    backgroundColor: {
      default: colors.normalHoverBg,
      ":hover": colors.normalActiveBg,
    },
    padding: 0,
    color: { default: colors.textMuted, ":hover": colors.text },
    "::before": { content: "''", position: "absolute", inset: "-7px" },
  },
})

export function CloseButton({ onClose }: { onClose?: () => void }) {
  return (
    // Workaround for https://github.com/adobe/react-spectrum/issues/1513 we use
    // a normal button instead of the react-aria one, which was causing pressing
    // close on the modal to also trigger a click on any elements behind it
    //
    // oxlint-disable-next-line react/forbid-elements
    <button
      type="button"
      onClick={onClose}
      data-testid="close modal"
      {...stylex.props(styles.root)}
    >
      <div {...stylex.props(styles.container)}>
        <X size={14} strokeWidth={3} />
      </div>
    </button>
  )
}

/**
 * Larger click target button
 */
export function ModalCloseButton({ onClose }: { onClose?: () => void }) {
  return (
    // See CloseButton for why this isn't a react-aria button.
    //
    // oxlint-disable-next-line react/forbid-elements
    <button
      onClick={onClose}
      data-testid="close modal"
      aria-label="Close"
      {...stylex.props(styles.modalCloseButtonRoot)}
    >
      <X size={16} strokeWidth={2.5} />
    </button>
  )
}
