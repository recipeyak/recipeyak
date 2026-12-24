import { WebAuthnAbortService } from "@simplewebauthn/browser"
import { useMutation } from "@tanstack/react-query"
import { useEffect } from "react"

import {
  loginWithPasskey,
  PasskeyAssertion,
  promptForPasskey,
  supportsPasskeyAutofill,
} from "@/passkey"

export function usePasskeyLogin() {
  return useMutation({
    mutationFn: async (autofilled: PasskeyAssertion | null) => {
      const assertion =
        autofilled ?? (await promptForPasskey({ autofill: false }))
      return assertion && (await loginWithPasskey(assertion))
    },
  })
}

export function usePasskeyAutofill({
  enabled,
  onPasskey,
}: {
  enabled: boolean
  onPasskey: (assertion: PasskeyAssertion) => void
}) {
  useEffect(() => {
    if (!enabled) {
      return
    }
    let cancelled = false
    const isCancelled = () => cancelled
    const listen = async () => {
      if (!(await supportsPasskeyAutofill()) || cancelled) {
        return
      }
      const assertion = await promptForPasskey({ autofill: true, isCancelled })
      if (assertion != null && !cancelled) {
        onPasskey(assertion)
      }
    }
    listen().catch(() => null)
    return () => {
      cancelled = true
      WebAuthnAbortService.cancelCeremony()
    }
    // oxlint-disable-next-line react/exhaustive-deps
  }, [enabled])
}
