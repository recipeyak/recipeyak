import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import React, { useRef, useState } from "react"
import { Link, useHistory } from "react-router-dom"

import { login } from "@/auth"
import { Button } from "@/components/Buttons"
import { EmailInput } from "@/components/EmailInput"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Label } from "@/components/Label"
import { AuthPage } from "@/components/Page"
import { PasswordInput } from "@/components/PasswordInput"
import { Tab, Tabs } from "@/components/Tabs"
import { Turnstile, TurnstileHandle } from "@/components/Turnstile"
import { TOO_MANY_ATTEMPTS, errorMessage, errorStatus } from "@/http"
import {
  pathLogin,
  pathPasswordReset,
  pathRecipeAdd,
  pathSignup,
} from "@/paths"
import { useAuthSignup } from "@/queries/useAuthSignup"
import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  container: {
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    backgroundColor: colors.background,
    padding: "0.75rem",
    color: colors.text,
  },
  link: {
    textDecorationLine: "none",
  },
  form: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
})

function formatError(error: unknown) {
  if (error == null) {
    return null
  }
  const status = errorStatus(error)
  if (status === 400) {
    return errorMessage(error)
  } else if (status === 429) {
    return TOO_MANY_ATTEMPTS
  } else {
    return "Something went wrong with the server."
  }
}

export function SignupPage() {
  const [email, setEmail] = useState("")
  const [password1, setPassword1] = useState("")
  const [password2, setPassword2] = useState("")
  const [turnstileToken, setTurnstileToken] = useState<string | null>(null)
  const turnstile = useRef<TurnstileHandle>(null)

  const signup = useAuthSignup()
  const history = useHistory()
  const queryClient = useQueryClient()

  const handleSignup = (e: React.FormEvent) => {
    e.preventDefault()
    if (turnstileToken == null) {
      return
    }
    signup.mutate(
      {
        email,
        password1,
        password2,
        turnstile_token: turnstileToken,
      },
      {
        onError: () => {
          // tokens are single use
          turnstile.current?.reset()
        },
        onSuccess: (res) => {
          void login(res.user, queryClient).then(() => {
            history.push(pathRecipeAdd({}))
          })
        },
      },
    )
  }

  const errors = formatError(signup.error)

  return (
    <AuthPage title="Sign Up">
      <div {...stylex.props(styles.container)}>
        <Tabs>
          <Tab>
            <Link to={pathLogin({})} {...stylex.props(styles.link)}>
              Login
            </Link>
          </Tab>
          <Tab isActive>
            <Link to={pathSignup({})} {...stylex.props(styles.link)}>
              Sign Up
            </Link>
          </Tab>
        </Tabs>

        <form onSubmit={handleSignup} {...stylex.props(styles.form)}>
          <div>
            <Label>Email</Label>
            <EmailInput
              onChange={(e) => {
                setEmail(e.target.value)
              }}
              autoFocus
              name="email"
              placeholder="rick.sanchez@me.com"
            />
          </div>

          <div>
            <Label htmlFor="password1">Password</Label>
            <PasswordInput
              onChange={(e) => {
                setPassword1(e.target.value)
              }}
              name="password1"
              id="password1"
              placeholder="Super secret password."
            />
          </div>

          <div>
            <Label htmlFor="password2">Password Again</Label>
            <PasswordInput
              onChange={(e) => {
                setPassword2(e.target.value)
              }}
              name="password2"
              id="password2"
              placeholder="Enter your password again."
            />
          </div>

          <Turnstile
            ref={turnstile}
            action="signup"
            onToken={setTurnstileToken}
          />

          <FormErrorHandler error={errors != null ? [errors] : null} />

          <div {...stylex.props(styles.row)}>
            <Button
              variant="primary"
              type="submit"
              loading={signup.isPending}
              disabled={turnstileToken == null}
            >
              Create Account
            </Button>

            <Link to={pathPasswordReset({})}>Forgot Password?</Link>
          </div>
        </form>
      </div>
    </AuthPage>
  )
}
