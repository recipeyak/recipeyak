import { QueryClient, useQuery } from "@tanstack/react-query"

import { teamRetrieve } from "@/api/teamRetrieve"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"

export function useTeam({ teamId }: { teamId: number }) {
  return useQuery({
    // `-1` is the placeholder for when there isn't a team
    enabled: teamId !== -1,
    queryKey: getQueryKey({ teamId }),
    queryFn: () => teamRetrieve({ team_id: teamId }),
  })
}

function getQueryKey({ teamId }: { teamId: number }) {
  return ["teams", teamId] as const
}

type TeamFetchResponse = ResponseFromUse<typeof useTeam>

export function cacheUpsertTeam(
  client: QueryClient,
  {
    teamId,
    updater,
  }: {
    teamId: number
    updater: (
      prev: TeamFetchResponse | undefined,
    ) => TeamFetchResponse | undefined
  },
) {
  // oxlint-disable-next-line local/no-restricted-syntax
  client.setQueryData<TeamFetchResponse>(getQueryKey({ teamId }), updater)
}
