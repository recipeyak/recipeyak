import * as stylex from "@stylexjs/stylex"
import { AxiosError } from "axios"
import React, { useState } from "react"
import { Link } from "react-router-dom"

import { useIsLoggedIn } from "@/auth"
import { Button } from "@/components/Buttons"
import { EmailInput } from "@/components/EmailInput"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Label } from "@/components/Label"
import { AuthPage } from "@/components/Page"
import { TOO_MANY_ATTEMPTS } from "@/http"
import { useAuthPasswordReset } from "@/queries/useAuthPasswordReset"
import { toast } from "@/toast"
import { breakpoints, colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  form: {
    display: "flex",
    flexDirection: "column",
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    backgroundColor: colors.background,
    padding: "0.75rem",
    color: colors.text,
  },
  title: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
    fontWeight: 500,
  },
  fields: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  actions: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
})

function formatError(error: unknown) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  if (err == null) {
    return {}
  }
  if (err.response?.status === 400) {
    // oxlint-disable-next-line typescript/no-unsafe-assignment
    const data: { email: string[]; non_field_errors?: string[] } =
      err.response?.data
    return {
      email: data["email"],
      nonFieldErrors: data["non_field_errors"],
    }
  }
  if (err.response?.status === 429) {
    return { nonFieldErrors: [TOO_MANY_ATTEMPTS] }
  }
  return {}
}

export function PasswordResetPage() {
  const [email, setEmail] = useState("")

  const resetPassword = useAuthPasswordReset()

  function handleReset(e: React.FormEvent) {
    e.preventDefault()
    toast.dismiss()
    resetPassword.mutate(
      { email },
      {
        onSuccess: (res) => {
          const message = res?.detail
          toast.success(message)
        },
        onSettled: () => {
          setEmail("")
        },
        onError: () => {
          toast.error("problem resetting password")
        },
      },
    )
  }

  const errors = formatError(resetPassword.error)

  const isLoggedIn = useIsLoggedIn()

  const redirect = isLoggedIn
    ? { name: "Home", route: "/" }
    : { name: "Login", route: "/login" }

  return (
    <AuthPage title="Password Reset">
      <form onSubmit={handleReset} {...stylex.props(styles.form)}>
        <h1 {...stylex.props(styles.title)}>Password Reset</h1>

        <FormErrorHandler error={errors.nonFieldErrors} />

        <div {...stylex.props(styles.fields)}>
          <div>
            <Label>Email</Label>
            <EmailInput
              autoFocus
              onChange={(e) => {
                setEmail(e.target.value)
              }}
              name="email"
              value={email}
              required
              placeholder="a.person@me.com"
            />
            <FormErrorHandler error={errors.email} />
          </div>

          <div {...stylex.props(styles.actions)}>
            <Button loading={resetPassword.isPending} type="submit">
              Send Reset Email
            </Button>

            <Link to={redirect.route}>{redirect.name} →</Link>
          </div>
        </div>
      </form>
    </AuthPage>
  )
}
