import { useMutation, useQueryClient } from "@tanstack/react-query"

import { passkeyCreate } from "@/api/passkeyCreate"
import { passkeyCreateStart } from "@/api/passkeyCreateStart"
import { createPasskey } from "@/passkey"
import { getQueryKey } from "@/queries/usePasskeyList"

export function usePasskeyCreate() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async () => {
      const start = await passkeyCreateStart()
      return passkeyCreate(await createPasskey(start))
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: getQueryKey() }),
  })
}
