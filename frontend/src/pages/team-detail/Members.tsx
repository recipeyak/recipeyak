import * as stylex from "@stylexjs/stylex"
import { DialogTrigger } from "react-aria-components"
import { Link } from "react-router-dom"

import { assertNever } from "@/assert"
import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { Loader } from "@/components/Loader"
import { Modal } from "@/components/Modal"
import { Select } from "@/components/Select"
import {
  Cell,
  Column,
  Row,
  Table,
  TableBody,
  TableHeader,
} from "@/components/Table"
import { formatHumanDateTime } from "@/date"
import { pathProfileById, pathTeamInvite } from "@/paths"
import { useTeamMemberDelete } from "@/queries/useTeamMemberDelete"
import { useTeamMembersList } from "@/queries/useTeamMembersList"
import { useTeamMemberUpdate } from "@/queries/useTeamMemberUpdate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { useUserId } from "@/useUserId"

const styles = stylex.create({
  title: {
    textAlign: "center",
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
    fontWeight: 700,
    color: colors.textMuted,
  },
  noMembers: {
    textAlign: "center",
  },
  link: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  stack: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
  level: {
    fontWeight: 500,
  },
  header: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  membersTitle: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
})

function MembersList({
  teamId,
  loading,
  members,
}: {
  teamId: number
  members: {
    id: number
    created: string
    level: "admin" | "contributor"
    user: { id: number; name: string | null; avatar_url: string; email: string }
  }[]
  loading: boolean
}) {
  const userId = useUserId()
  const deleteTeamMember = useTeamMemberDelete()
  const updateTeamMember = useTeamMemberUpdate()
  if (loading) {
    return <Loader />
  }

  if (members.length === 0) {
    return (
      <div>
        <h1 {...stylex.props(styles.title)}>No Team Members</h1>
        <div {...stylex.props(styles.noMembers)}>
          Add one via the Invite button
        </div>
      </div>
    )
  }

  const columns = [
    {
      id: "user" as const,
      name: "Member",
    },
    {
      id: "level" as const,
      name: "Level",
    },
    {
      id: "joinedAt" as const,
      name: "Joined",
    },
    {
      id: "action" as const,
      name: "Action",
    },
  ]

  const isTeamAdmin = members.some(
    (x) => x.level === "admin" && x.user.id === userId,
  )

  return (
    <Table label="members">
      <TableHeader columns={columns}>
        {(column) => {
          return <Column isRowHeader>{column.name}</Column>
        }}
      </TableHeader>
      <TableBody items={members}>
        {(member) => {
          return (
            <Row columns={columns}>
              {(column) => {
                if (column.id === "user") {
                  return (
                    <Cell>
                      <Link
                        {...stylex.props(styles.link)}
                        to={pathProfileById({
                          userId: member.user.id.toString(),
                        })}
                      >
                        <Avatar avatarURL={member.user.avatar_url} />
                        <span>{member.user.email}</span>
                      </Link>
                    </Cell>
                  )
                } else if (column.id === "joinedAt") {
                  return (
                    <Cell>{formatHumanDateTime(new Date(member.created))}</Cell>
                  )
                } else if (column.id === "action") {
                  return (
                    <Cell>
                      {member.user.id === userId || isTeamAdmin ? (
                        <DialogTrigger>
                          <Button variant="danger" size="small">
                            {member.user.id === userId ? "Leave" : "Remove"}
                          </Button>
                          <Modal title="Delete Note">
                            <div {...stylex.props(styles.stack)}>
                              <div>
                                Are you sure you want to remove this member:{" "}
                                {member.user.name}?
                              </div>
                              <div {...stylex.props(styles.dialogActions)}>
                                <Button>Cancel</Button>
                                <Button
                                  variant="danger"
                                  loading={deleteTeamMember.isPending}
                                  onClick={() => {
                                    deleteTeamMember.mutate({
                                      teamId,
                                      memberId: member.id,
                                    })
                                  }}
                                >
                                  {!deleteTeamMember.isPending
                                    ? "Remove"
                                    : "Removing..."}
                                </Button>
                              </div>
                            </div>
                          </Modal>
                        </DialogTrigger>
                      ) : (
                        <div>–</div>
                      )}
                    </Cell>
                  )
                } else if (column.id === "level") {
                  return (
                    <Cell>
                      {isTeamAdmin ? (
                        <Select
                          value={member.level}
                          onChange={(e) => {
                            updateTeamMember.mutate({
                              teamId,
                              memberId: member.id,
                              // oxlint-disable-next-line typescript/consistent-type-assertions
                              level: e.target.value as "admin" | "contributor",
                            })
                          }}
                        >
                          <option value="admin">Admin</option>
                          <option value="contributor">Contributor</option>
                        </Select>
                      ) : (
                        <div {...stylex.props(styles.level)}>
                          {member.level}
                        </div>
                      )}
                    </Cell>
                  )
                } else {
                  assertNever(column)
                }
              }}
            </Row>
          )
        }}
      </TableBody>
    </Table>
  )
}

export function Members({ teamId }: { teamId: number }) {
  const teamMembers = useTeamMembersList({ teamId })
  return (
    <div {...stylex.props(styles.stack)}>
      <div {...stylex.props(styles.header)}>
        <h2 {...stylex.props(styles.membersTitle)}>Members</h2>
        <Button
          variant="primary"
          to={pathTeamInvite({ teamId: teamId.toString() })}
        >
          Invite
        </Button>
      </div>
      <MembersList
        teamId={teamId}
        loading={teamMembers.isPending}
        members={teamMembers.data ?? []}
      />
    </div>
  )
}
