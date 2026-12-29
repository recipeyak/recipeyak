import { useMutation } from "@tanstack/react-query"

import { userEmailChange } from "@/api/userEmailChange"

export function useAuthEmailChange() {
  return useMutation({
    mutationFn: userEmailChange,
  })
}
