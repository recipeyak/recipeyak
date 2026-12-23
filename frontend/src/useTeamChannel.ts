import { createContext, useContext } from "react"

export type ChannelKind = "calendar" | "cookChecklist" | "recipe"

type ChannelOptions = {
  readonly channelName: string
  readonly skip: boolean
}

export const TeamChannelContext = createContext<
  Partial<Record<ChannelKind, ChannelOptions>>
>({})

/**
 * Options for Ably's channel hooks.
 *
 * Use this instead of building the channel name from the user. A child can see
 * the loaded user before its parent does, and Ably's hooks throw when their
 * channel name doesn't match a parent ChannelProvider.
 */
export function useTeamChannel(kind: ChannelKind): ChannelOptions {
  const channel = useContext(TeamChannelContext)[kind]
  if (channel == null) {
    throw new Error(`Missing TeamChannelProvider for "${kind}"`)
  }
  return channel
}
