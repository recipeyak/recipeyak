import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import { AxiosError } from "axios"
import { Location } from "history"
import React from "react"
import { Link, useHistory, useLocation } from "react-router-dom"

import { login } from "@/auth"
import { Button } from "@/components/Buttons"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Label } from "@/components/Label"
import { AuthPage } from "@/components/Page"
import { PasswordInput } from "@/components/PasswordInput"
import { Tab, Tabs } from "@/components/Tabs"
import { TextInput } from "@/components/TextInput"
import { TOO_MANY_ATTEMPTS } from "@/http"
import { pathLogin, pathPasswordReset, pathSignup } from "@/paths"
import { useAuthLogin } from "@/queries/useAuthLogin"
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
    gap: "0.75rem",
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
})

function formatError(error: unknown) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  if (err == null) {
    return
  }
  if (err.response?.status === 400) {
    // oxlint-disable-next-line typescript/no-unsafe-assignment
    const data: {
      email?: string[]
      password1?: string[]
      non_field_errors?: string[]
    } = err.response.data
    return {
      email: data.email,
      password: data.password1,
      nonFieldErrors: data.non_field_errors,
    }
  } else if (err.response?.status === 429) {
    return { nonFieldErrors: [TOO_MANY_ATTEMPTS] }
  } else {
    return {
      nonFieldErrors: ["Something went wrong with the server."],
    }
  }
}

export function LoginPage() {
  const [email, setEmail] = React.useState("")
  const [password, setPassword] = React.useState("")
  const history = useHistory()
  const location = useLocation<{ from: Location } | undefined>()
  const authLogin = useAuthLogin()
  const queryClient = useQueryClient()

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    authLogin.mutate(
      { email, password },
      {
        onSuccess: (res) => {
          void login(res.user, queryClient).then(() => {
            history.push(location.state?.from ?? {})
          })
        },
      },
    )
  }

  const errors = formatError(authLogin.error)

  return (
    <AuthPage title="Login">
      <div {...stylex.props(styles.container)}>
        <Tabs>
          <Tab isActive>
            <Link to={pathLogin({})} {...stylex.props(styles.link)}>
              Login
            </Link>
          </Tab>
          <Tab isActive={false}>
            <Link to={pathSignup({})} {...stylex.props(styles.link)}>
              Sign Up
            </Link>
          </Tab>
        </Tabs>

        <form onSubmit={handleSubmit} {...stylex.props(styles.form)}>
          <div>
            <Label htmlFor="email">Email</Label>
            <TextInput
              onChange={(e) => {
                setEmail(e.target.value)
              }}
              value={email}
              error={errors?.email != null}
              autoFocus
              aria-label="email"
              name="email"
            />
            <FormErrorHandler error={errors?.email} />
          </div>

          <div>
            <Label htmlFor="password">Password</Label>
            <PasswordInput
              onChange={(e) => {
                setPassword(e.target.value)
              }}
              value={password}
              error={errors?.password != null}
              aria-label="password"
              name="password"
            />
            <FormErrorHandler error={errors?.password} />
            <FormErrorHandler error={errors?.nonFieldErrors} />
          </div>

          <div {...stylex.props(styles.row)}>
            <Button
              variant="primary"
              type="submit"
              loading={authLogin.isPending}
            >
              Sign In
            </Button>
            <Link to={pathPasswordReset({})}>Forgot Password?</Link>
          </div>
        </form>
      </div>
    </AuthPage>
  )
}
