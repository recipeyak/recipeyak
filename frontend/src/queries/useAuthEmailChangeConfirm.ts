import { useMutation, useQueryClient } from "@tanstack/react-query"

import { userEmailChangeConfirm } from "@/api/userEmailChangeConfirm"

export function useAuthEmailChangeConfirm() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: userEmailChangeConfirm,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["user-detail"] })
    },
  })
}
