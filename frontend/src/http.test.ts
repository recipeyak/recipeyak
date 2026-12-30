import * as Sentry from "@sentry/react"
import { HttpResponse } from "msw"

import { userLogin } from "@/api/userLogin"
import { errorMessage, errorStatus } from "@/http"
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

test("errorMessage extracts message, nested error.message, and detail", () => {
  expect(errorMessage({ response: { data: { message: "bad email" } } })).toBe(
    "bad email",
  )
  expect(
    errorMessage({ response: { data: { error: { message: "nested" } } } }),
  ).toBe("nested")
  expect(errorMessage({ response: { data: { detail: "forbidden" } } })).toBe(
    "forbidden",
  )
  expect(errorMessage({ response: { data: { message: "" } } })).toBeUndefined()
  expect(errorMessage(new Error("network"))).toBeUndefined()
  expect(errorMessage(null)).toBeUndefined()
})

test("errorStatus extracts numeric response status", () => {
  expect(errorStatus({ response: { status: 403 } })).toBe(403)
  expect(errorStatus({ response: { status: "403" } })).toBeUndefined()
  expect(errorStatus(new Error("network"))).toBeUndefined()
})
