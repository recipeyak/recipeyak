import { useMutation, useQueryClient } from "@tanstack/react-query"

import { userEmailChange } from "@/api/userEmailChange"
import { setUser } from "@/auth"

export function useAuthEmailChange() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: userEmailChange,
    onSuccess: (res) => {
      setUser(res, queryClient)
    },
  })
}
