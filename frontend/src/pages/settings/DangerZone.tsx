import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import { useState } from "react"
import { DialogTrigger } from "react-aria-components"
import { useHistory } from "react-router-dom"

import { logout } from "@/auth"
import { Button } from "@/components/Buttons"
import { Modal } from "@/components/Modal"
import { TextInput } from "@/components/TextInput"
import { errorMessage, errorStatus } from "@/http"
import { pathLogin } from "@/paths"
import { useUserDelete } from "@/queries/useUserDelete"
import { toast } from "@/toast"
import { fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.25rem",
  },
  label: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
    fontWeight: 700,
  },
  dialogContent: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
})

export function DangerZone() {
  const deleteUser = useUserDelete()
  const history = useHistory()
  const queryClient = useQueryClient()
  const deleteUserAccount = () => {
    deleteUser.mutate(undefined, {
      onSuccess: () => {
        logout(queryClient)
        history.push(pathLogin({}))
        toast("Account deleted")
      },
      onError: (error: unknown) => {
        if (error == null) {
          return
        }
        const message =
          errorStatus(error) === 403 ? errorMessage(error) : undefined
        toast.error(message ?? "failed to delete account")
      },
    })
  }
  const [value, setValue] = useState("")
  return (
    <div {...stylex.props(styles.root)}>
      <label {...stylex.props(styles.label)}>Danger Zone</label>
      <DialogTrigger>
        <Button size="small" variant="danger">
          Permanently Delete My Account
        </Button>
        <Modal title={"Delete Your Account"}>
          <div {...stylex.props(styles.dialogContent)}>
            <div>Are you sure you want to permanently delete your account?</div>
            <div>
              Please type, 'delete my account', to irrevocably delete your
              account
            </div>
            <TextInput
              value={value}
              onChange={(e) => {
                setValue(e.target.value)
              }}
            />
            <div {...stylex.props(styles.dialogActions)}>
              <Button>Cancel</Button>
              <Button
                variant="danger"
                loading={deleteUser.isPending}
                onClick={() => {
                  if (value.toLowerCase() !== "delete my account") {
                    toast.error("Please type 'delete my account'")
                    setValue("")
                  } else {
                    deleteUserAccount()
                  }
                }}
              >
                Delete
              </Button>
            </div>
          </div>
        </Modal>
      </DialogTrigger>
    </div>
  )
}
