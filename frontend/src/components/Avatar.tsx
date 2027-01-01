import * as stylex from "@stylexjs/stylex"

import { assertNever } from "@/assert"
import { breakpoints, colors } from "@/tokens.stylex"
import { formatImg } from "@/url"

const styles = stylex.create({
  avatar: {
    maxHeight: "none",
    borderRadius: "9999px",
    backgroundColor: colors.backgroundEmptyImage,
    objectFit: "cover",
    display: { default: null, [breakpoints.print]: "none" },
  },
  size20: {
    height: "20px",
    width: "20px",
    minWidth: "20px",
  },
  size30: {
    height: "30px",
    width: "30px",
    minWidth: "30px",
  },
  size72: {
    height: "70px",
    width: "70px",
    minWidth: "70px",
  },
  size96: {
    height: "96px",
    width: "96px",
    minWidth: "96px",
  },
  clickable: {
    cursor: "pointer",
  },
  grayscale: {
    filter: "grayscale(100%)",
  },
})

function UserProfileImage({
  onClick,
  tabIndex,
  xstyle,
  size,
  alt,
  src,
}: {
  onClick: (() => void) | undefined
  tabIndex?: number
  xstyle?: stylex.StyleXStyles
  size: 20 | 30 | 72 | 96
  src: string
  alt: string
}) {
  return (
    <img
      {...stylex.props(getAvatarStyles(size), xstyle)}
      onClick={onClick}
      tabIndex={tabIndex}
      width={size}
      height={size}
      alt={alt}
      src={formatImg(src)}
    />
  )
}

function UserProfileImagePlaceholder({
  onClick,
  tabIndex,
  xstyle,
  size,
}: {
  onClick: (() => void) | undefined
  tabIndex?: number
  xstyle?: stylex.StyleXStyles
  size: 20 | 30 | 72 | 96
}) {
  return (
    <div
      {...stylex.props(getAvatarStyles(size), xstyle)}
      onClick={onClick}
      tabIndex={tabIndex}
    />
  )
}

function getAvatarStyles(size: 20 | 30 | 72 | 96) {
  return [
    styles.avatar,
    size === 20
      ? styles.size20
      : size === 30
        ? styles.size30
        : size === 72
          ? styles.size72
          : size === 96
            ? styles.size96
            : assertNever(size),
  ]
}

export function Avatar({
  avatarURL,
  onClick,
  tabIndex,
  grayscale,
  size = 30,
  xstyle,
}: {
  avatarURL: string | null
  onClick?: () => void
  tabIndex?: number
  size?: 20 | 30 | 72 | 96
  grayscale?: boolean
  xstyle?: stylex.StyleXStyles
}) {
  if (avatarURL == null) {
    return (
      <UserProfileImagePlaceholder
        size={size}
        onClick={onClick}
        xstyle={[grayscale && styles.grayscale, xstyle]}
        tabIndex={tabIndex}
      />
    )
  }
  return (
    <UserProfileImage
      onClick={onClick}
      size={size}
      src={avatarURL}
      alt="avatar"
      tabIndex={tabIndex}
      xstyle={[
        onClick != null && styles.clickable,
        grayscale && styles.grayscale,
        xstyle,
      ]}
    />
  )
}
