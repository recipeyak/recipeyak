import { NavPage } from "@/components/Page"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { Calendar } from "@/pages/schedule/Calendar"
import { useUser } from "@/useUser"

export function SchedulePage() {
  const user = useUser()
  return (
    <TeamChannelProvider kind="calendar" id={user.calendarID}>
      <NavPage noContainer title="Schedule">
        <div className="order-2 flex h-[calc(100vh-3rem)] grow px-2 pt-2 sm:pt-0">
          <Calendar />
        </div>
      </NavPage>
    </TeamChannelProvider>
  )
}
