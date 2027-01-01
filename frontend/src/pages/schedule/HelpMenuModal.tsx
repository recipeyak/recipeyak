import * as stylex from "@stylexjs/stylex"
import React from "react"

import { Modal } from "@/components/Modal"
import { Kbd } from "@/pages/schedule/Kbd"

const styles = stylex.create({
  text: {
    marginInline: "0.25rem",
  },
  column: {
    marginTop: "0.5rem",
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  helpMenuModalText: {
    fontWeight: 500,
  },
  helpMenuModalColumn: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  row: {
    display: "flex",
    gap: "0.25rem",
  },
})

const keybinds = [
  {
    key: ["Delete", "#"],
    description: "Remove a scheduled recipe",
  },
  {
    key: "?",
    description: "Toggle help menu",
  },
]

const hints = [
  {
    title: "Schedule a recipe",
    description: "Press the 'schedule' button.",
  },
  {
    title: "Delete a recipe",
    description: "Click calendar recipe > Remove.",
  },
]

interface IKeyBindProps {
  readonly bind: string | ReadonlyArray<string>
}

function KeyBind({ bind }: IKeyBindProps) {
  return (
    <div>
      {typeof bind === "string" ? (
        <Kbd key={bind}>{bind}</Kbd>
      ) : (
        bind.map((k, i) => (
          <React.Fragment key={k}>
            {i !== 0 ? <span {...stylex.props(styles.text)}>or</span> : null}
            <Kbd key={k}>{k}</Kbd>
          </React.Fragment>
        ))
      )}
    </div>
  )
}

export default function HelpMenuModal({
  show,
  onOpenChange,
}: {
  show: boolean
  onOpenChange: (_: boolean) => void
}) {
  return (
    <Modal
      isOpen={show}
      onOpenChange={onOpenChange}
      title="Keybinds & Tips"
      children={
        <div {...stylex.props(styles.column)}>
          <div>
            <div {...stylex.props(styles.helpMenuModalText)}>Keybinds</div>
            <div {...stylex.props(styles.helpMenuModalColumn)}>
              {keybinds.map((keybind) => (
                <div key={keybind.description}>
                  <div {...stylex.props(styles.helpMenuModalText)}>
                    {keybind.description}
                  </div>
                  <div {...stylex.props(styles.row)}>
                    <span>Press</span>
                    <KeyBind bind={keybind.key} key={keybind.description} />
                  </div>
                </div>
              ))}
            </div>
          </div>
          <div>
            <div {...stylex.props(styles.helpMenuModalText)}>Tips</div>
            <div {...stylex.props(styles.helpMenuModalColumn)}>
              {hints.map((hint) => (
                <div key={hint.title}>
                  <div {...stylex.props(styles.helpMenuModalText)}>
                    {hint.title}
                  </div>
                  <div>{hint.description}</div>
                </div>
              ))}
            </div>
          </div>
        </div>
      }
    />
  )
}
