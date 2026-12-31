import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { act, renderHook, waitFor } from "@testing-library/react"

import { calendarUpdate } from "@/api/calendarUpdate"
import { CalendarResponse } from "@/queries/useScheduledRecipeCreate"
import { useScheduledRecipeUpdate } from "@/queries/useScheduledRecipeUpdate"

vi.mock("@/useTeamId", () => ({ useTeamId: () => 2 }))
vi.mock("@/api/calendarUpdate")

test("rescheduling updates weeks that didn't have the recipe, and undoes it on failure", async () => {
  let failSave = () => {}
  vi.mocked(calendarUpdate).mockReturnValue(
    new Promise((_resolve, reject) => {
      failSave = () => {
        reject(new Error("save failed"))
      }
    }),
  )
  const client = new QueryClient()
  const homeKey = [2, "calendar", 1]
  // oxlint-disable-next-line local/no-restricted-syntax
  client.setQueryData(homeKey, { scheduledRecipes: [] })
  // oxlint-disable-next-line local/no-restricted-syntax
  client.setQueryData([2, "calendar", 2], {
    scheduledRecipes: [{ id: 5, on: "2026-03-01" }],
  })
  const homeDate = () =>
    client.getQueryData<CalendarResponse>(homeKey)?.scheduledRecipes[0]?.on

  const { result } = renderHook(() => useScheduledRecipeUpdate(), {
    wrapper: ({ children }) => (
      <QueryClientProvider client={client}>{children}</QueryClientProvider>
    ),
  })
  act(() => {
    result.current.mutate({
      scheduledRecipeId: 5,
      update: { on: new Date(2026, 0, 2) },
    })
  })
  await waitFor(() => {
    expect(homeDate()).toBe("2026-01-02")
  })

  failSave()
  await waitFor(() => {
    expect(homeDate()).toBe("2026-03-01")
  })
})
