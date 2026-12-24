import { useQueryClient } from "@tanstack/react-query"
import { AxiosError } from "axios"
import React, { useRef, useState } from "react"
import { Link, useHistory } from "react-router-dom"

import { login } from "@/auth"
import { Button } from "@/components/Buttons"
import { EmailInput } from "@/components/EmailInput"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Label } from "@/components/Label"
import { AuthPage } from "@/components/Page"
import { PasskeyButton } from "@/components/PasskeyButton"
import { PasswordInput } from "@/components/PasswordInput"
import { Tab, Tabs } from "@/components/Tabs"
import { Turnstile, TurnstileHandle } from "@/components/Turnstile"
import { TOO_MANY_ATTEMPTS } from "@/http"
import { formatPasskeyError, supportsPasskeys } from "@/passkey"
import {
  pathLogin,
  pathPasswordReset,
  pathRecipeAdd,
  pathSignup,
} from "@/paths"
import { useAuthSignup } from "@/queries/useAuthSignup"
import { usePasskeySignup } from "@/queries/usePasskeySignup"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"

function formatError(error: unknown) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  if (err == null) {
    return null
  }
  if (err.response?.status === 400) {
    // TODO: this is sketchy, we should have a helper for dealing with errors
    // oxlint-disable-next-line typescript/no-unsafe-assignment
    const data: {
      error?: {
        // backend-rs sends a string, and Django validation errors are a list
        message: string | Array<{ msg: string }>
        code: string
      }
    } = err.response?.data
    const message = data.error?.message
    return typeof message === "string"
      ? message
      : message?.map((m) => m.msg).join("\n")
  } else if (err.response?.status === 429) {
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
  const emailInput = useRef<HTMLInputElement>(null)

  const signup = useAuthSignup()
  const passkeySignup = usePasskeySignup()
  const history = useHistory()
  const queryClient = useQueryClient()

  const callbacks = {
    onError: () => {
      // tokens are single use
      turnstile.current?.reset()
    },
    onSuccess: (res: ResponseFromUse<typeof useAuthSignup>) => {
      void login(res.user, queryClient).then(() => {
        history.push(pathRecipeAdd({}))
      })
    },
  }

  const handlePasskeySignup = () => {
    if (turnstileToken == null || !emailInput.current?.reportValidity()) {
      return
    }
    signup.reset()
    passkeySignup.mutate({ email, turnstile_token: turnstileToken }, callbacks)
  }

  const handleSignup = (e: React.FormEvent) => {
    e.preventDefault()
    if (turnstileToken == null) {
      return
    }
    passkeySignup.reset()
    signup.mutate(
      {
        email,
        password1,
        password2,
        turnstile_token: turnstileToken,
      },
      callbacks,
    )
  }

  const errors = formatError(signup.error)

  return (
    <AuthPage title="Sign Up">
      <div className="rounded-none bg-[--color-background] p-3 text-[--color-text] sm:rounded-md">
        <Tabs>
          <Tab>
            <Link to={pathLogin({})} className="no-underline">
              Login
            </Link>
          </Tab>
          <Tab isActive>
            <Link to={pathSignup({})} className="no-underline">
              Sign Up
            </Link>
          </Tab>
        </Tabs>

        <form onSubmit={handleSignup} className="flex flex-col gap-2">
          <div>
            <Label>Email</Label>
            <EmailInput
              ref={emailInput}
              required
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
              autoComplete="new-password"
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
              autoComplete="new-password"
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

          <div className="flex items-center justify-between">
            <Button
              variant="primary"
              type="submit"
              loading={signup.isPending}
              disabled={turnstileToken == null || passkeySignup.isPending}
            >
              Create Account
            </Button>

            <Link to={pathPasswordReset({})}>Forgot Password?</Link>
          </div>

          {supportsPasskeys() && (
            <PasskeyButton
              loading={passkeySignup.isPending}
              disabled={turnstileToken == null || signup.isPending}
              onClick={handlePasskeySignup}
            >
              Sign Up with Passkey
            </PasskeyButton>
          )}
          <FormErrorHandler error={formatPasskeyError(passkeySignup.error)} />
        </form>
      </div>
    </AuthPage>
  )
}
