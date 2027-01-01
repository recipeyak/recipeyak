import * as stylex from "@stylexjs/stylex"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { Invites } from "@/pages/team-list/Invites"
import { TeamsList } from "@/pages/team-list/Teams"
import { pathTeamCreate } from "@/paths"

const styles = stylex.create({
  page: {
    marginInline: "auto",
    display: "flex",
    maxWidth: "800px",
    flexDirection: "column",
    gap: "1rem",
  },
  section: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  sectionHeader: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  title: {
    fontSize: "1.5rem",
    lineHeight: "2rem",
  },
})

export function TeamListPage() {
  return (
    <NavPage title="Teams">
      <div {...stylex.props(styles.page)}>
        <div {...stylex.props(styles.section)}>
          <div {...stylex.props(styles.sectionHeader)}>
            <h2 {...stylex.props(styles.title)}>Teams</h2>
            <Button to={pathTeamCreate({})}>Create a Team</Button>
          </div>

          <TeamsList />
        </div>

        <div {...stylex.props(styles.section)}>
          <h2 {...stylex.props(styles.title)}>Invites</h2>
          <Invites />
        </div>
      </div>
    </NavPage>
  )
}
