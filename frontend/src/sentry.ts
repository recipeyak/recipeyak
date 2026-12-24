import { ErrorEvent } from "@sentry/react"

function withoutRequestBody(value: unknown): unknown {
  if (typeof value !== "object" || value == null || !("config" in value)) {
    return value
  }
  const { config } = value
  return {
    ...value,
    config:
      typeof config === "object" ? { ...config, data: undefined } : undefined,
    // Sentry's XHR instrumentation stores the body on the request.
    request: undefined,
    ...("response" in value && {
      response: withoutRequestBody(value.response),
    }),
  }
}

/**
 * Axios errors and responses include the request they're for, whose body has
 * the user's password when they log in or sign up.
 */
export function removeRequestBodies(event: ErrorEvent): ErrorEvent {
  for (const values of [event.contexts, event.extra]) {
    for (const [key, value] of Object.entries(values ?? {})) {
      Object.assign(values ?? {}, { [key]: withoutRequestBody(value) })
    }
  }
  return event
}
