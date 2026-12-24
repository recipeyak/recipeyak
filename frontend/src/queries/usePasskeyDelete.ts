import { useMutation, useQueryClient } from "@tanstack/react-query"

import { passkeyDelete } from "@/api/passkeyDelete"
import { getQueryKey } from "@/queries/usePasskeyList"

export function usePasskeyDelete() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ passkeyId }: { passkeyId: number }) =>
      passkeyDelete({ passkey_id: passkeyId }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: getQueryKey() }),
  })
}
