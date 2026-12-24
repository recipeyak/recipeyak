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
import { PasskeyButton } from "@/components/PasskeyButton"
import { PasswordInput } from "@/components/PasswordInput"
import { Tab, Tabs } from "@/components/Tabs"
import { TextInput } from "@/components/TextInput"
import { TOO_MANY_ATTEMPTS } from "@/http"
import {
  formatPasskeyError,
  PasskeyAssertion,
  supportsPasskeys,
} from "@/passkey"
import { pathLogin, pathPasswordReset, pathSignup } from "@/paths"
import { useAuthLogin } from "@/queries/useAuthLogin"
import { usePasskeyAutofill, usePasskeyLogin } from "@/queries/usePasskeyLogin"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"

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

  const passkeyLogin = usePasskeyLogin()

  const handleSuccess = (res: ResponseFromUse<typeof useAuthLogin>) => {
    void login(res.user, queryClient).then(() => {
      history.push(location.state?.from ?? {})
    })
  }

  const handlePasskey = (assertion: PasskeyAssertion | null) => {
    authLogin.reset()
    passkeyLogin.mutate(assertion, {
      onSuccess: (res) => {
        if (res != null) {
          handleSuccess(res)
        }
      },
    })
  }

  usePasskeyAutofill({
    enabled: !passkeyLogin.isPending && !passkeyLogin.isSuccess,
    onPasskey: handlePasskey,
  })

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    passkeyLogin.reset()
    authLogin.mutate(
      { email, password },
      {
        onSuccess: handleSuccess,
      },
    )
  }

  const errors = formatError(authLogin.error)

  return (
    <AuthPage title="Login">
      <div className="rounded-none bg-[--color-background] p-3 text-[--color-text] sm:rounded-md">
        <Tabs>
          <Tab isActive>
            <Link to={pathLogin({})} className="no-underline">
              Login
            </Link>
          </Tab>
          <Tab isActive={false}>
            <Link to={pathSignup({})} className="no-underline">
              Sign Up
            </Link>
          </Tab>
        </Tabs>

        <form onSubmit={handleSubmit} className="flex flex-col gap-3">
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
              autoComplete="username webauthn"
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
              autoComplete="current-password webauthn"
            />
            <FormErrorHandler error={errors?.password} />
            <FormErrorHandler error={errors?.nonFieldErrors} />
          </div>

          <div className="flex items-center justify-between">
            <Button
              variant="primary"
              type="submit"
              loading={authLogin.isPending}
            >
              Sign In
            </Button>
            <Link to={pathPasswordReset({})}>Forgot Password?</Link>
          </div>

          {supportsPasskeys() && (
            <PasskeyButton
              loading={passkeyLogin.isPending}
              onClick={() => {
                handlePasskey(null)
              }}
            >
              Sign In with Passkey
            </PasskeyButton>
          )}
          <FormErrorHandler error={formatPasskeyError(passkeyLogin.error)} />
        </form>
      </div>
    </AuthPage>
  )
}
