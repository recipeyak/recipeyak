import * as stylex from "@stylexjs/stylex"
import { omit } from "lodash-es"
import { Root } from "mdast"
import { findAndReplace } from "mdast-util-find-and-replace"
import React from "react"
import ReactMarkdown from "react-markdown"
import { Link } from "react-router-dom"
import remarkBreaks from "remark-breaks"
import remarkGfm from "remark-gfm"
import smartypants from "remark-smartypants"

import { bakingStyles } from "@/components/bakingStyles"
import * as settings from "@/settings"
import { normalizeUnitsFracs } from "@/text"
import { colors } from "@/tokens.stylex"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  link: {
    textDecorationLine: { default: "underline", ":hover": "none" },
  },
  raisedLink: {
    position: "relative",
    zIndex: 2,
  },
  list: {
    marginBottom: "0.5rem",
    listStylePosition: "inside",
    listStyleType: "disc",
  },
  renderOlList: {
    marginBottom: "0.5rem",
    listStylePosition: "inside",
    listStyleType: "decimal",
  },
  item: {
    marginBottom: { default: "0.25rem", ":last-child": 0 },
  },
  text: {
    marginBottom: { default: "0.5rem", ":last-child": 0 },
  },
  blockquote: {
    marginBottom: "0.5rem",
    borderTopWidth: 0,
    borderBottomWidth: 0,
    borderLeftWidth: "3px",
    borderRightWidth: 0,
    borderStyle: "solid",
    borderLeftColor: colors.border,
    paddingLeft: "0.5rem",
  },
  root: {
    cursor: "auto",
    userSelect: "text",
    wordBreak: "break-word",
  },
  inline: {
    display: "inline",
  },
})

const ALLOWED_MARKDOWN_TYPES = [
  "text",
  "s",
  "br",
  "blockquote",
  "p",
  "strong",
  "em",
  "li",
  "a",
  "ol",
  "ul",
  // allow our baking soda, baking powder replacer thing to work
  "span",
]

// Want to support all the styling related tags, but not ones that result in
// layout changing
const ALLOWED_INLINE_MARKDOWN_TYPES = ["text", "a", "em", "strong", "s"]

type AnchorProps = React.DetailedHTMLProps<
  React.AnchorHTMLAttributes<HTMLAnchorElement>,
  HTMLAnchorElement
>

function MarkdownLink({
  href,
  raised = false,
  ...props
}: AnchorProps & { raised?: boolean }) {
  const linkStyles = [styles.link, raised && styles.raisedLink]
  if (href?.startsWith(settings.DOMAIN)) {
    // If someone has pasted a raw RecipeYak link, simplify it, otherwise use
    // the actual children which is the `name` in markdown, i.e., [name](url)
    const to = new URL(href).pathname
    const isRecipeYakRecipeLink = props.children === href
    const children = isRecipeYakRecipeLink ? to.substring(1) : props.children
    return (
      <Link
        // oxlint-disable-next-line typescript/consistent-type-assertions
        {...(omit(props, "node") as Omit<
          typeof props,
          "ref" | "onFocus" | "onBlur"
        >)}
        to={to}
        children={children}
        {...stylex.props(linkStyles)}
      />
    )
  }
  return (
    <a {...omit(props, "node")} href={href} {...stylex.props(linkStyles)} />
  )
}

function renderA(props: AnchorProps) {
  return <MarkdownLink {...props} />
}

function renderRaisedA(props: AnchorProps) {
  return <MarkdownLink {...props} raised />
}

function renderUl({
  children,
  ...props
}: React.DetailedHTMLProps<
  React.HTMLAttributes<HTMLUListElement>,
  HTMLUListElement
>) {
  return (
    // avoid serializing react markdown node prop that gets passed down
    // aka avoid [object Object] in the DOM
    <ul {...omit(props, "node")} {...stylex.props(styles.list)}>
      {children}
    </ul>
  )
}

