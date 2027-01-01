import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import React from "react"
import { DialogTrigger } from "react-aria-components"

import { Button } from "@/components/Buttons"
import { BetterLabel } from "@/components/Label"
import { Modal } from "@/components/Modal"
import { Select } from "@/components/Select"
import { useScheduledRecipeSettingsFetch } from "@/queries/useScheduledRecipeSettingsFetch"
import { useScheduledRecipeSettingsRegenerateLink } from "@/queries/useScheduledRecipeSettingsRegenerateLink"
import { useScheduledRecipeSettingsUpdate } from "@/queries/useScheduledRecipeSettingsUpdate"
import { useTeamList } from "@/queries/useTeamList"
import { useUserUpdate } from "@/queries/useUserUpdate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { useTeamId } from "@/useTeamId"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.25rem",
  },
  field: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.5rem",
  },
  heading: {
    fontWeight: 500,
  },
  description: {
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
  },
  calendarFeed: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "0.5rem",
  },
  link: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    justifyContent: "center",
    gap: "0.5rem",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.75rem",
    paddingBlock: "0.25rem",
    fontWeight: 500,
  },
  calendarActions: {
    display: "flex",
    width: "100%",
    gap: "0.5rem",
  },
  button: {
    width: "100%",
  },
  dialogContent: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
})

function CalendarIcon({ size }: { size: number }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M8 2v4" />
      <path d="M16 2v4" />
      <path d="M21 13V6a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8" />
      <path d="M3 10h18" />
      <path d="M16 19h6" />
      <path d="M19 16v6" />
    </svg>
  )
}

export function ChangeTeam() {
  const queryClient = useQueryClient()
  const currentTeamId = useTeamId()
  const updateUser = useUserUpdate()

  const onChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    const teamId = parseInt(e.target.value, 10)
    updateUser.mutate(
      { schedule_team: teamId },
      {
        onSuccess: () => {
          // TODO: we should abstract this -- it's hacky
          void queryClient.invalidateQueries({
            queryKey: [teamId],
          })
          void queryClient.invalidateQueries({
            queryKey: ["user-detail"],
          })
        },
      },
    )
  }
  const teams = useTeamList()
  const regenLink = useScheduledRecipeSettingsRegenerateLink()
  const scheduleSettingsUpdate = useScheduledRecipeSettingsUpdate()
  const settings = useScheduledRecipeSettingsFetch()
  return (
    <div {...stylex.props(styles.root)}>
      <BetterLabel>Team</BetterLabel>
      <div {...stylex.props(styles.field)}>
        <div>
          <Select
            onChange={onChange}
            value={currentTeamId}
            disabled={teams.isPending}
          >
            {teams.isSuccess
              ? teams.data.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.name}
                  </option>
                ))
              : null}
          </Select>
        </div>

        <div {...stylex.props(styles.root)}>
          <div>
            <div {...stylex.props(styles.heading)}>iCalendar Feed</div>
            <div {...stylex.props(styles.description)}>
              Sync the team's schedule with your calendar.
            </div>
          </div>
          {settings?.data?.syncEnabled ? (
            // TODO: we might want to do something a little fancier, like display a modal
            // and ask people which calendar they want to use, celtics offers outlook,
            // google, and apple
            //
            // Outlook:
            // https://outlook.office.com/calendar/addfromweb?url=webcal://cdn.celtics.com/schedule/ics/2023_celtics_full.ics&name=Boston%20Celtics%202023-24%20Schedule
            //
            // Google:
            // https://calendar.google.com/calendar/u/0/r?cid=webcal://cdn.celtics.com/schedule/ics/2023_celtics_full.ics
            //
            // Apple
            // webcal://cdn.celtics.com/schedule/ics/2023_celtics_full.ics
            <>
              <div {...stylex.props(styles.calendarFeed)}>
                <a
                  href={settings.data.calendarLink}
                  {...stylex.props(styles.link)}
                >
                  <CalendarIcon size={18} />
                  <span>Add to Calendar</span>
                </a>
                <div {...stylex.props(styles.calendarActions)}>
                  <DialogTrigger>
                    <Button size="small" xstyle={styles.button}>
                      Reset
                    </Button>
                    <Modal title="Reset Calendar Link">
                      {({ close }) => (
                        <div {...stylex.props(styles.dialogContent)}>
                          <div>
                            Are you sure you want to reset the calendar link?
                          </div>
                          <div {...stylex.props(styles.dialogActions)}>
                            <Button onClick={close}>Cancel</Button>
                            <Button
                              variant="danger"
                              loading={regenLink.isPending}
                              onClick={() => {
                                regenLink.mutate(undefined, {
                                  onSuccess: () => {
                                    close()
                                  },
                                })
                              }}
                            >
                              {!regenLink.isPending ? "Reset" : "Reseting..."}
                            </Button>
                          </div>
                        </div>
                      )}
                    </Modal>
                  </DialogTrigger>
                  <Button
                    size="small"
                    xstyle={styles.button}
                    onClick={() => {
                      scheduleSettingsUpdate.mutate({
                        update: { syncEnabled: false },
                      })
                    }}
                  >
                    Disable Sync
                  </Button>
                </div>
              </div>
            </>
          ) : (
            <Button
              size="small"
              onClick={() => {
                scheduleSettingsUpdate.mutate({
                  update: { syncEnabled: true },
                })
              }}
            >
              Enable sync
            </Button>
          )}
        </div>
      </div>
    </div>
  )
}
