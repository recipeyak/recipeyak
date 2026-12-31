import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react"
import * as Ably from "ably"
import { AblyProvider } from "ably/react"
import { addDays, startOfWeek } from "date-fns"
import { createMemoryHistory } from "history"
import { HttpResponse } from "msw"
import { HelmetProvider } from "react-helmet-async"
import { Route, Router } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { toISODateString } from "@/date"
import { UserHome } from "@/pages/index/UserHome"
import { useScheduledRecipeList } from "@/queries/useScheduledRecipeList"
import { useScheduledRecipeUpdate } from "@/queries/useScheduledRecipeUpdate"
import { http as rest, server } from "@/testUtils"

const TODAY = new Date()
const TOMORROW = addDays(TODAY, 1)
const FAR_AWAY = addDays(TODAY, 35)

function scheduledRecipe(id: number, name: string, on: Date) {
  return {
    id,
    created: new Date(2020, 0, id).toISOString(),
    createdBy: null,
    team: 2,
    user: 123,
    recipe: {
      id,
      name,
      author: null,
      archivedAt: null,
      primaryImage: null,
    },
    on: toISODateString(on),
  }
}

function deferred() {
  let resolve = () => {}
  const promise = new Promise<void>((r) => {
    resolve = r
  })
  return { promise, resolve }
}

function Reschedule({ id, from, to }: { id: number; from: Date; to: Date }) {
  const list = useScheduledRecipeList({
    startOfWeekMs: startOfWeek(from).getTime(),
  })
  const update = useScheduledRecipeUpdate()
  return (
    <>
      <div>{list.isFetching ? "fetching" : "idle"}</div>
      <ul>
        {list.data?.scheduledRecipes.map((x) => (
          <li key={x.id}>
            {x.recipe.name} on {x.on}
          </li>
        ))}
      </ul>
      <Button
        onClick={() => {
          update.mutate({ scheduledRecipeId: id, update: { on: to } })
        }}
      >
        move
      </Button>
    </>
  )
}

function setup({
  rows,
  id,
  from,
  to,
}: {
  rows: ReturnType<typeof scheduledRecipe>[]
  id: number
  from: Date
  to: Date
}) {
  vi.stubGlobal("matchMedia", () => ({
    matches: false,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
  }))
  let db = rows
  const hooks: {
    beforeUpdate: () => Promise<void>
    beforeListResponse: () => Promise<void>
    updateFails: boolean
  } = {
    beforeUpdate: () => Promise.resolve(),
    beforeListResponse: () => Promise.resolve(),
    updateFails: false,
  }
  let listResponses = 0
  server.use(
    rest.get("http://localhost:3000/api/v1/user/", () =>
      HttpResponse.json({
        id: 123,
        name: "",
        email: "foo@example.com",
        avatar_url: "",
        schedule_team: 2,
        calendar_id: 74,
        theme_day: "light",
        theme_night: "dark",
        theme_mode: "single",
      }),
    ),
    rest.get("http://localhost:3000/api/v1/calendar/", async ({ request }) => {
      const params = new URL(request.url).searchParams
      const start = params.get("start") ?? ""
      const end = params.get("end") ?? ""
      const scheduledRecipes = db.filter((x) => x.on >= start && x.on <= end)
      await hooks.beforeListResponse()
      listResponses += 1
      return HttpResponse.json({ scheduledRecipes })
    }),
    rest.patch("http://localhost:3000/api/v1/calendar/:id/", async () => {
      await hooks.beforeUpdate()
      if (hooks.updateFails) {
        return HttpResponse.json({}, { status: 400 })
      }
      const updated = db
        .filter((x) => x.id === id)
        .map((x) => ({ ...x, on: toISODateString(to) }))
      db = [...updated, ...db.filter((x) => x.id !== id)]
      return HttpResponse.json(updated[0])
    }),
    rest.all("http://localhost:3000/api/v1/*", () =>
      HttpResponse.json([], { status: 404 }),
    ),
  )
  const ably = new Ably.Realtime({ key: "a.b:c", autoConnect: false })
  const getChannel = ably.channels.get.bind(ably.channels)
  vi.spyOn(ably.channels, "get").mockImplementation((name, options) => {
    const channel = getChannel(name, options)
    channel.attach = () => Promise.resolve(null)
    return channel
  })

  const history = createMemoryHistory({ initialEntries: ["/"] })
  render(
    <AblyProvider client={ably}>
      <QueryClientProvider
        client={
          new QueryClient({ defaultOptions: { queries: { retry: false } } })
        }
      >
        <Router history={history}>
          <HelmetProvider>
            <Route exact path="/" component={UserHome} />
            <Route path="/schedule">
              <TeamChannelProvider kind="calendar" id={74}>
                <Reschedule id={id} from={from} to={to} />
              </TeamChannelProvider>
            </Route>
          </HelmetProvider>
        </Router>
      </QueryClientProvider>
    </AblyProvider>,
  )
  return {
    hooks,
    listResponses: () => listResponses,
    goTo: (path: string) => {
      act(() => {
        history.push(path)
      })
    },
  }
}

