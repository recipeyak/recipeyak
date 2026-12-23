import { useQuery } from "@tanstack/react-query"

import { recipeRecentlyCreated } from "@/api/recipeRecentlyCreated"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

export function useRecentlyCreatedRecipesList() {
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  return useQuery({
    enabled: isTeamKnown,
    queryKey: [teamId, "recently-created-recipes"],
    queryFn: () => recipeRecentlyCreated(),
  })
}
