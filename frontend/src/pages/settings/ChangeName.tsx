import * as stylex from "@stylexjs/stylex"
import React from "react"

import { Button } from "@/components/Buttons"
import { BetterLabel } from "@/components/Label"
import { TextInput } from "@/components/TextInput"
import { useUserUpdate } from "@/queries/useUserUpdate"
import { toast } from "@/toast"

const styles = stylex.create({
  root: {
    display: "flex",
    alignItems: "center",
  },
  column: {
    display: "flex",
    flexDirection: "column",
  },
  changeNameColumn: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.25rem",
  },
  row: {
    display: "flex",
    gap: "0.5rem",
  },
  changeNameRow: {
    display: "flex",
    gap: "0.25rem",
  },
})

export function ChangeName(props: { initialValue: string }) {
  const [editing, setEditing] = React.useState(false)
  const [name, setName] = React.useState(props.initialValue)
  const updateUser = useUserUpdate()
  function cancelEdit() {
    setEditing(false)
    setName(props.initialValue)
  }
  React.useEffect(() => {
    setName(props.initialValue)
  }, [props.initialValue])
  return (
    <form
      {...stylex.props(styles.root)}
      onSubmit={(e) => {
        e.preventDefault()
        updateUser.mutate(
          { name },
          {
            onSuccess: () => {
              setEditing(false)
            },
            onError: () => {
              toast.error("failed to update name")
            },
          },
        )
      }}
    >
      <div {...stylex.props(styles.column)}>
        <BetterLabel>Name</BetterLabel>
        <div {...stylex.props(styles.changeNameColumn)}>
          <div {...stylex.props(styles.row)}>
            {editing ? (
              <TextInput
                onKeyDown={(e) => {
                  if (e.key === "Escape") {
                    cancelEdit()
                  }
                }}
                autoFocus
                defaultValue={name}
                onChange={(val) => {
                  setName(val.target.value)
                }}
              />
            ) : (
              <span>{name}</span>
            )}
          </div>
          {editing ? (
            <div {...stylex.props(styles.changeNameRow)}>
              <Button type="button" size="small" onClick={cancelEdit}>
                Cancel
              </Button>
              <Button variant="primary" size="small" type="submit">
                Update Name
              </Button>
            </div>
          ) : (
            <Button
              size="small"
              onClick={() => {
                setEditing((s) => !s)
              }}
            >
              Change name
            </Button>
          )}
        </div>
      </div>
    </form>
  )
}
