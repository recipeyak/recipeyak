import { createMemoryHistory } from "history"
import { HttpResponse } from "msw"

import { recipeRecentlyViewed } from "@/api/recipeRecentlyViewed"
import { queryClient } from "@/components/queryClient"
import { reloadOnNavigationWhenStale, setDeployedRelease } from "@/release"
import { GIT_SHA } from "@/settings"
import { http as rest, server } from "@/testUtils"

const reload = vi.fn()
let history = createMemoryHistory()
let stop = () => {}

beforeEach(() => {
  reload.mockReset()
  sessionStorage.clear()
  setDeployedRelease(GIT_SHA)
  vi.stubGlobal("location", { href: "http://localhost:3000/", reload })
  history = createMemoryHistory({ initialEntries: ["/"] })
  stop = reloadOnNavigationWhenStale(history)
})

afterEach(() => {
  stop()
  vi.unstubAllGlobals()
})

async function requestFromRelease(release: string) {
  server.use(
    rest.get("http://localhost:3000/api/v1/recipes/recently_viewed", () =>
      HttpResponse.json([], { headers: { "X-Release": release } }),
    ),
  )
  await recipeRecentlyViewed()
}

test("reloads on the next page after a new release", async () => {
  await requestFromRelease("new")
  expect(reload).not.toHaveBeenCalled()

  history.push("/schedule")

  expect(reload).toHaveBeenCalledTimes(1)
})

test("doesn't reload when it's already the deployed release", async () => {
  await requestFromRelease(GIT_SHA)

  history.push("/schedule")

  expect(reload).not.toHaveBeenCalled()
})

test("doesn't reload when staying on the page or going back", async () => {
  history.push("/recipes/1")
  await requestFromRelease("new")

  history.push("/recipes/1#note-2")
  history.replace("/recipes/1-soup")
  history.goBack()

  expect(reload).not.toHaveBeenCalled()
})

test("waits for saves to finish", async () => {
  await requestFromRelease("new")
  let finishSave = () => {}
  const save = queryClient
    .getMutationCache()
    .build(queryClient, {
      mutationFn: () =>
        new Promise<void>((resolve) => {
          finishSave = resolve
        }),
    })
    .execute(undefined)

  history.push("/schedule")
  expect(reload).not.toHaveBeenCalled()

  await vi.waitFor(() => {
    finishSave()
    expect(queryClient.isMutating()).toBe(0)
  })
  await save
  history.push("/recipes")
  expect(reload).toHaveBeenCalledTimes(1)
})

test("reloads once per release", async () => {
  await requestFromRelease("new")

  history.push("/schedule")
  history.push("/recipes")
  expect(reload).toHaveBeenCalledTimes(1)

  await requestFromRelease("newer")
  history.push("/schedule")
  expect(reload).toHaveBeenCalledTimes(2)
})
