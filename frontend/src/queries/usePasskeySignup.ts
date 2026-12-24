import { useMutation } from "@tanstack/react-query"

import { passkeySignup } from "@/api/passkeySignup"
import { passkeySignupStart } from "@/api/passkeySignupStart"
import { createPasskey } from "@/passkey"

export function usePasskeySignup() {
  return useMutation({
    mutationFn: async (params: { email: string; turnstile_token: string }) => {
      const start = await passkeySignupStart(params)
      return passkeySignup(await createPasskey(start))
    },
  })
}
