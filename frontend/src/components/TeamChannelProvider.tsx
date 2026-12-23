import { ChannelProvider } from "ably/react"
import React, { useContext, useMemo } from "react"

import { ChannelKind, TeamChannelContext } from "@/useTeamChannel"
import { useUser } from "@/useUser"

function getChannelName(
  kind: ChannelKind,
  teamId: number | null,
  id: number | null,
) {
  switch (kind) {
    case "calendar":
      return `team:${teamId}:calendar:${id}:scheduled_recipe`
    case "cookChecklist":
      return `team:${teamId}:cook_checklist:${id}`
    case "recipe":
      return `team:${teamId}:recipe:${id}`
  }
}

/**
 * Provide one of the team's Ably channels to `useTeamChannel`.
 *
 * Children render before the user has loaded, but skip the channel until we
 * know the team, since Ably denies access to any other team's channels.
 */
export function TeamChannelProvider({
  kind,
  id,
  children,
}: {
  kind: ChannelKind
  id: number | null
  children: React.ReactNode
}) {
  const teamId = useUser().scheduleTeamID
  const parent = useContext(TeamChannelContext)
  const channelName = getChannelName(kind, teamId, id)
  const skip = teamId == null || id == null
  const value = useMemo(
    () => ({ ...parent, [kind]: { channelName, skip } }),
    [parent, kind, channelName, skip],
  )
  return (
    <ChannelProvider channelName={channelName}>
      <TeamChannelContext.Provider value={value}>
        {children}
      </TeamChannelContext.Provider>
    </ChannelProvider>
  )
}
