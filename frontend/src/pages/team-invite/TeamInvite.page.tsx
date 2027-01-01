import * as stylex from "@stylexjs/stylex"
import { useState } from "react"
import { Link, RouteComponentProps } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { RadioButton } from "@/components/RadioButton"
import { TextInput } from "@/components/TextInput"
import { ROLES } from "@/pages/team-invite/teamConstants"
import { useTeam } from "@/queries/useTeamFetch"
import { useTeamInviteCreate } from "@/queries/useTeamInviteCreate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { teamURL } from "@/urls"

const styles = stylex.create({
  page: {
    marginInline: "auto",
    maxWidth: "800px",
  },
  title: {
    padding: "1rem",
    textAlign: "center",
    fontSize: fontSizes["4xl"],
    lineHeight: lineHeights["4xl"],
    fontWeight: 500,
  },
  section: {
    marginBottom: "0.5rem",
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  sectionTitle: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
  textInput: {
    marginBottom: "1rem",
  },
  label: {
    display: "flex",
    alignItems: "center",
    paddingBottom: "1rem",
  },
  radioButton: {
    marginRight: "0.5rem",
  },
  levelName: {
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    fontWeight: 500,
  },
  levelDescription: {
    color: colors.textMuted,
  },
  note: {
    marginBottom: "0.5rem",
  },
})

interface ITeamInviteProps extends RouteComponentProps<{ teamId: string }> {}

export function TeamInvitePage(props: ITeamInviteProps) {
  const id = parseInt(props.match.params.teamId, 10)
  const teamInfo = useTeam({ teamId: id })
  const sendInvites = useTeamInviteCreate()
  const [level, setLevel] = useState<"admin" | "contributor">("contributor")
  const [emails, setEmails] = useState("")

  if (teamInfo.isError) {
    return <div>error loading team</div>
  }
  if (teamInfo.isPending) {
    return <div>loading team...</div>
  }

  return (
    <NavPage title="Team Invite">
      <div {...stylex.props(styles.page)}>
        <Link to={teamURL(id, teamInfo.data.name)}>
          <h1 {...stylex.props(styles.title)}>{teamInfo.data.name}</h1>
        </Link>

        {/* oxlint-disable-next-line react/forbid-elements */}
        <section {...stylex.props(styles.section)}>
          <h2 {...stylex.props(styles.sectionTitle)}>Invite Team Members</h2>
        </section>
        <form
          action=""
          onSubmit={(e) => {
            e.preventDefault()
            sendInvites.mutate(
              {
                teamId: id,
                emails: emails.split(",").filter((x) => x !== ""),
                level,
              },
              {
                onSuccess: () => {
                  setEmails("")
                },
              },
            )
          }}
        >
          <TextInput
            xstyle={styles.textInput}
            value={emails}
            name="emails"
            onChange={(e) => {
              setEmails(e.target.value)
            }}
            placeholder="emails seperated by commas • j@example.com,hey@example.com"
          />
          {ROLES.map((role, index) => (
            <label key={index} {...stylex.props(styles.label)}>
              <RadioButton
                xstyle={styles.radioButton}
                name="level"
                checked={level === role.value}
                value={role.value}
                onChange={(e) => {
                  // oxlint-disable-next-line typescript/consistent-type-assertions
                  setLevel(e.target.value as "admin" | "contributor")
                }}
              />
              <div>
                <h4 {...stylex.props(styles.levelName)}>{role.name}</h4>

                {/* oxlint-disable-next-line react/forbid-elements */}
                <p {...stylex.props(styles.levelDescription)}>
                  {role.description}
                </p>
              </div>
            </label>
          ))}

          {/* oxlint-disable-next-line react/forbid-elements */}
          <p {...stylex.props(styles.note)}>
            {/* oxlint-disable-next-line react/forbid-elements */}
            <b>Note:</b> Users without an account will be sent an email asking
            to create one.
          </p>
          <Button
            type="submit"
            variant="primary"
            loading={sendInvites.isPending}
          >
            Send Invite
          </Button>
        </form>
      </div>
    </NavPage>
  )
}
