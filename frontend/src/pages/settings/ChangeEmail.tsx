import { useState } from "react"

import { Button } from "@/components/Buttons"
import { BetterLabel } from "@/components/Label"
import { PasswordInput } from "@/components/PasswordInput"
import { TextInput } from "@/components/TextInput"
import { useAuthEmailChange } from "@/queries/useAuthEmailChange"
import { toast } from "@/toast"

function errorMessage(error: unknown): string | undefined {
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
    return data.message
  }
  return undefined
}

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
      className="flex flex-col"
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
              toast.success("Check your new email to confirm the change.")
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
      <div className="flex flex-col items-start">
        <BetterLabel>Email</BetterLabel>
        <div className="flex flex-col items-start gap-1">
          {isEditing ? (
            <div className="flex flex-col gap-2">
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
            <div className="flex gap-2">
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
                Send verification email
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
