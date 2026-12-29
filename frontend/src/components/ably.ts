import * as Ably from "ably"

import { API_VERSION } from "@/api/apiVersion"

export const client = new Ably.Realtime({
  authUrl: "/api/v1/auth/ably/",
  authHeaders: { "X-Client-Version": String(API_VERSION) },
  logLevel: 2,
})
