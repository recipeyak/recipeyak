import * as stylex from "@stylexjs/stylex"
import orderBy from "lodash-es/orderBy"
import React, { useEffect, useState } from "react"
import { DialogTrigger } from "react-aria-components"
import { Link, useLocation } from "react-router-dom"

import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { Markdown } from "@/components/Markdown"
import { Modal } from "@/components/Modal"
import { Textarea } from "@/components/Textarea"
import { FilePreview } from "@/pages/recipe-detail/FilePreview"
import { FileUploader } from "@/pages/recipe-detail/FileUploader"
import { NoteCreateForm } from "@/pages/recipe-detail/NoteCreateForm"
import { NoteTimeStamp } from "@/pages/recipe-detail/NoteTimestamp"
import {
  ReactionPopover,
  ReactionsFooter,
} from "@/pages/recipe-detail/Reactions"
import { findReaction } from "@/pages/recipe-detail/reactionUtils"
import { SectionTitle } from "@/pages/recipe-detail/RecipeHelpers"
import { UploadContainer } from "@/pages/recipe-detail/UploadContainer"
import { useFileUpload } from "@/pages/recipe-detail/useFileUpload"
import { pathProfileById } from "@/paths"
import { useNoteDelete } from "@/queries/useNoteDelete"
import { useNoteUpdate } from "@/queries/useNoteUpdate"
import { PickVariant } from "@/queries/useQueryUtilTypes"
import { useReactionCreate } from "@/queries/useReactionCreate"
import { useReactionDelete } from "@/queries/useReactionDelete"
import { RecipeFetchResponse as Recipe } from "@/queries/useRecipeFetch"
import { breakpoints, colors, fontSizes, palette } from "@/tokens.stylex"
import { useUserId } from "@/useUserId"

const highlightFade = stylex.keyframes({
  "0%": { backgroundColor: palette.noteHighlight },
  "100%": { backgroundColor: "rgba(0, 0, 0, 0)" },
})

const styles = stylex.create({
  sharedNote: {
    animationName: highlightFade,
    animationDuration: "1s",
    animationTimingFunction: "ease-out",
  },
  root: {
    display: "flex",
    flexWrap: "wrap",
    gap: "0.25rem",
  },
  noteEntry: {
    display: "flex",
    alignItems: "flex-start",
    gap: "0.5rem",
  },
  noteContent: {
    width: "100%",
  },
  noteHeader: {
    display: "flex",
    alignItems: "center",
  },
  link: {
    fontWeight: 700,
  },
  timestampLink: {
    marginLeft: "0.5rem",
  },
  reactionPopover: {
    marginLeft: "auto",
    display: { default: null, [breakpoints.print]: "none" },
  },
  editLink: {
    marginLeft: "0.5rem",
    cursor: "pointer",
    fontSize: fontSizes.sm,
    color: colors.textMuted,
    display: { default: null, [breakpoints.print]: "none" },
  },
  noteBody: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  editFooter: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  dialogContent: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
  editActions: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "0.75rem",
  },
  eventContent: {
    display: "flex",
    flexDirection: "column",
  },
  divider: {
    backgroundColor: colors.border,
    display: { default: null, [breakpoints.print]: "none" },
  },
  sectionTitle: {
    display: { default: "none", [breakpoints.print]: "block" },
  },
  noteCreateForm: {
    paddingBottom: "1rem",
    display: { default: null, [breakpoints.print]: "none" },
  },
  note: {
    marginBottom: "0.5rem",
  },
})

type RecipeTimelineItem = Recipe["timelineItems"][number]

type Note = PickVariant<RecipeTimelineItem, "note">
type Upload = Note["attachments"][number]

function SharedEntry({
  id,
  children,
  xstyle,
}: {
  readonly id: string
  readonly children: React.ReactNode
  readonly xstyle?: stylex.StyleXStyles
}) {
  const location = useLocation()
  const isSharedNote = location.hash === `#${id}`
  const ref = React.useRef<HTMLDivElement>(null)

  React.useEffect(() => {
    if (isSharedNote) {
      ref.current?.scrollIntoView()
    }
  }, [isSharedNote])
  return (
    <div
      ref={ref}
      {...stylex.props(isSharedNote && styles.sharedNote, xstyle)}
      id={id}
    >
      {children}
    </div>
  )
}

function Attachments({
  attachments,
  openImage,
}: {
  attachments: Note["attachments"]
  openImage: (_: string) => void
}) {
  if (attachments.length === 0) {
    return null
  }
  return (
    <div {...stylex.props(styles.root)}>
      {attachments.map((attachment) => (
        <FilePreview
          key={attachment.id}
          onClick={() => {
            openImage(attachment.id)
          }}
          contentType={attachment.contentType}
          src={attachment.url}
          backgroundUrl={attachment.backgroundUrl}
        />
      ))}
    </div>
  )
}

