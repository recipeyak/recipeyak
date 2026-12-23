import { keepPreviousData, useQuery } from "@tanstack/react-query"

import { shoppinglistRetrieve } from "@/api/shoppinglistRetrieve"
import { toISODateString } from "@/date"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

export type IQuantity = IIngredientItem["quantities"][number]

export type IIngredientItem = IGetShoppingListResponse["ingredients"][number]

export type IGetShoppingListResponse = ResponseFromUse<
  typeof useShoppingListFetch
>

export function useShoppingListFetch({
  startDay,
  endDay,
}: {
  startDay: Date
  endDay: Date
}) {
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  return useQuery({
    enabled: isTeamKnown,
    queryKey: [teamId, "shopping-list", startDay, endDay],
    queryFn: () =>
      shoppinglistRetrieve({
        start: toISODateString(startDay),
        end: toISODateString(endDay),
      }),
    placeholderData: keepPreviousData,
  })
}
