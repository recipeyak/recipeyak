import { useQuery } from "@tanstack/react-query"

import { passkeyList } from "@/api/passkeyList"

export function usePasskeyList() {
  return useQuery({
    queryKey: getQueryKey(),
    queryFn: () => passkeyList(),
  })
}

export function getQueryKey() {
  return ["passkeys"]
}