interface INoteProps {
  readonly note: Note
  readonly recipeId: number
  readonly xstyle?: stylex.StyleXStyles
  readonly readonly?: boolean
  readonly openImage: (id: string) => void
}
export function Note({
  note,
  recipeId,
  xstyle,
  openImage,
  readonly,
}: INoteProps) {
  const [draftText, setNewText] = useState(note.text)
  useEffect(() => {
    setNewText(note.text)
  }, [note.text])
  const [isEditing, setIsEditing] = useState(false)
  const [uploads, setUploads] = useState<readonly UploadSuccess[]>(
    note.attachments.map((x) => ({ ...x, localId: x.id })),
  )
  const deleteNote = useNoteDelete()
  const updateNote = useNoteUpdate()

  const addUploads = (upload: UploadSuccess) => {
    setUploads((s) => [upload, ...s])
  }
  const removeUploads = (localIds: string[]) => {
    setUploads((s) => {
      return s.filter((u) => u.localId == null || !localIds.includes(u.localId))
    })
  }
  const resetUploads = () => {
    setUploads([])
  }

  const userId = useUserId()

  const noteHtmlId = `note-${note.id}`

  const { addFiles, removeFile, files, hasUnsavedImages, reset } =
    useFileUpload(addUploads, removeUploads, uploads, resetUploads, recipeId)

  const createReaction = useReactionCreate()
  const deleteReaction = useReactionDelete()

  return (
    <SharedEntry xstyle={[styles.noteEntry, xstyle]} id={noteHtmlId}>
      <Avatar avatarURL={note.created_by.avatar_url} />
      <div {...stylex.props(styles.noteContent)}>
        <div {...stylex.props(styles.noteHeader)}>
          <Link
            {...stylex.props(styles.link)}
            to={pathProfileById({ userId: note.created_by.id.toString() })}
          >
            {note.created_by.name}
          </Link>{" "}
          <a href={`#${noteHtmlId}`} {...stylex.props(styles.timestampLink)}>
            <NoteTimeStamp created={note.created} />
          </a>
          {!readonly && (
            <>
              <ReactionPopover
                xstyle={styles.reactionPopover}
                onPick={(emoji) => {
                  const existingReaction = findReaction(
                    note.reactions,
                    emoji,
                    userId ?? 0,
                  )
                  if (existingReaction != null) {
                    // remove reaction
                    deleteReaction.mutate({
                      recipeId,
                      noteId: note.id,
                      reactionId: existingReaction.id,
                    })
                  } else {
                    createReaction.mutate({
                      recipeId,
                      noteId: note.id,
                      type: emoji,
                    })
                  }
                }}
                reactions={note.reactions}
              />
              {note.created_by.id === userId ? (
                <a
                  {...stylex.props(styles.editLink)}
                  data-testid="edit-note"
                  onClick={() => {
                    setIsEditing(true)
                  }}
                >
                  edit
                </a>
              ) : null}
            </>
          )}
        </div>
        {!isEditing ? (
          <div {...stylex.props(styles.noteBody)}>
            <Markdown>{note.text}</Markdown>
            {(note.attachments.length > 0 ||
              note.reactions.length > 0 ||
              !readonly) && (
              <div {...stylex.props(styles.noteBody)}>
                <Attachments
                  attachments={note.attachments}
                  openImage={openImage}
                />
                <ReactionsFooter
                  readonly={readonly}
                  userId={userId}
                  reactions={note.reactions}
                  onPick={(emoji) => {
                    const existingReaction = findReaction(
                      note.reactions,
                      emoji,
                      userId ?? 0,
                    )
                    if (existingReaction != null) {
                      // remove reaction
                      deleteReaction.mutate({
                        recipeId,
                        noteId: note.id,
                        reactionId: existingReaction.id,
                      })
                    } else {
                      createReaction.mutate({
                        recipeId,
                        noteId: note.id,
                        type: emoji,
                      })
                    }
                  }}
                  onClick={(emoji) => {
                    const existingReaction = findReaction(
                      note.reactions,
                      emoji,
                      userId ?? 0,
                    )
                    if (existingReaction != null) {
                      // remove reaction
                      deleteReaction.mutate({
                        recipeId,
                        noteId: note.id,
                        reactionId: existingReaction.id,
                      })
                    } else {
                      createReaction.mutate({
                        recipeId,
                        noteId: note.id,
                        type: emoji,
                      })
                    }
                  }}
                />
              </div>
            )}
          </div>
        ) : (
          <>
            <UploadContainer addFiles={addFiles}>
              <Textarea
                autoFocus
                bottomFlat
                onKeyDown={(e: React.KeyboardEvent<HTMLTextAreaElement>) => {
                  if (e.key === "Escape") {
                    setIsEditing(false)
                  }
                  if (e.key === "Enter" && e.metaKey) {
                    updateNote.mutate(
                      {
                        recipeId,
                        noteId: note.id,
                        note: draftText,
                        attachmentUploadIds: uploads.map((x) => x.id),
                      },
                      {
                        onSuccess: () => {
                          setIsEditing(false)
                        },
                      },
                    )
                  }
                }}
                minRows={5}
                value={draftText}
                onChange={(e: React.ChangeEvent<HTMLTextAreaElement>) => {
                  setNewText(e.target.value)
                }}
                placeholder="Add a note..."
              />
              {isEditing ? (
                <FileUploader
                  addFiles={addFiles}
                  removeFile={removeFile}
                  files={files}
                />
              ) : (
                <div {...stylex.props(styles.root)}>
                  {note.attachments.map((attachment) => (
                    <a
                      key={attachment.id}
                      target="_blank"
                      rel="noreferrer"
                      href={attachment.url}
                    >
                      <FilePreview
                        contentType={attachment.contentType}
                        src={attachment.url}
                        backgroundUrl={attachment.backgroundUrl}
                      />
                    </a>
                  ))}
                </div>
              )}
            </UploadContainer>

            {isEditing && (
              <div {...stylex.props(styles.editFooter)}>
                <DialogTrigger>
                  <Button
                    variant="danger"
                    size="small"
                    aria-label="delete note"
                  >
                    Delete
                  </Button>
                  <Modal title="Delete Note">
                    <div {...stylex.props(styles.dialogContent)}>
                      <div>Are you sure you want to delete this note?</div>
                      <div {...stylex.props(styles.dialogActions)}>
                        <Button>Cancel</Button>
                        <Button
                          variant="danger"
                          loading={deleteNote.isPending}
                          onClick={() => {
                            deleteNote.mutate({
                              recipeId,
                              noteId: note.id,
                            })
                          }}
                        >
                          Delete Note
                        </Button>
                      </div>
                    </div>
                  </Modal>
                </DialogTrigger>
                <div {...stylex.props(styles.editActions)}>
                  <Button
                    size="small"
                    onClick={() => {
                      setIsEditing(false)
                      reset()
                    }}
                    aria-label="cancel note"
                  >
                    Cancel
                  </Button>
                  <Button
                    variant="primary"
                    size="small"
                    aria-label="save note"
                    onClick={() => {
                      updateNote.mutate(
                        {
                          recipeId,
                          noteId: note.id,
                          note: draftText,
                          attachmentUploadIds: uploads.map((x) => x.id),
                        },
                        {
                          onSuccess: () => {
                            setIsEditing(false)
                          },
                        },
                      )
                    }}
                    loading={updateNote.isPending}
                    disabled={hasUnsavedImages}
                  >
                    Update Note
                  </Button>
                </div>
              </div>
            )}
          </>
        )}
      </div>
    </SharedEntry>
  )
}

