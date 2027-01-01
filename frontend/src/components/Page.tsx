import * as stylex from "@stylexjs/stylex"
import React, { useEffect, useRef, useState } from "react"
import { Link } from "react-router-dom"

import { CommandPalette } from "@/components/CommandPalette"
import { ErrorBoundary } from "@/components/ErrorBoundary"
import { Footer } from "@/components/Footer"
import { Helmet } from "@/components/Helmet"
import { Navbar } from "@/components/Nav"
import { SearchPalette } from "@/components/SearchPalette"
import { pathHome } from "@/paths"
import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  authBackground: {
    backgroundColor: colors.primary,
  },
  navbar: {
    order: { default: 4, [breakpoints.sm]: 1 },
  },
  container: {
    order: 2,
    width: "100%",
    paddingInline: "0.75rem",
    paddingBottom: "0.75rem",
    paddingTop: 0,
    color: { default: null, [breakpoints.print]: "black" },
  },
  footer: {
    order: 3,
  },
  root: {
    marginInline: "auto",
    display: "flex",
    minWidth: "min(400px,100% - 2rem)",
    maxWidth: "min(400px,100% - 2rem)",
    flexDirection: "column",
  },
  link: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    paddingInline: 0,
    paddingBottom: "0.75rem",
    fontSize: "2rem",
    fontWeight: 400,
    color: "white",
    textDecorationLine: "none",
  },
  text: {
    fontWeight: 500,
  },
})

const ContainerBase = ({
  children,
  includeSearch = true,
}: {
  children: React.ReactNode
  includeSearch?: boolean
}) => {
  const [showRecipeSearch, setShowRecipeSearch] = useState(false)
  const triggerRef = useRef<HTMLButtonElement>(null)
  const [query, setQuery] = useState("")
  const [selectedIndex, setSelectedIndex] = useState(0)
  // TODO(sbdchd): we should figure out a better way to handle the Palettes since
  // they're kind of global
  return (
    <>
      <CommandPalette
        onShowSearchPalette={() => {
          setShowRecipeSearch(true)
        }}
      />

      {showRecipeSearch && (
        // TODO(sbdchd): cmd+k should open the command palette when in the
        // search palette
        <SearchPalette
          selectedIndex={selectedIndex}
          triggerRef={triggerRef}
          query={query}
          setSelectedIndex={setSelectedIndex}
          setQuery={(query) => {
            setQuery(query)
            // If we start searching after we already selected a
            // suggestion, we should reset back to the initial state aka 0
            if (selectedIndex !== 0) {
              setSelectedIndex(0)
            }
          }}
          onClose={() => {
            setQuery("")
            setSelectedIndex(0)
            setShowRecipeSearch(false)
          }}
        />
      )}
      <ErrorBoundary>{children}</ErrorBoundary>
      <Navbar
        xstyle={styles.navbar}
        includeSearch={includeSearch}
        triggerRef={triggerRef}
        setShowRecipeSearch={setShowRecipeSearch}
      />
    </>
  )
}

const Container = ({ children }: { children: React.ReactNode }) => (
  <>
    <div {...stylex.props(styles.container)}>
      <ErrorBoundary>{children}</ErrorBoundary>
    </div>
    <Footer xstyle={styles.footer} />
  </>
)

export function NavPage({
  children,
  includeSearch = true,
  noContainer,
  title,
}: {
  children: React.ReactNode
  includeSearch?: boolean
  noContainer?: boolean
  title: string
}) {
  if (noContainer) {
    return (
      <ContainerBase includeSearch={includeSearch}>
        <Helmet title={title} />
        {children}
      </ContainerBase>
    )
  }
  return (
    <ContainerBase includeSearch={includeSearch}>
      <Helmet title={title} />
      <Container>{children}</Container>
    </ContainerBase>
  )
}

export function AuthPage(props: { children: React.ReactNode; title: string }) {
  useEffect(() => {
    const classNames =
      stylex.props(styles.authBackground).className?.split(" ") ?? []
    document.documentElement.classList.add(...classNames)

    return () => {
      document.documentElement.classList.remove(...classNames)
    }
  }, [])

  return (
    <div
      // 2 rem is roughly the padding we want on the side of the panel
      {...stylex.props(styles.root)}
    >
      <Helmet title={props.title} />
      <Link to={pathHome({})} {...stylex.props(styles.link)}>
        <span {...stylex.props(styles.text)}>Recipe Yak</span>
      </Link>
      {props.children}
    </div>
  )
}
