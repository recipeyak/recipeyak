import * as stylex from "@stylexjs/stylex"
import { useState } from "react"

import { Button } from "@/components/Buttons"
import { BetterLabel } from "@/components/Label"
import { PasswordInput } from "@/components/PasswordInput"
import { TextInput } from "@/components/TextInput"
import { errorMessage } from "@/http"
import { useAuthEmailChange } from "@/queries/useAuthEmailChange"
import { toast } from "@/toast"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
  },
  column: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
  },
  changeEmailColumn: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.25rem",
  },
  editForm: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  row: {
    display: "flex",
    gap: "0.5rem",
  },
})

export function ChangeEmail(props: { email: string }) {
  const requestEmailChange = useAuthEmailChange()
  const [email, setEmail] = useState(props.email)
  const [password, setPassword] = useState("")
  const [isEditing, setIsEditing] = useState(false)
  const cancelEdit = () => {
    setEmail(props.email)
    setPassword("")
    setIsEditing(false)
  }
  return (
    <form
      {...stylex.props(styles.root)}
      onSubmit={(e) => {
        e.preventDefault()
        requestEmailChange.mutate(
          {
            email,
            password,
          },
          {
            onSuccess: () => {
              setPassword("")
              setIsEditing(false)
              toast.success("updated email")
            },
            onError: (error) => {
              const message = errorMessage(error)
              toast.error(
                message != null
                  ? `Problem updating email: ${message}`
                  : "Problem updating email",
              )
            },
          },
        )
      }}
    >
      <div {...stylex.props(styles.column)}>
        <BetterLabel>Email</BetterLabel>
        <div {...stylex.props(styles.changeEmailColumn)}>
          {isEditing ? (
            <div {...stylex.props(styles.editForm)}>
              <TextInput
                onKeyDown={(e) => {
                  if (e.key === "Escape") {
                    cancelEdit()
                  }
                }}
                autoFocus
                value={email}
                onChange={(e) => {
                  setEmail(e.target.value)
                }}
                placeholder="New email"
                name="email"
              />
              <PasswordInput
                onKeyDown={(e) => {
                  if (e.key === "Escape") {
                    cancelEdit()
                  }
                }}
                value={password}
                onChange={(e) => {
                  setPassword(e.target.value)
                }}
                placeholder="Current password"
                autoComplete="current-password"
                name="password"
              />
            </div>
          ) : (
            <span>{props.email}</span>
          )}
          {isEditing ? (
            <div {...stylex.props(styles.row)}>
              <Button
                disabled={requestEmailChange.isPending}
                size="small"
                onClick={() => {
                  cancelEdit()
                }}
              >
                Cancel
              </Button>
              <Button
                variant="primary"
                size="small"
                type="submit"
                loading={requestEmailChange.isPending}
              >
                Update Email
              </Button>
            </div>
          ) : (
            <Button
              size="small"
              onClick={() => {
                setEmail(props.email)
                setIsEditing(true)
              }}
            >
              Change email
            </Button>
          )}
        </div>
      </div>
    </form>
  )
}
