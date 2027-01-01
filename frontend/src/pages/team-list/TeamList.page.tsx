import * as stylex from "@stylexjs/stylex"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { Invites } from "@/pages/team-list/Invites"
import { TeamsList } from "@/pages/team-list/Teams"
import { pathTeamCreate } from "@/paths"

const styles = stylex.create({
  column: {
    marginInline: "auto",
    display: "flex",
    maxWidth: "800px",
    flexDirection: "column",
    gap: "1rem",
  },
  teamListPageColumn: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  row: {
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
      <div {...stylex.props(styles.column)}>
        <div {...stylex.props(styles.teamListPageColumn)}>
          <div {...stylex.props(styles.row)}>
            <h2 {...stylex.props(styles.title)}>Teams</h2>
            <Button to={pathTeamCreate({})}>Create a Team</Button>
          </div>

          <TeamsList />
        </div>

        <div {...stylex.props(styles.teamListPageColumn)}>
          <h2 {...stylex.props(styles.title)}>Invites</h2>
          <Invites />
        </div>
      </div>
    </NavPage>
  )
}
