import { useQuery } from "@tanstack/react-query"

import { recipeRecentlyViewed } from "@/api/recipeRecentlyViewed"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

export function useRecentlyViewedRecipesList() {
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  return useQuery({
    enabled: isTeamKnown,
    queryKey: [teamId, "recently-viewed-recipes"],
    queryFn: () => recipeRecentlyViewed(),
  })
}
