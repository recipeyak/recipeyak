import * as stylex from "@stylexjs/stylex"
import orderBy from "lodash-es/orderBy"
import groupBy from "lodash/groupBy"
import { Smile } from "lucide-react"
import { useState } from "react"
import { Dialog, DialogTrigger, Popover } from "react-aria-components"

import { Button } from "@/components/Buttons"
import { findReaction } from "@/pages/recipe-detail/reactionUtils"
import { PickVariant } from "@/queries/useQueryUtilTypes"
import { RecipeFetchResponse as Recipe } from "@/queries/useRecipeFetch"
import { breakpoints, colors } from "@/tokens.stylex"
import { useUserId } from "@/useUserId"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  button: {
    display: "inline-block",
    cursor: "pointer",
    borderRadius: "12px",
    borderStyle: "none",
    backgroundColor: colors.backgroundCard,
    padding: 0,
    lineHeight: 0,
    color: colors.text,
  },
  smile: {
    color: colors.text,
  },
  dialog: {
    display: "flex",
    gap: "0.25rem",
    borderRadius: "3px",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
    boxShadow:
      "0 1px 3px 0 rgba(0, 0, 0, 0.1), 0 1px 2px -1px rgba(0, 0, 0, 0.1)",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  reactionPopoverButton: {
    height: "32px",
    width: "32px",
    cursor: "pointer",
    borderRadius: "3px",
    borderStyle: "none",
    padding: "4px",
    textAlign: "center",
    fontSize: "16px",
  },
  pickerSelected: {
    backgroundColor: "hsla(0,0%,0%,0.04)",
  },
  pickerUnselected: {
    backgroundColor: colors.backgroundCard,
  },
  root: {
    display: { default: "flex", [breakpoints.print]: "none" },
    alignItems: "center",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    color: colors.textMuted,
  },
  row: {
    marginRight: "0.5rem",
    display: "inline-flex",
    borderRadius: "15px",
    backgroundColor: colors.backgroundCard,
    paddingLeft: "0.3rem",
    paddingRight: "0.5rem",
    paddingBlock: 0,
    textAlign: "center",
    color: colors.textMuted,
  },
  reacted: {
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
  },
  notReacted: {
    margin: "1px",
  },
  notReadonly: {
    cursor: "pointer",
  },
  reactionEmoji: {
    display: "flex",
    height: "24px",
    width: "24px",
    alignItems: "center",
    justifyContent: "center",
  },
  reactionCount: {
    marginLeft: "0.2rem",
    display: "flex",
    height: "24px",
    alignItems: "center",
  },
})

type Reaction = PickVariant<
  Recipe["timelineItems"][number],
  "note"
>["reactions"][number]

const REACTION_EMOJIS = ["❤️", "😆", "🤮"] as const

export type ReactionType = (typeof REACTION_EMOJIS)[number]

function reactionTypeToName(x: ReactionType): string {
  return {
    "❤️": "heart",
    "😆": "laughter",
    "🤮": "vomit",
  }[x]
}

function reactionTitle(reactions: Reaction[]): string {
  if (reactions.length === 0) {
    return ""
  }
  if (reactions.length === 1) {
    const reaction = reactions[0]
    return `${reaction.user.name} reacted with ${reactionTypeToName(
      reaction.type,
    )}`
  }

  const names = reactions.map((x) => x.user.name)

  return (
    names.slice(0, names.length - 1).join(", ") +
    " and " +
    names[names.length - 1] +
    ` reacted with ${reactionTypeToName(reactions[0].type)}`
  )
}

export function ReactionPopover(props: {
  onPick: (_: ReactionType) => void
  reactions: readonly Reaction[]
  xstyle?: XStyle
}) {
  const [isOpen, setIsOpen] = useState(false)
  const userId = useUserId()
  return (
    <DialogTrigger isOpen={isOpen} onOpenChange={setIsOpen}>
      <Button
        variant="nostyle"
        aria-label="open reactions"
        xstyle={[styles.button, props.xstyle]}
      >
        <Smile {...stylex.props(styles.smile)} size={14} />
      </Button>
      <Popover placement="top">
        <Dialog aria-label="reactions" {...stylex.props(styles.dialog)}>
          {REACTION_EMOJIS.map((emoji) => (
            <Button
              key={emoji}
              variant="nostyle"
              aria-label={reactionTypeToName(emoji)}
              onClick={() => {
                props.onPick(emoji)
                setIsOpen(false)
              }}
              xstyle={[
                styles.reactionPopoverButton,
                findReaction(props.reactions, emoji, userId ?? 0) != null
                  ? styles.pickerSelected
                  : styles.pickerUnselected,
              ]}
            >
              {emoji}
            </Button>
          ))}
        </Dialog>
      </Popover>
    </DialogTrigger>
  )
}

export function ReactionsFooter(props: {
  reactions: readonly Reaction[]
  onClick: (_: ReactionType) => void
  onPick: (_: ReactionType) => void
  userId: number | null
  readonly?: boolean
}) {
  const reactionsGroup = groupBy(props.reactions, (x) => x.type)
  const groupedReactions: { emoji: ReactionType; reactions: Reaction[] }[] =
    orderBy(
      // oxlint-disable-next-line typescript/consistent-type-assertions
      (Object.entries(reactionsGroup) as [ReactionType, Reaction[]][]).map(
        ([emoji, reactions]) => ({ emoji, reactions }),
      ),
      (x) => orderBy(x.reactions, (reaction) => reaction.created)[0],
    )
  return (
    <div {...stylex.props(styles.root)}>
      {groupedReactions.map(({ emoji, reactions }) => (
        <div
          key={emoji}
          title={reactionTitle(reactions)}
          onClick={() => {
            if (props.readonly) {
              return
            }
            props.onClick(emoji)
          }}
          {...stylex.props(
            styles.row,
            reactions.find((reaction) => reaction.user.id === props.userId) !=
              null
              ? styles.reacted
              : styles.notReacted,
            !props.readonly && styles.notReadonly,
          )}
        >
          <div {...stylex.props(styles.reactionEmoji)}>{emoji}</div>
          <div {...stylex.props(styles.reactionCount)}>{reactions.length}</div>
        </div>
      ))}
      {!props.readonly && groupedReactions.length > 0 && (
        <ReactionPopover onPick={props.onPick} reactions={props.reactions} />
      )}
    </div>
  )
}
