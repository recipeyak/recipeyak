import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import { AxiosError } from "axios"
import React, { useState } from "react"
import { Link, RouteComponentProps, useHistory } from "react-router-dom"

import { login } from "@/auth"
import { Button } from "@/components/Buttons"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Label } from "@/components/Label"
import { AuthPage } from "@/components/Page"
import { PasswordInput } from "@/components/PasswordInput"
import { pathHome, pathLogin } from "@/paths"
import { useAuthPasswordResetConfirm } from "@/queries/useAuthPasswordResetConfirm"
import { toast } from "@/toast"
import { breakpoints, colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  panel: {
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    backgroundColor: colors.background,
    padding: "0.75rem",
    color: colors.text,
  },
  title: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
  },
  actions: {
    display: "flex",
    justifyContent: "space-between",
  },
})

type RouteProps = RouteComponentProps<{ uid: string; token: string }>

function formatError(error: unknown) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  if (err == null) {
    return {}
  }
  if (err.response?.status === 400) {
    // oxlint-disable-next-line typescript/no-unsafe-assignment
    const data: {
      token?: string[]
      new_password1?: string[]
      new_password2?: string[]
      uid?: string[]
      non_field_errors?: string[]
    } = err.response?.data

    const tokenData =
      data["token"]?.map((x: unknown) => "token: " + String(x)) ?? []
    const uidData = data["uid"]?.map((x: unknown) => "uid: " + String(x)) ?? []
    const nonFieldErrors = (data["non_field_errors"] ?? [])
      .concat(tokenData)
      .concat(uidData)

    return {
      newPassword1: data["new_password1"],
      newPassword2: data["new_password2"],
      nonFieldErrors,
    }
  }
  return {}
}

export function PasswordResetConfirmPage(props: RouteProps) {
  const [newPassword1, setNewPassword1] = useState("")
  const [newPassword2, setNewPassword2] = useState("")
  const resetPassword = useAuthPasswordResetConfirm()
  const uid = props.match.params.uid
  const token = props.match.params.token
  const history = useHistory()
  const queryClient = useQueryClient()

  const handleReset = (e: React.FormEvent) => {
    e.preventDefault()
    resetPassword.mutate(
      {
        uid,
        token,
        newPassword1,
        newPassword2,
      },
      {
        onSuccess: (res) => {
          void login(res, queryClient).then(() => {
            history.push(pathHome({}))
          })
        },
        onSettled: () => {
          setNewPassword1("")
          setNewPassword2("")
        },
        onError: () => {
          toast.error("uh oh! problem resetting password")
        },
      },
    )
  }

  const errors = formatError(resetPassword.error)

  return (
    <AuthPage title="Password Reset">
      <div {...stylex.props(styles.panel)}>
        <form onSubmit={handleReset}>
          <h1 {...stylex.props(styles.title)}>Password Reset Confirmation</h1>

          <FormErrorHandler error={errors.nonFieldErrors} />

          <div>
            <Label>Password</Label>
            <PasswordInput
              autoFocus
              onChange={(e) => {
                setNewPassword1(e.target.value)
              }}
              name="newPassword1"
              value={newPassword1}
            />
            <FormErrorHandler error={errors.newPassword1} />
          </div>

          <div>
            <Label>Password Again</Label>
            <PasswordInput
              onChange={(e) => {
                setNewPassword2(e.target.value)
              }}
              name="newPassword2"
              value={newPassword2}
            />
            <FormErrorHandler error={errors.newPassword2} />
          </div>

          <div {...stylex.props(styles.actions)}>
            <Button
              variant="primary"
              loading={resetPassword.isPending}
              type="submit"
            >
              Change Password
            </Button>

            <Link to={pathLogin({})}>To Login</Link>
          </div>
        </form>
      </div>
    </AuthPage>
  )
}
