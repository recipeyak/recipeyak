import * as stylex from "@stylexjs/stylex"
import React, { useState } from "react"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { RadioButton } from "@/components/RadioButton"
import { TextInput } from "@/components/TextInput"
import { ROLES } from "@/pages/team-invite/teamConstants"
import { useTeamCreate } from "@/queries/useTeamCreate"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  container: {
    marginInline: "auto",
    maxWidth: "800px",
  },
  title: {
    fontSize: "2.25rem",
    lineHeight: "2.5rem",
  },
  label: {
    marginBottom: "0.75rem",
    display: "flex",
    alignItems: "center",
  },
  textInput: {
    marginLeft: "0.5rem",
  },
  teamCreatePageTitle: {
    fontSize: "1.5rem",
    lineHeight: "2rem",
  },
  teamCreatePageTextInput: {
    marginBottom: "1rem",
  },
  teamCreatePageLabel: {
    display: "flex",
    alignItems: "center",
    paddingBottom: "1rem",
  },
  radioButton: {
    marginRight: "0.5rem",
  },
  levelName: {
    fontSize: "1rem",
    lineHeight: "1.5rem",
    fontWeight: 500,
  },
  text: {
    color: colors.textMuted,
  },
  teamCreatePageContainer: {
    marginBottom: "0.5rem",
  },
})

export function TeamCreatePage() {
  const [name, setName] = useState("")
  const [emails, setEmails] = useState("")
  const [level, setLevel] = useState<"admin" | "contributor">("contributor")
  const teamCreate = useTeamCreate()
  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    const emailsList = emails.split(",").filter((x) => x !== "")
    teamCreate.mutate({ name, emails: emailsList, level })
  }

  return (
    <NavPage title="Create a Team">
      <div {...stylex.props(styles.container)}>
        <h1 {...stylex.props(styles.title)}>Create Team</h1>
        <form action="" onSubmit={handleSubmit}>
          <label {...stylex.props(styles.label)}>
            Name
            <TextInput
              value={name}
              onChange={(e) => {
                setName(e.target.value)
              }}
              xstyle={styles.textInput}
              placeholder="A Great Team Name"
              name="name"
            />
          </label>

          <div>
            <h2 {...stylex.props(styles.teamCreatePageTitle)}>
              Invite Team Members
            </h2>

            <TextInput
              xstyle={styles.teamCreatePageTextInput}
              value={emails}
              name="emails"
              onChange={(e) => {
                setEmails(e.target.value)
              }}
              placeholder="emails seperated by commas • j@example.com,hey@example.com"
            />
            {ROLES.map(({ name, value, description }, id) => (
              <label key={id} {...stylex.props(styles.teamCreatePageLabel)}>
                <RadioButton
                  xstyle={styles.radioButton}
                  name="level"
                  checked={level === value}
                  value={value}
                  onChange={(e) => {
                    // oxlint-disable-next-line typescript/consistent-type-assertions
                    setLevel(e.target.value as "admin" | "contributor")
                  }}
                />
                <div>
                  <h4 {...stylex.props(styles.levelName)}>{name}</h4>

                  {/* oxlint-disable-next-line react/forbid-elements */}
                  <p {...stylex.props(styles.text)}>{description}</p>
                </div>
              </label>
            ))}
            <div {...stylex.props(styles.teamCreatePageContainer)}>
              {/* oxlint-disable-next-line react/forbid-elements */}
              <b>Note:</b> Users without an account will be sent an email asking
              to create one.
            </div>
          </div>

          <Button
            type="submit"
            variant="primary"
            loading={teamCreate.isPending}
          >
            Create Team
          </Button>
        </form>
      </div>
    </NavPage>
  )
}
