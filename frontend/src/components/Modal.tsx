import * as stylex from "@stylexjs/stylex"
import React from "react"
import { Dialog, Modal as AriaModal, ModalOverlay } from "react-aria-components"

import { ModalCloseButton } from "@/components/CloseButton"
import { breakpoints, colors, shadows } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    position: "fixed",
    inset: 0,
    zIndex: 1000,
    display: "flex",
    minHeight: "100%",
    justifyContent: "center",
    overflowY: "auto",
    backgroundColor: colors.modalBackground,
    padding: { default: null, [breakpoints.sm]: "0.75rem" },
  },
  modal: {
    height: "100%",
    width: "100%",
    overflow: "hidden",
    backgroundColor: colors.backgroundCard,
    padding: "1.5rem",
    boxShadow: shadows.modal,
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
    borderRadius: { default: null, [breakpoints.sm]: "0.375rem" },
  },
  floating: {
    marginTop: { default: null, [breakpoints.sm]: "8vh" },
    height: { default: "100%", [breakpoints.sm]: "max-content" },
    maxWidth: { default: null, [breakpoints.sm]: "28rem" },
  },
  dialog: {
    height: "100%",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  content: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
  },
  header: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "0.5rem",
  },
})

export function Modal({
  isOpen,
  onOpenChange,
  children,
  title,
  full = false,
}: {
  title: React.ReactNode
  isOpen?: boolean
  onOpenChange?: ((_: boolean) => void) | undefined
  children: React.ReactNode | ((_: { close: () => void }) => React.ReactNode)
  full?: boolean
}) {
  return (
    <ModalOverlay
      {...stylex.props(styles.root)}
      isDismissable
      isOpen={isOpen}
      onOpenChange={onOpenChange}
    >
      <AriaModal {...stylex.props(styles.modal, !full && styles.floating)}>
        <Dialog {...stylex.props(styles.dialog)}>
          {({ close }) => (
            <div
              onClick={(e) => {
                // disable clicking so we can put this anywhere in the DOM and
                // ensure we don't click stuff behind it
                e.stopPropagation()
              }}
              {...stylex.props(styles.content)}
            >
              <div {...stylex.props(styles.header)}>
                <div>{title}</div>
                <ModalCloseButton
                  onClose={() => {
                    close()
                  }}
                />
              </div>
              {typeof children === "function" ? children({ close }) : children}
            </div>
          )}
        </Dialog>
      </AriaModal>
    </ModalOverlay>
  )
}
