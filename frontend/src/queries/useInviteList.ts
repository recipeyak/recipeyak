import { QueryClient, useQuery } from "@tanstack/react-query"

import { inviteList } from "@/api/inviteList"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"

export function useInviteList() {
  return useQuery({
    queryKey: getQueryKey(),
    queryFn: inviteList,
  })
}

function getQueryKey() {
  return ["invites"] as const
}

type InviteListResponse = ResponseFromUse<typeof useInviteList>

export function cacheUpsertInviteList(
  client: QueryClient,
  {
    updater,
  }: {
    updater: (
      prev: InviteListResponse | undefined,
    ) => InviteListResponse | undefined
  },
) {
  // oxlint-disable-next-line local/no-restricted-syntax
  client.setQueryData<InviteListResponse>(getQueryKey(), updater)
}
