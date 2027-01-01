import * as stylex from "@stylexjs/stylex"
import { LocationDescriptor } from "history"
import * as React from "react"
import { ForwardedRef, forwardRef, useRef } from "react"
import { useButton, useFocusVisible, useHover } from "react-aria"
// oxlint-disable-next-line no-restricted-imports
import { Button as AriaButton, PressEvent } from "react-aria-components"
import { Link } from "react-router-dom"

import { assertNever } from "@/assert"
import { focusVisibleStyles } from "@/components/ButtonStyles"
import {
  breakpoints,
  colors,
  fontSizes,
  lineHeights,
  palette,
} from "@/tokens.stylex"

const styles = stylex.create({
  normalDisabled: {
    borderColor: colors.normalDisabledBorder,
    backgroundColor: colors.normalDisabledBg,
    color: colors.normalDisabledText,
  },
  normalPressed: {
    borderColor: colors.normalActiveBorder,
    backgroundColor: colors.normalActiveBg,
    color: colors.normalActiveText,
  },
  normalHovered: {
    borderColor: colors.normalHoverBorder,
    backgroundColor: colors.normalHoverBg,
    color: colors.normalHoverText,
  },
  normal: {
    borderColor: colors.normalDefaultBorder,
    backgroundColor: colors.normalDefaultBg,
    color: colors.normalDefaultText,
  },
  primaryDisabled: {
    borderColor: colors.primaryDisabledBorder,
    backgroundColor: colors.primaryDisabledBg,
    color: colors.primaryDisabledText,
  },
  primaryPressed: {
    borderColor: colors.primaryActiveBorder,
    backgroundColor: colors.primaryActiveBg,
    color: colors.primaryActiveText,
  },
  primaryHovered: {
    borderColor: colors.primaryHoverBorder,
    backgroundColor: colors.primaryHoverBg,
    color: colors.primaryHoverText,
  },
  primary: {
    borderColor: colors.primaryDefaultBorder,
    backgroundColor: colors.primaryDefaultBg,
    color: colors.primaryDefaultText,
  },
  dangerDisabled: {
    borderColor: colors.dangerDisabledBorder,
    backgroundColor: colors.dangerDisabledBg,
    color: colors.dangerDisabledText,
  },
  dangerHovered: {
    borderColor: colors.dangerHoverBorder,
    backgroundColor: colors.dangerHoverBg,
    color: colors.dangerHoverText,
  },
  dangerPressed: {
    borderColor: colors.dangerActiveBorder,
    backgroundColor: colors.dangerActiveBg,
  },
  danger: {
    borderColor: colors.dangerDefaultBorder,
    backgroundColor: colors.dangerDefaultBg,
    color: colors.dangerDefaultText,
  },
  gradient: {
    pointerEvents: "auto",
    borderStyle: "none",
    color: "white",
    boxShadow: "none",
    backdropFilter: "blur(10px)",
    backgroundColor: palette.imageControl,
  },
  sizeSmall: {
    fontSize: fontSizes.xs,
  },
  sizeLarge: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
  base: {
    position: "relative",
    display: { default: "inline-flex", [breakpoints.print]: "none" },
    cursor: { default: "pointer", ":disabled": "default" },
    userSelect: "none",
    alignItems: "center",
    justifyContent: "center",
    whiteSpace: "nowrap",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    paddingBlock: "0.25rem",
    paddingInline: "0.75rem",
    textAlign: "center",
    verticalAlign: "top",
    fontSize: fontSizes.sm,
    lineHeight: 1.5,
    fontWeight: 500,
    textDecorationLine: "none",
    transitionProperty: "border-color,background-color",
    transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
    transitionDuration: "75ms",
  },
})

type Variant = "primary" | "danger" | "gradient" | "nostyle" | undefined
type Size = "normal" | "small" | "large"

function getVariantStyles(
  variant: Exclude<Variant, "nostyle">,
  isHovered: boolean,
  isPressed: boolean,
  isDisabled: boolean,
): stylex.StyleXStyles {
  switch (variant) {
    case undefined: {
      if (isDisabled) {
        return styles.normalDisabled
      }
      if (isPressed) {
        return styles.normalPressed
      }
      if (isHovered) {
        return styles.normalHovered
      }
      return styles.normal
    }
    case "primary": {
      if (isDisabled) {
        return styles.primaryDisabled
      }
      if (isPressed) {
        return styles.primaryPressed
      }
      if (isHovered) {
        return styles.primaryHovered
      }
      return styles.primary
    }
    case "danger": {
      if (isDisabled) {
        return styles.dangerDisabled
      }
      if (isHovered) {
        return styles.dangerHovered
      }
      if (isPressed) {
        return styles.dangerPressed
      }
      return styles.danger
    }
    case "gradient":
      return styles.gradient
    default:
      assertNever(variant)
  }
}

