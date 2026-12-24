import { useQueryClient } from "@tanstack/react-query"
import { AxiosError } from "axios"
import React, { useState } from "react"
import { useHistory } from "react-router"

import { Button } from "@/components/Buttons"
import { Label } from "@/components/Label"
import { Loader } from "@/components/Loader"
import { NavPage } from "@/components/Page"
import { PasswordInput } from "@/components/PasswordInput"
import { pathHome } from "@/paths"
import { useAuthPasswordChange } from "@/queries/useAuthPasswordChange"
import { useAuthPasswordSet } from "@/queries/useAuthPasswordSet"
import { cacheUpsertUser, useUserFetch } from "@/queries/useUserFetch"
import { toast } from "@/toast"

function formatError(error: unknown) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  if (err == null) {
    return
  }
  if (err.response?.status === 400) {
    // oxlint-disable-next-line typescript/no-unsafe-assignment
    const data: {
      error?: {
        code?: "invalid_password" | "mismatched_passwords"
        message?: string
      }
    } = err.response.data
    return data.error
  }
  return
}

export function PasswordChangePage() {
  const user = useUserFetch()
  if (!user.isSuccess) {
    return (
      <NavPage title="Password">
        <Loader />
      </NavPage>
    )
  }
  return <PasswordForm hasPassword={user.data.has_password} />
}

function PasswordForm({ hasPassword }: { hasPassword: boolean }) {
  const [oldPassword, setOldPassword] = useState("")
  const [newPassword, setNewPassword] = useState("")
  const [newPasswordAgain, setNewPasswordAgain] = useState("")
  const passwordChange = useAuthPasswordChange()
  const passwordSet = useAuthPasswordSet()
  const history = useHistory()
  const queryClient = useQueryClient()
  const title = hasPassword ? "Password Change" : "Set Password"

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    const newPasswords = {
      password1: newPassword,
      password2: newPasswordAgain,
    }
    const onSuccess = () => {
      history.push(pathHome({}))
      toast.success("Successfully updated password")
      cacheUpsertUser(queryClient, {
        updater: (prev) => prev && { ...prev, has_password: true },
      })
    }
    if (hasPassword) {
      passwordChange.mutate({ ...newPasswords, oldPassword }, { onSuccess })
    } else {
      passwordSet.mutate(newPasswords, { onSuccess })
    }
  }

  const error = formatError(passwordChange.error ?? passwordSet.error)

  return (
    <NavPage title={title}>
      <form onSubmit={handleSubmit} className="mx-auto my-0 max-w-[400px]">
        <h2 className="text-xl">{title}</h2>
        <div className="flex flex-col gap-4">
          {hasPassword && (
            <div>
              <Label htmlFor="oldPassword">Current Password</Label>
              <PasswordInput
                autoFocus
                onChange={(e) => {
                  setOldPassword(e.target.value)
                }}
                aria-label="old password"
                error={error?.code === "invalid_password"}
                name="oldPassword"
                autoComplete="current-password"
                required
              />
            </div>
          )}

          <div>
            <Label htmlFor="newPassword">New Password</Label>
            <PasswordInput
              onChange={(e) => {
                setNewPassword(e.target.value)
              }}
              autoFocus={!hasPassword}
              aria-label="new password"
              name="newPassword"
              autoComplete="new-password"
              required
            />
          </div>

          <div>
            <Label htmlFor="newPasswordAgain">New Password Again</Label>
            <PasswordInput
              onChange={(e) => {
                setNewPasswordAgain(e.target.value)
              }}
              aria-label="new password again"
              name="newPasswordAgain"
              autoComplete="new-password"
              required
            />
          </div>

          <Button
            variant="primary"
            type="submit"
            className="w-full"
            loading={passwordChange.isPending || passwordSet.isPending}
          >
            {hasPassword ? "Update Password" : "Set Password"}
          </Button>
          {error != null && <div>{error.message}</div>}
        </div>
      </form>
    </NavPage>
  )
}
