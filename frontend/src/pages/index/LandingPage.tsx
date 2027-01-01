import * as stylex from "@stylexjs/stylex"
import React from "react"
import { Link } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { ErrorBoundary } from "@/components/ErrorBoundary"
import { Footer } from "@/components/Footer"
import { NavLink } from "@/components/NavLink"
import { pathHome, pathLogin, pathRecipeAdd, pathSignup } from "@/paths"
import addRecipeImg from "@/static/images/pages/add-recipe.png"
import copyShoppingList from "@/static/images/pages/copy-shopping-list.png"
import landingImg from "@/static/images/pages/schedule.png"
import searchImg from "@/static/images/pages/search.png"
import shopImg from "@/static/images/pages/shop.png"
import teamImg from "@/static/images/pages/team.png"
import { breakpoints, colors } from "@/tokens.stylex"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  root: {
    position: "relative",
    marginInline: "auto",
    marginBlock: 0,
    maxWidth: "1024px",
  },
  featuresContainerRoot: {
    backgroundColor: colors.primary,
    padding: "1rem",
    color: "white",
  },
  subtitle: {
    fontSize: { default: "3rem", [breakpoints.md]: "4.5rem" },
    fontWeight: 700,
    textAlign: { default: null, [breakpoints.md]: "left" },
  },
  list: {
    display: "grid",
    gap: "1rem",
  },
  item: {
    display: "flex",
    gap: "2rem",
    fontSize: "2rem",
  },
  text: {
    alignSelf: "center",
    width: { default: null, [breakpoints.md]: "50%" },
  },
  image: {
    boxShadow:
      "0 1px 3px 0 rgba(0, 0, 0, 0.1), 0 1px 2px -1px rgba(0, 0, 0, 0.1)",
  },
  oddFeature: {
    flexWrap: { default: "wrap-reverse", [breakpoints.md]: "nowrap" },
  },
  evenFeature: {
    flexWrap: { default: "wrap", [breakpoints.md]: "nowrap" },
  },
  howItWorksContainerRoot: {
    paddingInline: "1rem",
    paddingTop: "1rem",
  },
  homeContainer: {
    display: "grid",
  },
  howItWorksContainerList: {
    display: "grid",
    gap: "2rem",
  },
  container: {
    width: { default: null, [breakpoints.md]: "50%" },
  },
  link: {
    textDecorationLine: "underline",
  },
  nav: {
    display: { default: "flex", [breakpoints.print]: "none" },
    height: "3.5rem",
    flexShrink: 0,
    justifyContent: "space-between",
    gap: "0.25rem",
    paddingBottom: "0.25rem",
    paddingLeft: "0.25rem",
    paddingRight: "0.5rem",
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "flex-start",
  },
  landingPageText: {
    fontSize: "1.5rem",
    lineHeight: "2rem",
  },
  landingPageRow: {
    display: "flex",
    justifySelf: "end",
  },
  landingPageHomeContainer: {
    display: "grid",
    gap: "1rem",
    paddingInline: "1rem",
    paddingBottom: "1rem",
  },
  section: {
    marginBottom: "0.5rem",
    display: "flex",
    justifyContent: "center",
  },
  title: {
    maxWidth: "900px",
    textAlign: "center",
    fontSize: "4rem",
    lineHeight: "4rem",
  },
  button: {
    justifySelf: "center",
  },
  landingPageSection: {
    backgroundImage: `linear-gradient(to bottom, ${colors.background} 50%, ${colors.primary} 50%)`,
    paddingInline: "1rem",
    paddingTop: "1rem",
  },
  landingPageButton: {
    marginBottom: "0.5rem",
    marginTop: "1rem",
    justifySelf: "center",
  },
})

const isOdd = (i: number) => i % 2 !== 0

function HomeContainer({
  children,
  xstyle,
}: {
  children: React.ReactNode
  xstyle?: XStyle
}) {
  return <div {...stylex.props(styles.root, xstyle)} children={children} />
}

function FeaturesContainer({ children }: { children: JSX.Element[] }) {
  return (
    // oxlint-disable-next-line react/forbid-elements
    <section {...stylex.props(styles.featuresContainerRoot)}>
      <HomeContainer>
        <h2 {...stylex.props(styles.subtitle)}>Features</h2>
        <ul {...stylex.props(styles.list)}>{children}</ul>
      </HomeContainer>
    </section>
  )
}

interface IFeatureProps {
  readonly text: string
  readonly imageURL: string
  readonly index: number
}

function FeatureGrid({
  children,
  xstyle,
}: {
  children: React.ReactNode
  xstyle: XStyle
}) {
  return <li {...stylex.props(styles.item, xstyle)} children={children} />
}