function getSizeStyles(size: Size): stylex.StyleXStyles {
  switch (size) {
    case "normal":
      return null
    case "small":
      return styles.sizeSmall
    case "large":
      return styles.sizeLarge
    default:
      assertNever(size)
  }
}

function getBaseStyles(
  size: Size,
  isFocusVisible: boolean,
): stylex.StyleXStyles {
  return [styles.base, focusVisibleStyles(isFocusVisible), getSizeStyles(size)]
}

function getButtonStyles({
  variant,
  size,
  isFocusVisible,
  isHovered,
  isPressed,
  isDisabled,
}: {
  variant: Variant
  size: Size
  isFocusVisible: boolean
  isHovered: boolean
  isPressed: boolean
  isDisabled: boolean
}): stylex.StyleXStyles {
  if (variant === "nostyle") {
    return null
  }
  return [
    getBaseStyles(size, isFocusVisible),
    getVariantStyles(variant, isHovered, isPressed, isDisabled),
  ]
}

function LinkButton({
  disabled,
  to,
  variant,
  size,
  xstyle,
  children,
  active,
  ...props
}: {
  disabled: boolean | undefined
  to: string | LocationDescriptor<unknown>
  variant: Variant
  size: Size
  active: boolean
  xstyle: stylex.StyleXStyles | undefined
  children: React.ReactNode
  style?: React.CSSProperties | undefined
}) {
  // We don't want focus rings to appear on non-keyboard devices like iOS, so
  // we have to do some JS land stuff
  const { isFocusVisible } = useFocusVisible()
  const linkRef = useRef<HTMLAnchorElement>(null)
  const { buttonProps: buttonLinkProps, isPressed: isLinkPressed } = useButton(
    {
      isDisabled: disabled,
    },
    linkRef,
  )
  const { hoverProps, isHovered: isLinkHovered } = useHover({
    isDisabled: disabled,
  })

  return (
    <Link
      {...props}
      {...buttonLinkProps}
      {...hoverProps}
      to={to}
      ref={linkRef}
      {...stylex.props(
        getButtonStyles({
          variant,
          size,
          isFocusVisible,
          isHovered: isLinkHovered,
          isPressed: isLinkPressed || active,
          isDisabled: disabled ?? false,
        }),
        xstyle,
      )}
    >
      {children}
    </Link>
  )
}

export const Button = forwardRef(
  (
    {
      loading,
      xstyle,
      size = "normal",
      children,
      variant,
      active: isActive = false,
      disabled,
      type,
      ...props
    }: {
      size?: "small" | "normal" | "large"
      style?: React.CSSProperties
      xstyle?: stylex.StyleXStyles
      "aria-label"?: string
      active?: boolean
      children: React.ReactNode
      variant?: Variant
      type?: "submit" | "reset" | "button" | undefined
      loading?: boolean
      disabled?: boolean
    } & (
      | {
          onClick?: undefined
          to: string | LocationDescriptor<unknown>
        }
      | {
          onClick?: (e: PressEvent) => void
          onKeyDown?: ((e: React.KeyboardEvent) => void) | undefined
          onPressStart?: (e: PressEvent) => void
          to?: undefined
        }
    ),
    ref: ForwardedRef<HTMLButtonElement>,
  ) => {
    if (props.to != null) {
      return (
        <LinkButton
          {...props}
          disabled={disabled}
          to={props.to}
          variant={variant}
          active={isActive}
          size={size}
          xstyle={xstyle}
          children={children}
        />
      )
    }

    return (
      <AriaButton
        ref={ref}
        aria-label={props["aria-label"]}
        onKeyDown={props.onKeyDown}
        onPressStart={props.onPressStart}
        style={props.style}
        onPress={props.onClick}
        isDisabled={loading || disabled}
        type={type ?? "button"}
        className={(p) =>
          stylex.props(
            getButtonStyles({
              variant,
              size,
              isFocusVisible: p.isFocusVisible,
              isHovered: p.isHovered,
              isPressed: p.isPressed || isActive,
              isDisabled: p.isDisabled,
            }),
            xstyle,
          ).className ?? ""
        }
      >
        {children}
      </AriaButton>
    )
  },
)