function MaybeLink({
  to,
  children,
}: {
  to: string | null
  children: React.ReactNode
}) {
  if (to == null) {
    // oxlint-disable-next-line react/forbid-elements
    return <b>{children}</b>
  }
  return (
    <Link to={to} {...stylex.props(styles.link)}>
      {children}
    </Link>
  )
}

function TimelineEvent({
  event,
  enableLinking = true,
  xstyle,
}: {
  readonly event: Pick<
    PickVariant<RecipeTimelineItem, "recipe">,
    "created" | "action" | "is_scraped"
  > & {
    id: string | number
    created_by: {
      id: string | number
      name: string
      avatar_url: string
    } | null
  }
  readonly enableLinking?: boolean
  readonly xstyle?: stylex.StyleXStyles
}) {
  const eventId = `event-${event.id}`
  const timestamp = <NoteTimeStamp created={event.created} />
  const action =
    event.action === "created" && event.is_scraped ? "imported" : event.action
  return (
    <SharedEntry id={eventId} xstyle={[styles.dialogActions, xstyle]}>
      <Avatar avatarURL={event.created_by?.avatar_url ?? null} />
      <div {...stylex.props(styles.eventContent)}>
        <div>
          <MaybeLink
            to={
              event.created_by?.id
                ? pathProfileById({ userId: event.created_by?.id.toString() })
                : null
            }
          >
            {event.created_by?.name ?? "User"}
          </MaybeLink>{" "}
          <span>{action} this recipe </span>
        </div>
        {enableLinking ? <a href={`#${eventId}`}>{timestamp}</a> : timestamp}
      </div>
    </SharedEntry>
  )
}

export type UploadSuccess = Upload & { localId?: string }

interface INoteContainerProps {
  readonly recipeId: number
  readonly timelineItems: Recipe["timelineItems"]
  readonly openImage: (_: string) => void
}
export function NoteContainer(props: INoteContainerProps) {
  return (
    <>
      <hr {...stylex.props(styles.divider)} />
      <SectionTitle xstyle={styles.sectionTitle}>Notes</SectionTitle>
      <NoteCreateForm
        recipeId={props.recipeId}
        xstyle={styles.noteCreateForm}
      />
      {orderBy(props.timelineItems, "created", "desc").map((timelineItem) => {
        switch (timelineItem.type) {
          case "note": {
            return (
              <Note
                key={"recipe-note" + String(timelineItem.id)}
                note={timelineItem}
                openImage={props.openImage}
                recipeId={props.recipeId}
                xstyle={styles.note}
              />
            )
          }
          case "recipe":
            return (
              <TimelineEvent
                key={"recipe-recipe" + String(timelineItem.id)}
                event={timelineItem}
                xstyle={styles.note}
              />
            )
        }
      })}
    </>
  )
}
