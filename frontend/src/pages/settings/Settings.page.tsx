import * as stylex from "@stylexjs/stylex"
import { useQueryClient } from "@tanstack/react-query"
import produce from "immer"
import { FileTrigger } from "react-aria-components"

import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { Loader } from "@/components/Loader"
import { NavPage } from "@/components/Page"
import { ChangeEmail } from "@/pages/settings/ChangeEmail"
import { ChangeName } from "@/pages/settings/ChangeName"
import { ChangePassword } from "@/pages/settings/ChangePassword"
import { ChangeTeam } from "@/pages/settings/ChangeTeam"
import { DangerZone } from "@/pages/settings/DangerZone"
import { Export } from "@/pages/settings/Export"
import Sessions from "@/pages/settings/Sessions"
import { ThemePicker } from "@/pages/settings/ThemePicker"
import { useUploadCreate } from "@/queries/useUploadCreate"
import { cacheUpsertUser, useUserFetch } from "@/queries/useUserFetch"
import { toast } from "@/toast"
import { fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  page: {
    marginInline: "auto",
    display: "flex",
    maxWidth: "800px",
    flexDirection: "column",
    gap: "1rem",
  },
  title: {
    fontSize: fontSizes["3xl"],
    lineHeight: lineHeights["3xl"],
  },
  sections: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.5rem",
  },
  avatarColumn: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  accountFields: {
    display: "flex",
    maxWidth: "400px",
    flexDirection: "column",
    gap: "0.5rem",
  },
})

export function SettingsPage() {
  const userInfo = useUserFetch()
  const queryClient = useQueryClient()
  const uploadCreate = useUploadCreate()

  if (!userInfo.isSuccess) {
    return (
      <NavPage title="Settings">
        <Loader />
      </NavPage>
    )
  }

  return (
    <NavPage title="Settings">
      <div {...stylex.props(styles.page)}>
        <h1 {...stylex.props(styles.title)}>Settings</h1>

        <div {...stylex.props(styles.sections)}>
          <div {...stylex.props(styles.avatarColumn)}>
            <Avatar avatarURL={userInfo.data.avatar_url} size={72} />
            <FileTrigger
              acceptedFileTypes={["image/jpeg", "image/png"]}
              onSelect={(e) => {
                if (e == null) {
                  return
                }
                let files = Array.from(e)
                const file = files[0]
                // TODO: we should open this in a modal that:
                // 1. allows adjustments
                // 2. allows previewing of what it will look like
                uploadCreate.mutate(
                  {
                    file,
                    purpose: "profile",
                  },
                  {
                    onSuccess: (res) => {
                      // NOTE: there are other places in the cache that we
                      // should update (since it isn't normalized), but this is
                      // good enough
                      cacheUpsertUser(queryClient, {
                        updater: (prev) => {
                          if (prev == null) {
                            return prev
                          }
                          return produce(prev, (draft) => {
                            draft.avatar_url = res.url
                          })
                        },
                      })
                    },
                    onError: () => {
                      toast.error("problem changing profile picture")
                    },
                  },
                )
              }}
            >
              <Button size="small">
                {!uploadCreate.isPending
                  ? "Change profile picture"
                  : "Changing profile picture..."}
              </Button>
            </FileTrigger>
          </div>

          <div {...stylex.props(styles.accountFields)}>
            <ChangeEmail email={userInfo.data.email} />
            <ChangeName initialValue={userInfo.data.name} />
            <ChangeTeam />
            <ChangePassword />
          </div>
        </div>
        <ThemePicker />

        <Export />
        <Sessions />
        <DangerZone />
      </div>
    </NavPage>
  )
}
