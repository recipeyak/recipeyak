import {
  browserSupportsWebAuthn,
  browserSupportsWebAuthnAutofill,
  PublicKeyCredentialCreationOptionsJSON,
  PublicKeyCredentialRequestOptionsJSON,
  startAuthentication,
  startRegistration,
} from "@simplewebauthn/browser"
import { AxiosError } from "axios"

import { passkeyLogin } from "@/api/passkeyLogin"
import { passkeyLoginStart } from "@/api/passkeyLoginStart"
import { TOO_MANY_ATTEMPTS } from "@/http"

type SignalUnknownCredential = (options: {
  rpId: string
  credentialId: string
}) => Promise<void>

type RegistrationStart = {
  ceremony_id: string
  options: Record<string, unknown>
}

export type PasskeyAssertion = {
  ceremonyId: string
  rpId: string | undefined
  credential: Awaited<ReturnType<typeof startAuthentication>>
}

export function supportsPasskeys() {
  return browserSupportsWebAuthn()
}

export function supportsPasskeyAutofill() {
  return browserSupportsWebAuthnAutofill()
}

export async function promptForPasskey({
  autofill,
  isCancelled,
}: {
  autofill: boolean
  isCancelled?: () => boolean
}): Promise<PasskeyAssertion | null> {
  const start = await passkeyLoginStart()
  if (isCancelled?.()) {
    return null
  }
  const optionsJSON = parseOptions<PublicKeyCredentialRequestOptionsJSON>(
    start.options,
  )
  const credential = await startAuthentication({
    optionsJSON,
    useBrowserAutofill: autofill,
  })
  return {
    ceremonyId: start.ceremony_id,
    rpId: optionsJSON.rpId,
    credential,
  }
}

export async function loginWithPasskey(assertion: PasskeyAssertion) {
  try {
    return await passkeyLogin({
      ceremony_id: assertion.ceremonyId,
      credential: { ...assertion.credential },
    })
  } catch (error) {
    if (getApiError(error)?.code === "unknown_passkey" && assertion.rpId) {
      await forgetPasskey(assertion.rpId, assertion.credential.id)
    }
    throw error
  }
}

function parseOptions<T>(options: Record<string, unknown>): T {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  return options as T
}

async function forgetPasskey(rpId: string, credentialId: string) {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const credentials = window.PublicKeyCredential as {
    signalUnknownCredential?: SignalUnknownCredential
  }
  await credentials
    .signalUnknownCredential?.({ rpId, credentialId })
    .catch(() => null)
}

export async function createPasskey(start: RegistrationStart) {
  const optionsJSON = parseOptions<PublicKeyCredentialCreationOptionsJSON>(
    start.options,
  )
  const credential = await startRegistration({ optionsJSON })
  return {
    ceremony_id: start.ceremony_id,
    credential: { ...credential },
  }
}

function getApiError(
  error: unknown,
): { code: string; message: unknown } | undefined {
  // oxlint-disable-next-line typescript/consistent-type-assertions
  const err = error as AxiosError | undefined
  // oxlint-disable-next-line typescript/no-unsafe-return, typescript/no-unsafe-member-access
  return err?.response?.data?.error
}

export function formatPasskeyError(error: unknown): string[] | null {
  if (error == null) {
    return null
  }
  if (error instanceof Error) {
    if (error.name === "NotAllowedError" || error.name === "AbortError") {
      return null
    }
    if (error.name === "InvalidStateError") {
      return ["You already have a passkey on this device."]
    }
  }
  const message = getApiError(error)?.message
  if (typeof message === "string") {
    return [message]
  }
  // oxlint-disable-next-line typescript/consistent-type-assertions
  if ((error as AxiosError).response?.status === 429) {
    return [TOO_MANY_ATTEMPTS]
  }
  return ["Something went wrong with your passkey. Please try again."]
}