function renderOl({
  children,
  ...props
}: React.DetailedHTMLProps<
  React.HTMLAttributes<HTMLOListElement>,
  HTMLOListElement
>) {
  return (
    <ol {...omit(props, "node")} {...stylex.props(styles.renderOlList)}>
      {children}
    </ol>
  )
}

function renderLi({
  children,
  ...props
}: React.DetailedHTMLProps<
  React.HTMLAttributes<HTMLLIElement>,
  HTMLLIElement
>) {
  return (
    <li {...omit(props, "node")} {...stylex.props(styles.item)}>
      {children}
    </li>
  )
}

function renderP({
  children,
  ...props
}: React.DetailedHTMLProps<
  React.HTMLAttributes<HTMLParagraphElement>,
  HTMLParagraphElement
>) {
  return (
    // oxlint-disable-next-line react/forbid-elements
    <p {...omit(props, "node")} {...stylex.props(styles.text)}>
      {children}
    </p>
  )
}

function renderBlockQuote({
  children,
  ...props
}: React.DetailedHTMLProps<
  React.HTMLAttributes<HTMLQuoteElement>,
  HTMLQuoteElement
>) {
  return (
    <blockquote {...omit(props, "node")} {...stylex.props(styles.blockquote)}>
      {children}
    </blockquote>
  )
}

// setup a lot of renderers so we can style the individual tags
const renderers = {
  a: renderA,
  ul: renderUl,
  ol: renderOl,
  li: renderLi,
  p: renderP,
  blockquote: renderBlockQuote,
}

const raisedLinkRenderers = { ...renderers, a: renderRaisedA }

function remarkHighlightBakingSodaAndPowder() {
  return (tree: Root): undefined => {
    findAndReplace(tree, [
      /(baking soda|baking powder)/gi,
      (value: string) => {
        // Took me a while to figure out how to inject a <span> into the markdown
        // Spelunking through the various packages lead me to:
        // https://github.com/rhysd/remark-emoji/blob/e4b9918ede15cddd6316f410cc53b83ed9afe549/index.js#L22-L37
        //
        // We need to dupe the value otherwise it doesn't typecheck, runtime seems fine
        const { className } = stylex.props(
          value === "baking soda" ? bakingStyles.soda : bakingStyles.powder,
        )
        return {
          type: "text",
          value,
          data: {
            hName: "span",
            hProperties: {
              class: className,
            },
            hChildren: [{ type: "text", value }],
          },
        }
      },
    ])
  }
}

function MarkdownInner({
  children: text,
  inline,
  raisedLinks,
  xstyle,
}: {
  children: string
  inline?: boolean
  raisedLinks?: boolean
  xstyle?: XStyle
}) {
  const allowedElements = inline
    ? ALLOWED_INLINE_MARKDOWN_TYPES
    : ALLOWED_MARKDOWN_TYPES
  const markdown = (
    <ReactMarkdown
      allowedElements={allowedElements}
      remarkPlugins={[
        // enable auto-linking of urls & other github flavored markdown features
        remarkGfm,
        // make new lines behave like github comments
        //
        //   Mars is
        //   the fourth planet
        //
        // becomes:
        //
        //   <p>Mars is<br>
        //   the fourth planet</p>
        //
        // instead of without the plugin:
        //
        //   <p>Mars is
        //   the fourth planet</p>
        //
        remarkBreaks,
        // auto convert -- to em dash and similar
        smartypants,
        remarkHighlightBakingSodaAndPowder,
      ]}
      children={normalizeUnitsFracs(text)}
      components={raisedLinks ? raisedLinkRenderers : renderers}
      unwrapDisallowed
    />
  )
  return (
    <div
      children={markdown}
      {...stylex.props(styles.root, inline && styles.inline, xstyle)}
    />
  )
}

// Parsing markdown is expensive with the library we're using, it shows up on
// the profile with each ingredient (a very small string), taking a couple ms to
// render
export const Markdown = React.memo(MarkdownInner)
