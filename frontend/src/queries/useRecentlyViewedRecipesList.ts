import { QueryClient, useQuery } from "@tanstack/react-query"

import { recipeRecentlyViewed } from "@/api/recipeRecentlyViewed"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

function recentlyViewedQueryOptions(teamId: number) {
  return {
    queryKey: [teamId, "recently-viewed-recipes"],
    queryFn: () => recipeRecentlyViewed(),
  }
}

export function useRecentlyViewedRecipesList() {
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  return useQuery({
    ...recentlyViewedQueryOptions(teamId),
    enabled: isTeamKnown,
  })
}

export async function refreshRecentlyViewedRecipes(
  client: QueryClient,
  { teamId }: { teamId: number },
) {
  const options = recentlyViewedQueryOptions(teamId)
  await client.cancelQueries({ queryKey: options.queryKey })
  await client.prefetchQuery(options)
}
