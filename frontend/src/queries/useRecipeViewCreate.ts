import { useQueryClient } from "@tanstack/react-query"
import { useEffect } from "react"

import { recipeViewCreate } from "@/api/recipeViewCreate"
import { refreshRecentlyViewedRecipes } from "@/queries/useRecentlyViewedRecipesList"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

/** Record a view when a recipe page opens, for the recently viewed lists on the home page and in search. */
export function useRecipeViewCreate({ recipeId }: { recipeId: number }) {
  const queryClient = useQueryClient()
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  useEffect(() => {
    if (Number.isNaN(recipeId) || !isTeamKnown) {
      return
    }
    // Fire and forget, a missed view isn't worth surfacing.
    recipeViewCreate({ recipe_id: recipeId })
      .then(() => refreshRecentlyViewedRecipes(queryClient, { teamId }))
      .catch(() => {})
  }, [recipeId, teamId, isTeamKnown, queryClient])
}
