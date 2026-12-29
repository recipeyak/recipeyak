import { useQuery } from "@tanstack/react-query"

import { activityList } from "@/api/activityList"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

export function useActivityList() {
  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()
  return useQuery({
    enabled: isTeamKnown,
    queryKey: [teamId, "activity"],
    queryFn: () => activityList(),
  })
}
