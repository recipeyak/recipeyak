import * as stylex from "@stylexjs/stylex"
import React from "react"

import { Modal } from "@/components/Modal"
import { Kbd } from "@/pages/schedule/Kbd"

const styles = stylex.create({
  or: {
    marginInline: "0.25rem",
  },
  content: {
    marginTop: "0.5rem",
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  heading: {
    fontWeight: 500,
  },
  entries: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  keybind: {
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
            {i !== 0 ? <span {...stylex.props(styles.or)}>or</span> : null}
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
        <div {...stylex.props(styles.content)}>
          <div>
            <div {...stylex.props(styles.heading)}>Keybinds</div>
            <div {...stylex.props(styles.entries)}>
              {keybinds.map((keybind) => (
                <div key={keybind.description}>
                  <div {...stylex.props(styles.heading)}>
                    {keybind.description}
                  </div>
                  <div {...stylex.props(styles.keybind)}>
                    <span>Press</span>
                    <KeyBind bind={keybind.key} key={keybind.description} />
                  </div>
                </div>
              ))}
            </div>
          </div>
          <div>
            <div {...stylex.props(styles.heading)}>Tips</div>
            <div {...stylex.props(styles.entries)}>
              {hints.map((hint) => (
                <div key={hint.title}>
                  <div {...stylex.props(styles.heading)}>{hint.title}</div>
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
