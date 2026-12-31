import { QueryClient, useMutation, useQueryClient } from "@tanstack/react-query"
import produce from "immer"

import { calendarUpdate } from "@/api/calendarUpdate"
import { toISODateString } from "@/date"
import {
  CalendarResponse,
  ScheduledRecipe,
} from "@/queries/useScheduledRecipeCreate"
import { useTeamId } from "@/useTeamId"

export function scheduledRecipeUpdateMutationKey(teamId: number) {
  return [teamId, "scheduled-recipe-update"]
}

export function cacheReplaceScheduledRecipe(params: {
  queryClient: QueryClient
  teamId: number
  scheduledRecipeId: number
  updatedCalRecipe: ScheduledRecipe
}) {
  cacheUpsertScheduledRecipes(params.queryClient, {
    teamId: params.teamId,
    updater: (prev) => {
      return produce(prev, (draft) => {
        if (draft == null) {
          return
        }
        draft.scheduledRecipes = draft.scheduledRecipes.filter(
          (calRecipe) => calRecipe.id !== params.scheduledRecipeId,
        )

        draft.scheduledRecipes.push(params.updatedCalRecipe)
      })
    },
  })
}

export function useScheduledRecipeUpdate() {
  const queryClient = useQueryClient()
  const teamId = useTeamId()
  return useMutation({
    mutationKey: scheduledRecipeUpdateMutationKey(teamId),
    mutationFn: ({
      scheduledRecipeId,
      update,
    }: {
      scheduledRecipeId: number
      update: {
        on: Date
      }
    }) => {
      return calendarUpdate({
        on: toISODateString(update.on),
        scheduled_recipe_id: scheduledRecipeId,
      })
    },
    onMutate: async (vars) => {
      await queryClient.cancelQueries({ queryKey: [teamId, "calendar"] })
      const previous = queryClient
        .getQueriesData<CalendarResponse>({ queryKey: [teamId, "calendar"] })
        .flatMap(([, data]) => data?.scheduledRecipes ?? [])
        .find((x) => x.id === vars.scheduledRecipeId)
      if (previous != null) {
        cacheReplaceScheduledRecipe({
          queryClient,
          teamId,
          scheduledRecipeId: vars.scheduledRecipeId,
          updatedCalRecipe: {
            ...previous,
            on: toISODateString(vars.update.on),
          },
        })
      }
      return { previous }
    },
    onSuccess: (response, vars) => {
      cacheReplaceScheduledRecipe({
        queryClient,
        teamId,
        scheduledRecipeId: vars.scheduledRecipeId,
        updatedCalRecipe: response,
      })
    },
    onError: (__err, vars, context) => {
      if (context?.previous == null) {
        return
      }
      cacheReplaceScheduledRecipe({
        queryClient,
        teamId,
        scheduledRecipeId: vars.scheduledRecipeId,
        updatedCalRecipe: context.previous,
      })
    },
  })
}

export function cacheUpsertScheduledRecipes(
  client: QueryClient,
  {
    updater,
    teamId,
  }: {
    teamId: number
    updater: (
      prev: CalendarResponse | undefined,
    ) => CalendarResponse | undefined
  },
) {
  // oxlint-disable-next-line local/no-restricted-syntax
  client.setQueriesData<CalendarResponse>(
    { queryKey: [teamId, "calendar"] },
    updater,
  )
}
