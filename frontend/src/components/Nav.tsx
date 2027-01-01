import * as stylex from "@stylexjs/stylex"
import { Calendar, HomeIcon, LayoutGridIcon, PlusIcon } from "lucide-react"
import { Menu, MenuTrigger, Separator } from "react-aria-components"

import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { MenuItem } from "@/components/MenuItem"
import { MenuPopover } from "@/components/MenuPopover"
import { NavLink } from "@/components/NavLink"
import { NavRecipeSearch } from "@/components/NavRecipeSearch"
import {
  pathHome,
  pathProfileById,
  pathRecipeAdd,
  pathRecipesList,
  pathSchedule,
  pathSettings,
  pathTeamList,
} from "@/paths"
import { useAuthLogout } from "@/queries/useAuthLogout"
import { useTeam } from "@/queries/useTeamFetch"
import { breakpoints, colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { notUndefined } from "@/typeguard"
import { useMedia } from "@/useMedia"
import { useSentryFeedback } from "@/useSentryFeedback"
import { useTeamId } from "@/useTeamId"
import { useUser } from "@/useUser"

const styles = stylex.create({
  button: {
    gridColumnStart: "3",
    gridColumnEnd: "4",
    borderRadius: "9999px",
    borderStyle: "none",
    paddingInline: 0,
    paddingBlock: 0,
  },
  menu: {
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  userInfo: {
    paddingBottom: "0.25rem",
  },
  userInfoDetail: {
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
  },
  divider: {
    marginBlock: "0.25rem",
    height: "1px",
    backgroundColor: colors.border,
  },
  navLink: {
    gridColumnStart: "3",
    gridColumnEnd: "4",
    flexGrow: 0,
    flexShrink: 0,
    flexBasis: "auto",
  },
  addRecipeItem: {
    display: "flex",
    alignItems: "center",
    gap: "0.25rem",
  },
  navItemLabel: {
    display: { default: "none", [breakpoints.xl]: "block" },
  },
  navItem: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  root: {
    gridColumnStart: "3",
    display: "flex",
    justifyContent: "flex-end",
    gap: { default: "0.5rem", [breakpoints.sm]: "1.5rem" },
  },
  navbar: {
    position: "sticky",
    bottom: { default: 0, [breakpoints.sm]: "unset" },
    zIndex: { default: 1000, [breakpoints.sm]: "unset" },
    display: {
      default: "flex",
      [breakpoints.print]: "none",
      [breakpoints.md]: "grid",
    },
    height: "3.5rem",
    flexShrink: 0,
    alignItems: "center",
    justifyContent: "space-between",
    gap: "1rem",
    paddingLeft: { default: "1.5rem", [breakpoints.sm]: "0.25rem" },
    paddingRight: { default: "1.5rem", [breakpoints.sm]: "0.5rem" },
    paddingBottom: "0.25rem",
    backdropFilter: { default: "blur(28.5px)", [breakpoints.sm]: "none" },
    backgroundColor: { default: null, [breakpoints.sm]: "unset" },
    gridTemplateColumns: {
      default: null,
      [breakpoints.md]: "repeat(3, minmax(0, 1fr))",
    },
  },
  homeLink: {
    gridColumnStart: "1",
    gridColumnEnd: "2",
    justifySelf: "start",
  },
  homeLabel: {
    display: { default: "none", [breakpoints.sm]: "block" },
  },
})

function UserDropdown() {
  const user = useUser()

  const logoutUser = useAuthLogout()
  const feedback = useSentryFeedback()

  const menuItems = [
    {
      type: "menuitem",
      label: "Profile",
      to: pathProfileById({ userId: String(user.id) }),
    },
    {
      type: "menuitem",
      label: "Settings",
      to: pathSettings({}),
    },
    {
      type: "menuitem",
      label: "Teams",
      to: pathTeamList({}),
    },
    {
      type: "separator",
      id: "separator-1",
    },
    feedback
      ? {
          type: "menuitem",
          label: "Send Feedback",
          onClick: async () => {
            await feedback.open()
          },
        }
      : null,
    {
      type: "menuitem",
      label: "Logout",
      onClick: () => {
        logoutUser.mutate()
      },
    },
  ].filter(notUndefined)

  const teamId = useTeamId()
  const team = useTeam({ teamId })

  return (
    <MenuTrigger>
      <Button xstyle={styles.button}>
        <Avatar avatarURL={user.avatarURL} />
      </Button>
      <MenuPopover>
        <Menu
          {...stylex.props(styles.menu)}
          onAction={(key) => {
            const metadata = menuItems.find(
              (x) => x.type === "menuitem" && x.label === key,
            )
            if (metadata?.type === "menuitem") {
              metadata.onClick?.()
            }
          }}
          disabledKeys={["meta-info"]}
        >
          <MenuItem id="meta-info" isInfo>
            <div {...stylex.props(styles.userInfo)}>
              <span>{user.name ?? user.email}</span>
              <span> · </span>
              <span {...stylex.props(styles.userInfoDetail)}>
                {team.data?.name}
              </span>
              <div {...stylex.props(styles.userInfoDetail)}>{user.email}</div>
            </div>
          </MenuItem>
          <Separator {...stylex.props(styles.divider)} />
          {menuItems.map((menuItem) => {
            if (menuItem.type === "separator") {
              return (
                <Separator
                  id={menuItem.id}
                  key={menuItem.id}
                  {...stylex.props(styles.divider)}
                />
              )
            }
            return (
              <MenuItem
                id={menuItem.label}
                key={menuItem.label}
                href={menuItem.to}
              >
                {menuItem.label}
              </MenuItem>
            )
          })}
        </Menu>
      </MenuPopover>
    </MenuTrigger>
  )
}

function NavButtons({ size }: { size: number }) {
  const isSmallerOrGreater = useMedia("(min-width: 640px)")
  const items = (
    <>
      <NavLink to={pathRecipeAdd({})} xstyle={styles.navLink}>
        <div {...stylex.props(styles.addRecipeItem)}>
          <PlusIcon size={size} />
          <div {...stylex.props(styles.navItemLabel)}>Add Recipe</div>
        </div>
      </NavLink>

      <NavLink to={pathRecipesList({})} xstyle={styles.navLink}>
        <div {...stylex.props(styles.navItem)}>
          <LayoutGridIcon size={size} />
          <div {...stylex.props(styles.navItemLabel)}>Browse</div>
        </div>
      </NavLink>
      <NavLink to={pathSchedule({})} xstyle={styles.navLink}>
        <div {...stylex.props(styles.navItem)}>
          <Calendar size={size} />
          <div {...stylex.props(styles.navItemLabel)}>Calendar</div>
        </div>
      </NavLink>

      <UserDropdown />
    </>
  )
  if (isSmallerOrGreater) {
    return <div {...stylex.props(styles.root)}>{items}</div>
  }
  return items
}

export function Navbar({
  includeSearch = true,
  setShowRecipeSearch,
  triggerRef,
  xstyle,
}: {
  includeSearch?: boolean
  setShowRecipeSearch: React.Dispatch<React.SetStateAction<boolean>>
  triggerRef: React.RefObject<HTMLButtonElement | null>
  xstyle?: stylex.StyleXStyles
}) {
  const isSmallerOrGreater = useMedia("(min-width: 640px)")
  const size = isSmallerOrGreater ? 20 : 24
  return (
    <nav {...stylex.props(styles.navbar, xstyle)}>
      <NavLink to={pathHome({})} xstyle={styles.homeLink}>
        <div {...stylex.props(styles.navItem)}>
          <HomeIcon size={size} />
          <div {...stylex.props(styles.homeLabel)}>Home</div>
        </div>
      </NavLink>
      {(includeSearch || !isSmallerOrGreater) && (
        <NavRecipeSearch
          size={size}
          setShowPopover={setShowRecipeSearch}
          triggerRef={triggerRef}
        />
      )}
      <NavButtons size={size} />
    </nav>
  )
}
