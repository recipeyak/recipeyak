import { useMutation } from "@tanstack/react-query"

import { userPasswordSet } from "@/api/userPasswordSet"

export function useAuthPasswordSet() {
  return useMutation({
    mutationFn: (params: { password1: string; password2: string }) =>
      userPasswordSet({
        new_password1: params.password1,
        new_password2: params.password2,
      }),
  })
}
