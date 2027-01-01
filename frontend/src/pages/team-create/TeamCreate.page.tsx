import * as stylex from "@stylexjs/stylex"
import React, { useState } from "react"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { RadioButton } from "@/components/RadioButton"
import { TextInput } from "@/components/TextInput"
import { ROLES } from "@/pages/team-invite/teamConstants"
import { useTeamCreate } from "@/queries/useTeamCreate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  page: {
    marginInline: "auto",
    maxWidth: "800px",
  },
  title: {
    fontSize: fontSizes["4xl"],
    lineHeight: lineHeights["4xl"],
  },
  label: {
    marginBottom: "0.75rem",
    display: "flex",
    alignItems: "center",
  },
  textInput: {
    marginLeft: "0.5rem",
  },
  sectionTitle: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
  emailsInput: {
    marginBottom: "1rem",
  },
  levelOption: {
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
      <div {...stylex.props(styles.page)}>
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
            <h2 {...stylex.props(styles.sectionTitle)}>Invite Team Members</h2>

            <TextInput
              xstyle={styles.emailsInput}
              value={emails}
              name="emails"
              onChange={(e) => {
                setEmails(e.target.value)
              }}
              placeholder="emails seperated by commas • j@example.com,hey@example.com"
            />
            {ROLES.map(({ name, value, description }, id) => (
              <label key={id} {...stylex.props(styles.levelOption)}>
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
                  <p {...stylex.props(styles.levelDescription)}>
                    {description}
                  </p>
                </div>
              </label>
            ))}
            <div {...stylex.props(styles.note)}>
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
