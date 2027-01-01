import * as stylex from "@stylexjs/stylex"
import { useRef } from "react"

import { breakpoints, colors } from "@/tokens.stylex"
import { formatImg, formatImgSmall } from "@/url"
import { useIntersectionObserver } from "@/useIntersectionObserver"

const styles = stylex.create({
  root: {
    position: "relative",
    backgroundColor: colors.backgroundEmptyImage,
  },
  rounded: {
    borderRadius: "0.375rem",
  },
  roundDesktop: {
    borderRadius: { default: null, [breakpoints.sm]: "0.375rem" },
  },
  image: {
    position: "absolute",
    zIndex: 1,
    height: "100%",
    width: "100%",
    objectFit: "cover",
  },
  grayscale: {
    filter: "grayscale(100%)",
  },
  background: {
    position: "absolute",
    inset: 0,
    backgroundSize: "cover",
    backgroundPosition: "center",
  },
  backgroundImage: (backgroundImage: string) => ({ backgroundImage }),
  minWidth: (minWidth: number | string) => ({ minWidth }),
  minHeight: (minHeight: number | string) => ({ minHeight }),
  fullWidth: {
    width: "100%",
  },
  fullHeight: {
    height: "100%",
  },
  blur: {
    "::after": {
      content: "''",
      pointerEvents: "none",
      position: "absolute",
      height: "100%",
      width: "100%",
      backdropFilter: "blur(6px)",
    },
  },
  blurRounded: {
    "::after": { borderRadius: "0.375rem" },
  },
})

export function Image({
  sources,
  height,
  width,
  blur,
  rounded,
  roundDesktop,
  grayscale,
  loading,
  onClick,
  lazyLoad,
  size: imgx,
  ...rest
}: {
  readonly sources:
    | {
        readonly url: string
        readonly backgroundUrl: string | null
      }
    | null
    | undefined
  readonly height?: number
  readonly width?: number
  readonly blur?: "none"
  readonly grayscale?: boolean
  readonly loading?: "eager" | "lazy"
  readonly rounded?: boolean
  readonly roundDesktop?: boolean
  readonly onClick?: () => void
  readonly lazyLoad?: boolean
  readonly size: "small" | "large" | "original"
  ariaLabel?: string
}) {
  const ref = useRef<HTMLDivElement | null>(null)
  const entry = useIntersectionObserver(ref, sources?.url, {
    // How much to expand element's margin before calculating intersections
    // Means we load images before they're in view so there isn't a pop in.
    //
    // NOTE: Might need to tweak this, maybe consider scroll velocity?
    rootMargin: "500px",
  })
  const isVisible = !lazyLoad || entry?.isIntersecting

  const formatSource = (source: string) => {
    switch (imgx) {
      case "large": {
        return formatImg(source)
      }
      case "small": {
        return formatImgSmall(source)
      }
      case "original": {
        return source
      }
    }
  }
  return (
    <div
      ref={ref}
      onClick={onClick}
      {...stylex.props(
        styles.root,
        width != null ? styles.minWidth(width) : styles.fullWidth,
        height != null ? styles.minHeight(height) : styles.fullHeight,
        roundDesktop && styles.roundDesktop,
        rounded && styles.rounded,
      )}
      aria-label={rest.ariaLabel}
    >
      {sources != null && isVisible && (
        <>
          <img
            src={formatSource(sources.url ?? "")}
            loading={loading}
            // set key to forcefull replace DOM node.
            key={formatSource(sources.url ?? "")}
            {...stylex.props(
              styles.image,
              roundDesktop && styles.roundDesktop,
              rounded && styles.rounded,
              grayscale && styles.grayscale,
            )}
          />
          <div
            // set key to forcefull replace DOM node.
            key={sources.backgroundUrl ?? ""}
            {...stylex.props(
              styles.background,
              sources.backgroundUrl
                ? styles.backgroundImage(`url(${sources.backgroundUrl})`)
                : null,
              roundDesktop && styles.roundDesktop,
              rounded && styles.rounded,
              grayscale && styles.grayscale,
              blur !== "none" && styles.blur,
              blur !== "none" &&
                (rounded || roundDesktop) &&
                styles.blurRounded,
            )}
          />
        </>
      )}
    </div>
  )
}