function homeSchedule() {
  return screen.getByText("Schedule").closest("a")?.parentElement?.textContent
}

function settle() {
  return act(() => new Promise((resolve) => setTimeout(resolve, 100)))
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test("home keeps its order when it refetches after a reschedule", async () => {
  const { goTo, listResponses } = setup({
    rows: [
      scheduledRecipe(2, "Banana", TOMORROW),
      scheduledRecipe(1, "Apple", TOMORROW),
      scheduledRecipe(3, "Cherry", TODAY),
    ],
    id: 3,
    from: TODAY,
    to: TOMORROW,
  })
  await screen.findByText("Cherry")
  goTo("/schedule")
  await screen.findByText("idle")
  fireEvent.click(screen.getByText("move"))
  await settle()

  const before = listResponses()
  goTo("/")
  const initial = homeSchedule()
  expect(initial).toContain("AppleBananaCherry")
  await waitFor(() => {
    expect(listResponses()).toBeGreaterThan(before)
  })
  await settle()
  expect(homeSchedule()).toBe(initial)
})

test("home has a recipe moved from outside its fetched weeks before the save finishes", async () => {
  const { goTo, hooks } = setup({
    rows: [
      scheduledRecipe(1, "Apple", TOMORROW),
      scheduledRecipe(2, "Banana", FAR_AWAY),
    ],
    id: 2,
    from: FAR_AWAY,
    to: TODAY,
  })
  const save = deferred()
  hooks.beforeUpdate = () => save.promise
  await screen.findByText("Apple")
  goTo("/schedule")
  await screen.findByText(/Banana on/)
  await screen.findByText("idle")
  fireEvent.click(screen.getByText("move"))
  await settle()

  goTo("/")
  const initial = homeSchedule()
  expect(initial).toContain("Banana")
  await settle()
  expect(homeSchedule()).toBe(initial)

  save.resolve()
  await settle()
  expect(homeSchedule()).toBe(initial)
})

test("a fetch started before a reschedule doesn't undo it", async () => {
  const { goTo, hooks } = setup({
    rows: [scheduledRecipe(1, "Apple", TODAY)],
    id: 1,
    from: TODAY,
    to: TOMORROW,
  })
  await screen.findByText("Apple")
  await settle()
  const before = homeSchedule()

  const list = deferred()
  const save = deferred()
  hooks.beforeListResponse = () => list.promise
  hooks.beforeUpdate = () => save.promise
  goTo("/schedule")
  await screen.findByText("fetching")
  await settle()
  fireEvent.click(screen.getByText("move"))
  await settle()
  list.resolve()
  await settle()

  goTo("/")
  const initial = homeSchedule()
  expect(initial).not.toBe(before)
  save.resolve()
  await settle()
  expect(homeSchedule()).toBe(initial)
})

test("a failed reschedule puts the recipe back", async () => {
  const { goTo, hooks } = setup({
    rows: [scheduledRecipe(1, "Apple", TODAY)],
    id: 1,
    from: TODAY,
    to: TOMORROW,
  })
  hooks.updateFails = true
  await screen.findByText("Apple")
  await settle()
  const before = homeSchedule()

  goTo("/schedule")
  await screen.findByText("idle")
  const save = deferred()
  const list = deferred()
  hooks.beforeUpdate = () => save.promise
  hooks.beforeListResponse = () => list.promise
  fireEvent.click(screen.getByText("move"))
  await screen.findByText(`Apple on ${toISODateString(TOMORROW)}`)
  save.resolve()
  await screen.findByText(`Apple on ${toISODateString(TODAY)}`)
  goTo("/")
  expect(homeSchedule()).toBe(before)
  list.resolve()
  await settle()
})