function Feature({ text, imageURL, index }: IFeatureProps) {
  // oxlint-disable-next-line react/forbid-elements
  const description = <p {...stylex.props(styles.text)}>{text}</p>
  const image = (
    <div {...stylex.props(styles.text)}>
      <img {...stylex.props(styles.image)} src={imageURL} alt="" />
    </div>
  )

  const [first, second] = isOdd(index)
    ? [image, description]
    : [description, image]
  return (
    <FeatureGrid
      key={text}
      xstyle={isOdd(index) ? styles.oddFeature : styles.evenFeature}
    >
      {first}
      {second}
    </FeatureGrid>
  )
}

interface IHowItWorksContainerProps {
  readonly children: React.ReactNode
}
function HowItWorksContainer({ children }: IHowItWorksContainerProps) {
  return (
    // oxlint-disable-next-line react/forbid-elements
    <section {...stylex.props(styles.howItWorksContainerRoot)}>
      <HomeContainer xstyle={styles.homeContainer}>
        <h2 {...stylex.props(styles.subtitle)}>How it works</h2>
        <ol {...stylex.props(styles.howItWorksContainerList)}>{children}</ol>
      </HomeContainer>
    </section>
  )
}
interface IHowToProps {
  readonly content: React.ReactNode
  readonly imageURL: string
  readonly index: number
}

function HowTo({ content, index, imageURL }: IHowToProps) {
  return (
    <FeatureGrid key={imageURL} xstyle={styles.evenFeature}>
      {/* oxlint-disable-next-line react/forbid-elements */}
      <p {...stylex.props(styles.text)}>
        {/* oxlint-disable-next-line react/forbid-elements */}
        <b>
          {index + 1}
          {". "}
        </b>
        {content}
      </p>
      <div {...stylex.props(styles.container)}>
        <img {...stylex.props(styles.image)} src={imageURL} alt="" />
      </div>
    </FeatureGrid>
  )
}

const features = [
  {
    text: "Full text recipe search. Easily find recipes by ingredient, author, and name.",
    imgURL: searchImg,
  },
  {
    text: "Collaborate using Recipe Yak Teams to create a shared recipe schedule and shopping list.",
    imgURL: teamImg,
  },
  {
    text: "Automatically generate a condensed shopping list when selecting days to shop.",
    imgURL: copyShoppingList,
  },
]

const howToSteps = [
  {
    text: (
      <span>
        After logging in, add your recipes via the{" "}
        <Link {...stylex.props(styles.link)} to={pathRecipeAdd({})}>
          add recipe
        </Link>{" "}
        form.
      </span>
    ),
    imgURL: addRecipeImg,
  },
  {
    text: (
      <span>
        Navigate to the schedule page and add drag recipes onto your calendar.
      </span>
    ),
    imgURL: landingImg,
  },
  {
    text: (
      <span>
        Navigate to the shopping list and adjust the days you are shopping for.
      </span>
    ),
    imgURL: shopImg,
  },
  {
    text: (
      <span>
        Copy the automatically generated shopping list with one click.
      </span>
    ),
    imgURL: copyShoppingList,
  },
]

export const LandingPage = () => {
  return (
    <>
      <nav {...stylex.props(styles.nav)}>
        <div {...stylex.props(styles.row)}>
          <NavLink to={pathHome({})}>
            <span {...stylex.props(styles.landingPageText)}>Recipe Yak</span>
          </NavLink>
        </div>
        <div {...stylex.props(styles.landingPageRow)}>
          <NavLink to={pathLogin({})}>Login</NavLink>
          <NavLink to={pathSignup({})}>Signup</NavLink>
        </div>
      </nav>
      <ErrorBoundary>
        <HomeContainer xstyle={styles.landingPageHomeContainer}>
          {/* oxlint-disable-next-line react/forbid-elements */}
          <section {...stylex.props(styles.section)}>
            <h1 {...stylex.props(styles.title)}>
              A place to store, share, and create recipes
            </h1>
          </section>
          <Button
            to={pathSignup({})}
            variant="primary"
            size="large"
            xstyle={styles.button}
          >
            Create Account
          </Button>
        </HomeContainer>

        {/* oxlint-disable-next-line react/forbid-elements */}
        <section {...stylex.props(styles.landingPageSection)}>
          <HomeContainer>
            <img {...stylex.props(styles.image)} src={landingImg} alt="" />
          </HomeContainer>
        </section>
        <FeaturesContainer>
          {features.map(({ text, imgURL }, i) => (
            <Feature key={imgURL} text={text} imageURL={imgURL} index={i} />
          ))}
        </FeaturesContainer>
        <HowItWorksContainer>
          {howToSteps.map(({ text, imgURL }, i) => (
            <HowTo key={imgURL} content={text} imageURL={imgURL} index={i} />
          ))}

          <Button
            to={pathSignup({})}
            variant="primary"
            size="large"
            xstyle={styles.landingPageButton}
          >
            Create Account
          </Button>
        </HowItWorksContainer>
        <Footer />
      </ErrorBoundary>
    </>
  )
}
