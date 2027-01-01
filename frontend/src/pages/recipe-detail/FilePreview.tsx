import * as stylex from "@stylexjs/stylex"

import { breakpoints, colors } from "@/tokens.stylex"
import { formatImg } from "@/url"

const styles = stylex.create({
  root: {
    display: { default: "grid", [breakpoints.print]: "none" },
    borderRadius: "0.375rem",
    backgroundColor: colors.backgroundEmptyImage,
  },
  image: {
    zIndex: 10,
    borderRadius: "0.375rem",
    objectFit: "cover",
    gridRowStart: 1,
    gridColumnStart: 1,
  },
  loading: {
    filter: "grayscale(100%)",
  },
  fill: {
    aspectRatio: "1 / 1",
    width: "100%",
  },
  thumbnail: {
    height: "100px",
    width: "100px",
  },
  background: {
    position: "relative",
    borderRadius: "0.375rem",
    backgroundSize: "cover",
    backgroundPosition: "center",
    backgroundRepeat: "no-repeat",
    objectFit: "cover",
    gridRowStart: 1,
    gridColumnStart: 1,
    "::after": {
      content: "''",
      pointerEvents: "none",
      position: "absolute",
      height: "100%",
      width: "100%",
      borderRadius: "0.375rem",
      backdropFilter: "blur(6px)",
    },
  },
})

export function FilePreview({
  src,
  isLoading,
  backgroundUrl,
  contentType,
  fill,
  onClick,
}: {
  src: string
  contentType: string
  isLoading?: boolean
  backgroundUrl: string | null
  fill?: boolean
  onClick?: () => void
}) {
  const sizeStyle = fill ? styles.fill : styles.thumbnail
  return (
    <div {...stylex.props(styles.root)} onClick={onClick}>
      <img
        {...stylex.props(styles.image, sizeStyle, isLoading && styles.loading)}
        loading="lazy"
        src={contentType.startsWith("image/") ? formatImg(src) : src}
      />
      {backgroundUrl != null && (
        <div
          // oxlint-disable-next-line local/no-restricted-syntax
          style={{
            // TODO: could use a css var
            backgroundImage: `url(${backgroundUrl})`,
          }}
          {...stylex.props(styles.background, sizeStyle)}
        />
      )}
    </div>
  )
}
