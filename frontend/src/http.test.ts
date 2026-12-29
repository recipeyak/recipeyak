import * as Sentry from "@sentry/react"
import { HttpResponse } from "msw"

import { API_VERSION } from "@/api/apiVersion"
import { recipeRecentlyViewed } from "@/api/recipeRecentlyViewed"
import { userLogin } from "@/api/userLogin"
import { http as rest, server } from "@/testUtils"

test.each([400, 500])(
  "passwords aren't sent to Sentry when login fails with a %s",
  async (status) => {
    const events: Sentry.ErrorEvent[] = []
    Sentry.init({
      dsn: "https://key@sentry.test/1",
      beforeSend: (event) => {
        events.push(event)
        return null
      },
    })
    server.use(
      rest.post("http://localhost:3000/api/v1/auth/login", () =>
        HttpResponse.json({ message: "nope" }, { status }),
      ),
    )

    await expect(
      userLogin({ email: "foo@example.com", password: "hunter2hunter2" }),
    ).rejects.toThrow()
    await Sentry.flush()

    expect(events).toHaveLength(1)
    expect(events[0]?.tags?.["responseStatus"]).toBe(status)
    expect(events[0]?.extra).toMatchObject({
      method: "post",
      url: "/api/v1/auth/login/",
      response: { message: "nope" },
    })
    expect(JSON.stringify(events)).not.toContain("hunter2hunter2")
  },
)

describe("outdated client", () => {
  const reload = vi.fn()

  beforeEach(() => {
    reload.mockReset()
    sessionStorage.clear()
    vi.stubGlobal("location", { href: "http://localhost:3000/", reload })
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  function respondOutdated() {
    server.use(
      rest.get("http://localhost:3000/api/v1/recipes/recently_viewed", () =>
        HttpResponse.json(
          { error: { code: "client_outdated", message: "Reload the page." } },
          { status: 503 },
        ),
      ),
    )
  }

  test("sends the version it was built for", async () => {
    let version: string | null = null
    server.use(
      rest.get(
        "http://localhost:3000/api/v1/recipes/recently_viewed",
        ({ request }) => {
          version = request.headers.get("X-Client-Version")
          return HttpResponse.json([])
        },
      ),
    )

    await recipeRecentlyViewed()

    expect(version).toBe(String(API_VERSION))
    expect(reload).not.toHaveBeenCalled()
  })

  test("reloads when the API rejects its version", async () => {
    respondOutdated()

    await expect(recipeRecentlyViewed()).rejects.toThrow()

    expect(reload).toHaveBeenCalledTimes(1)
  })

  test("doesn't keep reloading when that didn't update it", async () => {
    respondOutdated()

    await expect(recipeRecentlyViewed()).rejects.toThrow()
    await expect(recipeRecentlyViewed()).rejects.toThrow()

    expect(reload).toHaveBeenCalledTimes(1)
  })
})
