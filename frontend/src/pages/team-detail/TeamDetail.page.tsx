import * as stylex from "@stylexjs/stylex"
import { AxiosError } from "axios"
import React, { useState } from "react"
import { DialogTrigger } from "react-aria-components"
import { RouteComponentProps } from "react-router"
import { Link } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { Helmet } from "@/components/Helmet"
import { Label } from "@/components/Label"
import { Modal } from "@/components/Modal"
import { NavPage } from "@/components/Page"
import { Tab, Tabs } from "@/components/Tabs"
import { TextInput } from "@/components/TextInput"
import { Members } from "@/pages/team-detail/Members"
import { useTeamDelete } from "@/queries/useTeamDelete"
import { useTeam } from "@/queries/useTeamFetch"
import { useTeamUpdate } from "@/queries/useTeamUpdate"
import { fontSizes, lineHeights } from "@/tokens.stylex"
import { teamSettingsURL, teamURL } from "@/urls"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  footer: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
  message: {
    textAlign: "center",
  },
  page: {
    marginInline: "auto",
    maxWidth: "800px",
  },
  title: {
    padding: "0.75rem",
    textAlign: "center",
    fontSize: fontSizes["4xl"],
    lineHeight: lineHeights["4xl"],
    fontWeight: 500,
  },
})

function TeamSettings({ id, name: initialName }: { id: number; name: string }) {
  const [name, setName] = useState(initialName)

  const teamUpdate = useTeamUpdate()
  const teamDelete = useTeamDelete()

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    teamUpdate.mutate({ teamId: id, payload: { name } })
  }

  return (
    <form onSubmit={handleSubmit} {...stylex.props(styles.root)}>
      <Label>Team Name</Label>
      <TextInput
        disabled={false}
        onChange={(e) => {
          setName(e.target.value)
        }}
        placeholder="The Grand Budapest Staff"
        value={name}
        name="name"
      />
      <div {...stylex.props(styles.footer)}>
        <DialogTrigger>
          <Button variant="danger">Delete Team</Button>
          <Modal title="Delete Team">
            <div {...stylex.props(styles.root)}>
              <div>Are you sure you want to delete this team "{name}"?</div>
              <div {...stylex.props(styles.dialogActions)}>
                <Button>Cancel</Button>
                <Button
                  variant="danger"
                  loading={teamDelete.isPending}
                  onClick={() => {
                    teamDelete.mutate({
                      teamId: id,
                    })
                  }}
                >
                  {!teamDelete.isPending ? "Delete Team" : "Deleting Team..."}
                </Button>
              </div>
            </div>
          </Modal>
        </DialogTrigger>
        <Button variant="primary" type="submit" loading={teamUpdate.isPending}>
          Save Changes
        </Button>
      </div>
    </form>
  )
}

const is404 = (err: unknown) =>
  // oxlint-disable-next-line typescript/consistent-type-assertions
  (err as AxiosError | undefined)?.response?.status === 404

export function TeamDetailPage(props: RouteComponentProps<{ teamId: string }>) {
  const id = parseInt(props.match.params.teamId, 10)
  const teamInfo = useTeam({ teamId: id })
  if (is404(teamInfo.error)) {
    return (
      <NavPage title="Team">
        <div {...stylex.props(styles.message)}>team not found</div>
      </NavPage>
    )
  }

  if (teamInfo.isError) {
    return (
      <NavPage title="Team">
        <div {...stylex.props(styles.message)}>error fetching team</div>
      </NavPage>
    )
  }

  if (teamInfo.isPending) {
    return (
      <NavPage title="Team">
        <div {...stylex.props(styles.message)}>loading team...</div>
      </NavPage>
    )
  }

  const isSettings = props.match.url.endsWith("settings")

  return (
    <NavPage title="Team">
      <div {...stylex.props(styles.page)}>
        <Helmet title="Team" />
        <div>
          <h1 {...stylex.props(styles.title)}>{teamInfo.data.name}</h1>
        </div>
        <Tabs>
          <Tab isActive={!isSettings}>
            <Link to={teamURL(id, teamInfo.data.name)}>Team</Link>
          </Tab>
          <Tab isActive={isSettings}>
            <Link to={teamSettingsURL(id, teamInfo.data.name)}>Settings</Link>
          </Tab>
        </Tabs>
        {isSettings ? (
          <TeamSettings id={id} name={teamInfo.data.name} />
        ) : (
          <Members teamId={id} />
        )}
      </div>
    </NavPage>
  )
}
