import React, { useState } from "react"
import { Link, RouteComponentProps, useHistory } from "react-router-dom"

import { useIsLoggedIn } from "@/auth"
import { Button } from "@/components/Buttons"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { AuthPage } from "@/components/Page"
import { pathLogin, pathSettings } from "@/paths"
import { useAuthEmailChangeConfirm } from "@/queries/useAuthEmailChangeConfirm"
import { toast } from "@/toast"

type RouteProps = RouteComponentProps<{ token: string }>

function formatError(error: unknown): string[] | undefined {
  if (typeof error !== "object" || error === null || !("response" in error)) {
    return undefined
  }
  const response: unknown = error.response
  if (
    typeof response !== "object" ||
    response === null ||
    !("data" in response)
  ) {
    return undefined
  }
  const data: unknown = response.data
  if (typeof data !== "object" || data === null) {
    return undefined
  }
  if ("message" in data && typeof data.message === "string") {
    return [data.message]
  }
  return undefined
}

export function EmailChangeConfirmPage(props: RouteProps) {
  const confirmEmailChange = useAuthEmailChangeConfirm()
  const isLoggedIn = useIsLoggedIn()
  const history = useHistory()
  const [confirmed, setConfirmed] = useState(false)
  const token = props.match.params.token

  const handleConfirm = (e: React.FormEvent) => {
    e.preventDefault()
    confirmEmailChange.mutate(
      { token },
      {
        onSuccess: () => {
          toast.success("Email address updated.")
          if (isLoggedIn) {
            history.push(pathSettings({}))
          } else {
            setConfirmed(true)
          }
        },
        onError: () => {
          toast.error("Problem confirming email change.")
        },
      },
    )
  }

  const errors = formatError(confirmEmailChange.error)

  return (
    <AuthPage title="Confirm Email Change">
      <div className="rounded-none bg-[--color-background] p-3 text-[--color-text] sm:rounded-md">
        <form onSubmit={handleConfirm} className="flex flex-col gap-3">
          <h1 className="text-xl">Confirm Email Change</h1>

          <FormErrorHandler error={errors} />

          {confirmed ? (
            <div className="flex flex-col gap-2">
              <div>
                Your email address has been updated. Please sign in again.
              </div>
              <Link to={pathLogin({})}>To Login</Link>
            </div>
          ) : (
            <div className="flex items-center justify-between">
              <Button
                variant="primary"
                loading={confirmEmailChange.isPending}
                type="submit"
              >
                Confirm Email Change
              </Button>
              <Link to={isLoggedIn ? pathSettings({}) : pathLogin({})}>
                {isLoggedIn ? "Back to Settings" : "To Login"}
              </Link>
            </div>
          )}
        </form>
      </div>
    </AuthPage>
  )
}
