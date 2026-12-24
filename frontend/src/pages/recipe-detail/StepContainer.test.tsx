import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import {
  createEvent,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react"
import { HttpResponse } from "msw"
import { DndProvider } from "react-dnd"
import { HTML5Backend } from "react-dnd-html5-backend"

import StepContainer from "@/pages/recipe-detail/StepContainer"
import { http as rest, server } from "@/testUtils"

test("dropping a step before the list rerenders saves a free position", async () => {
  const saved: unknown[] = []
  server.use(
    rest.get("http://localhost:3000/api/v1/user/", () =>
      HttpResponse.json({ id: 1, schedule_team: 1 }),
    ),
    rest.patch("http://localhost:3000/api/v1/steps/1/", async ({ request }) => {
      saved.push(await request.json())
      return HttpResponse.json({ id: 1, text: "chop", position: '"O' })
    }),
  )
  render(
    <QueryClientProvider client={new QueryClient()}>
      <DndProvider backend={HTML5Backend}>
        <StepContainer
          recipeID={1}
          isEditing
          steps={[
            { id: 1, text: "chop", position: "!" },
            { id: 2, text: "fry", position: '"' },
            { id: 3, text: "serve", position: "#" },
          ]}
        />
      </DndProvider>
    </QueryClientProvider>,
  )

  const dataTransfer = { setData: () => {}, setDragImage: () => {}, types: [] }
  fireEvent.dragStart(screen.getByText("Step 1"), { dataTransfer })
  // the drag is published in a timeout
  await new Promise((resolve) => setTimeout(resolve, 0))

  // no dragover, so the drop both reorders the list and saves
  const drop = createEvent.drop(screen.getByText("fry"), { dataTransfer })
  Object.defineProperties(drop, {
    clientX: { value: 1 },
    clientY: { value: 1 },
  })
  fireEvent(screen.getByText("fry"), drop)

  await waitFor(() => {
    expect(saved).toEqual([{ position: '"O' }])
  })
})
