import * as stylex from "@stylexjs/stylex"
import { usePresence, usePresenceListener } from "ably/react"
import { flatten, last, sortBy, uniqBy } from "lodash-es"
import { Heart } from "lucide-react"
import React, { useEffect, useMemo, useState } from "react"
import { RouteComponentProps, useHistory } from "react-router"
import { Link } from "react-router-dom"

import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { Image } from "@/components/Image"
import { Loader } from "@/components/Loader"
import { Meta } from "@/components/Meta"
import { NavPage } from "@/components/Page"
import { Tag } from "@/components/Tag"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { TextInput } from "@/components/TextInput"
import { formatHumanDate } from "@/date"
import {
  getInitialIngredients,
  Mutable,
  SectionsAndIngredients,
} from "@/ingredients"
import * as ordering from "@/ordering"
import AddIngredientOrSection from "@/pages/recipe-detail/AddIngredient"
import AddStep from "@/pages/recipe-detail/AddStep"
import { Gallery } from "@/pages/recipe-detail/ImageGallery"
import { Ingredient } from "@/pages/recipe-detail/Ingredient"
import { NoteContainer } from "@/pages/recipe-detail/Notes"
import { uniqPresense } from "@/pages/recipe-detail/presenceUtils"
import { SectionTitle } from "@/pages/recipe-detail/RecipeHelpers"
import { RecipeSource } from "@/pages/recipe-detail/RecipeSource"
import { RecipeTimeline } from "@/pages/recipe-detail/RecipeTimeline"
import { RecipeTitleDropdown } from "@/pages/recipe-detail/RecipeTitleDropdown"
import { Section } from "@/pages/recipe-detail/Section"
import StepContainer from "@/pages/recipe-detail/StepContainer"
import { TagEditor } from "@/pages/recipe-detail/TagEditor"
import { usePreloadPhotos } from "@/pages/recipe-detail/usePreloadPhotos"
import { pathRecipeDetail, pathRecipesList } from "@/paths"
import { getNewPosIngredients } from "@/position"
import { useIngredientUpdate } from "@/queries/useIngredientUpdate"
import { PickVariant } from "@/queries/useQueryUtilTypes"
import {
  RecipeFetchResponse as Recipe,
  useRecipeFetch,
} from "@/queries/useRecipeFetch"
import { useRecipeUpdate } from "@/queries/useRecipeUpdate"
import { useRecipeViewCreate } from "@/queries/useRecipeViewCreate"
import { useSectionUpdate } from "@/queries/useSectionUpdate"
import { useUserFetch } from "@/queries/useUserFetch"
import { notEmpty } from "@/text"
import { breakpoints, colors } from "@/tokens.stylex"
import { formatImgOpenGraph } from "@/url"
import { cookDetailURL } from "@/urls"
import { useAddSlugToUrl } from "@/useAddSlugToUrl"
import { useLatestState } from "@/useLatestState"
import { useTeamChannel } from "@/useTeamChannel"
import { useUser } from "@/useUser"

const styles = stylex.create({
  editingEnabled: {
    marginBottom: "0.5rem",
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  button: {
    width: { default: "100%", [breakpoints.sm]: "auto" },
  },
  root: {
    marginInline: "0.5rem",
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
    borderRadius: "0.5rem",
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.75rem",
    paddingBlock: "0.25rem",
    fontWeight: 600,
  },
  recipeBannerRoot: {
    position: "sticky",
    top: "2px",
    zIndex: 900,
    marginInline: { default: "-0.75rem", [breakpoints.sm]: 0 },
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
  },
  recipeMetaItemRoot: {
    display: "flex",
  },
  inline: {
    gap: "0.25rem",
  },
  text: {
    fontWeight: 700,
  },
  notInline: {
    width: "90px",
  },
  container: {
    cursor: "auto",
    userSelect: "text",
  },
  row: {
    gridColumnStart: 1,
    gridColumnEnd: -1,
    marginTop: "1rem",
    display: "flex",
    alignItems: "flex-end",
    justifyContent: "flex-end",
  },
  recipeEditorButton: {
    marginRight: "0.75rem",
  },
  headerImgUploaderRoot: {
    borderRadius: "0.25rem",
    backgroundColor: colors.backgroundCard,
    padding: "0.5rem",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    opacity: 1,
  },
  recipePresenceRoot: {
    display: "flex",
    flexWrap: "wrap",
    gap: "0.5rem",
  },
  column: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
    justifyContent: "space-around",
    gap: "0.5rem",
  },
  inlineLayout: {
    gridRowStart: { default: null, [breakpoints.md]: 1 },
    gridColumnStart: { default: null, [breakpoints.md]: "span 2" },
  },
  recipeInfoRow: {
    display: "flex",
    width: "100%",
    flexDirection: { default: "row-reverse", [breakpoints.sm]: "row" },
    justifyContent: "space-between",
    paddingRight: { default: null, [breakpoints.sm]: "1rem" },
  },
  titleActions: {
    display: "flex",
    flexDirection: { default: "row-reverse", [breakpoints.sm]: "row" },
    flexWrap: "wrap",
    alignItems: "center",
    gap: "0.5rem",
  },
  recipeInfoButton: {
    height: "100%",
    paddingInline: "0.5rem",
  },
  titleRow: {
    display: "flex",
    flexGrow: 1,
    alignItems: "center",
  },
  recipeInfoColumn: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  recipeInfoContainer: {
    cursor: "auto",
    userSelect: "text",
    fontFamily: 'ui-serif, Georgia, Cambria, "Times New Roman", Times, serif',
    fontSize: "2.5rem",
    lineHeight: "2.5rem",
  },
  metaRow: {
    display: "flex",
    width: "100%",
    flexWrap: "wrap",
    rowGap: "0.25rem",
  },
  recipeInfoInlineLayout: {
    columnGap: "0.75rem",
  },
  notInlineLayout: {
    flexDirection: "column",
    alignItems: "flex-start",
    justifyContent: "flex-end",
  },
  tags: {
    display: "flex",
    gap: "0.5rem",
  },
  primaryImageFrame: {
    position: "relative",
    marginInline: { default: "-0.75rem", [breakpoints.sm]: 0 },
    aspectRatio: "3/2",
    gridRowStart: { default: 2, [breakpoints.md]: 1 },
    gridColumnStart: { default: 1, [breakpoints.md]: 2 },
    display: { default: null, [breakpoints.print]: "none" },
  },
  imageAuthor: {
    position: "absolute",
    right: 0,
    marginRight: { default: "0.5rem", [breakpoints.sm]: 0 },
    textAlign: "right",
    fontSize: "0.75rem",
    lineHeight: "1rem",
    fontWeight: 500,
    color: colors.textMuted,
  },
  imagePlaceholder: {
    zIndex: 35,
    marginInline: { default: "-0.75rem", [breakpoints.sm]: 0 },
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    backgroundColor: colors.modalBackground,
    gridRowStart: { default: 2, [breakpoints.md]: 1 },
    gridColumnStart: { default: 1, [breakpoints.md]: 2 },
  },
  imageUploadPrompt: {
    zIndex: 800,
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    gridRowStart: { default: 2, [breakpoints.md]: 1 },
    gridColumnStart: { default: 1, [breakpoints.md]: 2 },
  },
  recipeDetailPageInnerText: {
    textAlign: "center",
  },
  recipeDetailPageInnerButton: {
    marginLeft: "0.75rem",
  },
  grid: {
    marginInline: "auto",
    marginTop: { default: "0.5rem", [breakpoints.md]: "1rem" },
    display: { default: "grid", [breakpoints.print]: "flex" },
    maxWidth: "1000px",
    gridTemplateColumns: {
      default: "repeat(1, minmax(0, 1fr))",
      [breakpoints.md]: "minmax(350px,3fr) 5fr",
    },
    gap: "0.5rem",
    flexDirection: { default: null, [breakpoints.print]: "column" },
  },
  enableLargeImageRow: {
    gridTemplateRows: "auto auto auto",
  },
  notEnableLargeImageRow: {
    gridTemplateRows: "auto",
  },
})

type Ingredient = Recipe["ingredients"]

type TimelineItem = Recipe["timelineItems"][number]
type Note = PickVariant<TimelineItem, "note">
type Upload = Note["attachments"][number]

function RecipeDetails({
  recipe,
  editingEnabled,
  openImage,
}: {
  readonly recipe: Recipe
  editingEnabled: boolean
  openImage: (_: string) => void
}) {
  // default to open when in edit mode
  const [addIngredient, setAddIngredient] = React.useState(editingEnabled)
  // default to open when in edit mode
  const [addStep, setAddStep] = React.useState(editingEnabled)
  const [
    sectionsAndIngredients,
    updateSectionsAndIngredients,
    getLatestSectionsAndIngredients,
  ] = useLatestState<SectionsAndIngredients>(() =>
    getInitialIngredients(recipe),
  )
  const updateIngredient = useIngredientUpdate()
  const updateSection = useSectionUpdate()
  React.useEffect(() => {
    updateSectionsAndIngredients(() =>
      getInitialIngredients({
        sections: recipe.sections,
        ingredients: recipe.ingredients,
      }),
    )
  }, [recipe.ingredients, recipe.sections, updateSectionsAndIngredients])

  const handleMove = ({
    from,
    to,
  }: {
    readonly from: number
    readonly to: number
  }) => {
    updateSectionsAndIngredients((prev) => {
      const newIngredients = [...prev]
      const item = newIngredients[from]
      newIngredients.splice(from, 1)
      newIngredients.splice(to, 0, item)
      return newIngredients
    })
  }

  const handleCompleteMove = (args: {
    readonly kind: "section" | "ingredient"
    readonly id: number
  }) => {
    // sections and ingredients can share an id
    const isMoved = (x: SectionsAndIngredients[number]) =>
      x.kind === args.kind && x.item.id === args.id
    const latest = getLatestSectionsAndIngredients()
    const newPosition = getNewPosIngredients(latest, latest.findIndex(isMoved))
    if (newPosition == null) {
      return
    }
    updateSectionsAndIngredients((prev) => {
      const out: Mutable<SectionsAndIngredients> = []
      for (const item of prev) {
        if (isMoved(item)) {
          // NOTE(sbdchd): we do this weird `if` to make typescript happy
          if (item.kind === "ingredient") {
            out.push({
              ...item,
              item: {
                ...item.item,
                position: newPosition,
              },
            })
          } else {
            out.push({
              ...item,
              item: {
                ...item.item,
                position: newPosition,
              },
            })
          }
        } else {
          out.push(item)
        }
      }
      return out
    })
    if (args.kind === "ingredient") {
      updateIngredient.mutate({
        recipeId: recipe.id,
        ingredientId: args.id,
        update: {
          position: newPosition,
        },
      })
    } else {
      updateSection.mutate({
        recipeId: recipe.id,
        sectionId: args.id,
        update: {
          position: newPosition,
        },
      })
    }
  }

  const handleHideAddIngredient = () => {
    setAddIngredient(false)
  }
  const handleShowAddIngredient = () => {
    setAddIngredient(true)
  }

  React.useEffect(() => {
    if (!editingEnabled) {
      setAddStep(false)
      setAddIngredient(false)
    }
  }, [editingEnabled])

  const steps = sortBy(recipe.steps, (x) => x.position)

  return (
    <>
      <div>
        <SectionTitle>Ingredients</SectionTitle>
        <ul {...stylex.props(editingEnabled && styles.editingEnabled)}>
          {sectionsAndIngredients.map((item, i) => {
            const row = item.item
            const getAfterNextPosition = () => {
              // is last, we can't move next
              if (i === sectionsAndIngredients.length - 1) {
                return row.position
              }
              const next = sectionsAndIngredients[i + 1].item.position
              const nextNext = sectionsAndIngredients[i + 2]?.item?.position
              // next is the last position
              if (nextNext == null) {
                return ordering.positionAfter(next)
              }
              return ordering.positionBetween(next, nextNext)
            }
            const getBeforePreviousPosition = () => {
              // is first, we can't move before
              if (i === 0) {
                return row.position
              }
              const prev = sectionsAndIngredients[i - 1].item.position
              const prevPrev = sectionsAndIngredients[i - 2]?.item?.position
              if (prevPrev == null) {
                return ordering.positionBefore(prev)
              }
              return ordering.positionBetween(prevPrev, prev)
            }
            const getNextPosition = () => {
              if (i === sectionsAndIngredients.length - 1) {
                return ordering.positionAfter(row.position)
              }
              const next = sectionsAndIngredients[i].item.position
              const nextNext = sectionsAndIngredients[i + 1].item.position
              return ordering.positionBetween(next, nextNext)
            }
            const getPreviousPosition = () => {
              if (i === 0) {
                return ordering.positionBefore(row.position)
              }
              const prev = sectionsAndIngredients[i].item.position
              const prevPrev = sectionsAndIngredients[i - 1].item.position
              return ordering.positionBetween(prevPrev, prev)
            }
            if (item.kind === "ingredient") {
              const ingre = item.item
              return (
                <Ingredient
                  key={"ingredient" + String(ingre.id)}
                  index={i}
                  recipeID={recipe.id}
                  ingredientId={ingre.id}
                  position={ingre.position}
                  quantity={ingre.quantity}
                  name={ingre.name}
                  isEditing={editingEnabled}
                  description={ingre.description}
                  optional={ingre.optional}
                  completeMove={handleCompleteMove}
                  move={handleMove}
                  getAfterNextPosition={getAfterNextPosition}
                  getBeforePreviousPosition={getBeforePreviousPosition}
                  getNextPosition={getNextPosition}
                  getPreviousPosition={getPreviousPosition}
                />
              )
            }
            if (item.kind === "section") {
              const sec = item.item
              return (
                <Section
                  key={"section" + String(sec.id)}
                  recipeId={recipe.id}
                  sectionId={sec.id}
                  title={sec.title}
                  isEditing={editingEnabled}
                  index={i}
                  move={handleMove}
                  completeMove={handleCompleteMove}
                  getAfterNextPosition={getAfterNextPosition}
                  getBeforePreviousPosition={getBeforePreviousPosition}
                  getNextPosition={getNextPosition}
                  getPreviousPosition={getPreviousPosition}
                />
              )
            }
          })}
        </ul>
        {addIngredient ? (
          <AddIngredientOrSection
            recipeId={recipe.id}
            onCancel={handleHideAddIngredient}
            newPosition={ordering.positionAfter(
              last(sectionsAndIngredients)?.item.position ??
                ordering.FIRST_POSITION,
            )}
          />
        ) : (
          editingEnabled && (
            <Button
              size="small"
              onClick={handleShowAddIngredient}
              xstyle={styles.button}
              aria-label="open add ingredient"
            >
              Add Ingredient
            </Button>
          )
        )}
      </div>

      <div>
        <SectionTitle>Preparation</SectionTitle>
        <StepContainer
          steps={steps}
          isEditing={editingEnabled}
          recipeID={recipe.id}
        />
        {addStep ? (
          <AddStep
            recipeId={recipe.id}
            index={steps.length + 1}
            onCancel={() => {
              setAddStep(false)
            }}
            position={ordering.positionAfter(
              last(steps)?.position ?? ordering.FIRST_POSITION,
            )}
          />
        ) : (
          editingEnabled && (
            <Button
              size="small"
              aria-label="open add step"
              xstyle={styles.button}
              onClick={() => {
                setAddStep(true)
              }}
            >
              Add Step
            </Button>
          )
        )}
        <NoteContainer
          timelineItems={recipe.timelineItems}
          recipeId={recipe.id}
          openImage={openImage}
        />
      </div>
    </>
  )
}

function ArchiveMessage({ children }: { children: React.ReactNode }) {
  return <div {...stylex.props(styles.root)} children={children} />
}

function RecipeBanner({ children }: { readonly children: React.ReactNode }) {
  return (
    <div {...stylex.props(styles.recipeBannerRoot)}>
      <ArchiveMessage>{children}</ArchiveMessage>
    </div>
  )
}

type IRecipeProps = RouteComponentProps<{ recipeId: string }>

function RecipeMetaItem({
  inline,
  children,
  label,
}: {
  inline?: boolean
  children: React.ReactNode
  label: string
}) {
  return (
    <div {...stylex.props(styles.recipeMetaItemRoot, inline && styles.inline)}>
      <div {...stylex.props(styles.text, !inline && styles.notInline)}>
        {label}
      </div>
      <div {...stylex.props(styles.container)}>{children}</div>
    </div>
  )
}

function RecipeEditor(props: { recipe: Recipe; onClose: () => void }) {
  const [formState, setFormState] = useState<Partial<Recipe>>(props.recipe)
  const updateRecipe = useRecipeUpdate()
  const onSave = () => {
    updateRecipe.mutate(
      {
        recipeId: props.recipe.id,
        update: {
          name: formState.name,
          author: formState.author,
          time: formState.time,
          tags: formState.tags,
          servings: formState.servings,
          source: formState.source,
        },
      },
      {
        onSuccess: () => {
          props.onClose()
        },
      },
    )
  }

  const setAttr = <T extends keyof Partial<Recipe>>(
    attr: T,
    val: Recipe[T],
  ) => {
    setFormState((s) => ({ ...s, [attr]: val }))
  }

  const handleChange =
    (attr: keyof Partial<Recipe>) =>
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const val = e.target.value
      setAttr(attr, val)
    }
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        onSave()
      }}
    >
      <label {...stylex.props(styles.text)}>
        Title
        <TextInput
          autoFocus
          placeholder="new recipe title"
          onChange={handleChange("name")}
          defaultValue={formState.name}
        />
      </label>
      <label {...stylex.props(styles.text)}>
        Author
        <TextInput
          placeholder="Author"
          defaultValue={formState.author ?? ""}
          onChange={handleChange("author")}
        />
      </label>
      <label {...stylex.props(styles.text)}>
        Time
        <TextInput
          placeholder="1 hour"
          defaultValue={formState.time ?? ""}
          onChange={handleChange("time")}
        />
      </label>
      <label {...stylex.props(styles.text)}>
        Servings
        <TextInput
          placeholder="4 to 6 servings"
          defaultValue={formState.servings ?? ""}
          onChange={handleChange("servings")}
          name="servings"
        />
      </label>
      <label {...stylex.props(styles.text)}>
        From
        <TextInput
          placeholder="http://example.com/dumpling-soup"
          defaultValue={formState.source ?? ""}
          onChange={handleChange("source")}
          name="source"
        />
      </label>
      <div {...stylex.props(styles.text)}>
        Tags
        <TagEditor
          tags={formState.tags ?? []}
          onChange={(tags) => {
            setAttr("tags", tags)
          }}
        />
      </div>
      <div {...stylex.props(styles.row)}>
        <Button
          size="small"
          xstyle={styles.recipeEditorButton}
          type="button"
          onClick={props.onClose}
        >
          Cancel
        </Button>
        <Button
          size="small"
          type="submit"
          variant="primary"
          loading={updateRecipe.isPending}
        >
          Update Details
        </Button>
      </div>
    </form>
  )
}

function HeaderImgUploader({ children }: { children: React.ReactNode }) {
  return (
    <div {...stylex.props(styles.headerImgUploaderRoot)} children={children} />
  )
}

function useGallery(
  noteUploads: readonly Upload[],
  recipeId: number | null,
  primaryImage: {
    id: string
    url: string
    backgroundUrl: string | null
    contentType: string
  } | null,
) {
  const isPrimaryImageInUploads =
    noteUploads.find((x) => x.id === primaryImage?.id) != null
  const uploads: readonly Upload[] = useMemo(() => {
    return isPrimaryImageInUploads || primaryImage == null
      ? noteUploads
      : [
          {
            url: primaryImage.url,
            id: primaryImage.id,
            contentType: primaryImage.contentType,
            backgroundUrl: primaryImage.backgroundUrl,
            isPrimary: true,
            localId: primaryImage.id,
            type: "upload",
          },
          ...noteUploads,
        ]
  }, [isPrimaryImageInUploads, primaryImage, noteUploads])
  usePreloadPhotos(uploads)

  const [showGalleryImage, setGalleryImage] = React.useState<{
    id: string
  } | null>(null)
  const image = uploads.find((x) => x.id === showGalleryImage?.id)
  const imagePosition = uploads.findIndex((x) => x.id === showGalleryImage?.id)

  const openImage = React.useCallback((imageId: string) => {
    setGalleryImage({ id: imageId })
  }, [])

  const updateRecipe = useRecipeUpdate()

  const onNavigate = React.useCallback(
    (index: number) => {
      const upload = uploads.at(index)
      if (index >= 0 && upload != null) {
        setGalleryImage({ id: upload.id })
      }
    },
    [uploads],
  )
  const onClose = React.useCallback(() => {
    setGalleryImage(null)
  }, [])
  const onStar = React.useCallback(() => {
    if (image?.id == null || recipeId == null) {
      return
    }
    updateRecipe.mutate({
      recipeId,
      update: {
        primaryImageId: image.isPrimary ? null : image.id,
      },
    })
  }, [recipeId, image?.isPrimary, image?.id, updateRecipe])

  const openPrimaryImage = React.useCallback(() => {
    if (primaryImage?.id != null) {
      openImage(primaryImage.id)
    }
  }, [primaryImage?.id, openImage])

  return {
    openImage,
    onNavigate,
    onClose,
    onStar,
    openPrimaryImage,
    images: uploads,
    imagePosition,
  }
}
function isNote(x: TimelineItem): x is Note {
  return x.type === "note"
}

type PresenceEventData = {
  avatarUrl: string
  active?: boolean
}

function RecipePresence({
  user,
}: {
  user: { avatar_url: string; id: number }
}) {
  const channel = useTeamChannel("recipe")
  const avatarUrl = user.avatar_url
  const { presenceData } = usePresenceListener<PresenceEventData>(channel)
  const { updateStatus } = usePresence<PresenceEventData>(channel, {
    avatarUrl,
    active: true,
  })
  const peers = uniqPresense(
    presenceData.filter((msg) => msg.clientId !== user.id.toString()),
  ).map((msg, index) => (
    <Avatar
      key={index}
      avatarURL={msg.data.avatarUrl}
      grayscale={!msg.data.active}
    />
  ))

  useEffect(() => {
    if (channel.skip) {
      return
    }
    const listener = () => {
      if (document.visibilityState === "visible") {
        void updateStatus({ avatarUrl, active: true })
      } else {
        void updateStatus({ avatarUrl, active: false })
      }
    }
    document.addEventListener("visibilitychange", listener)
    return () => {
      document.removeEventListener("visibilitychange", listener)
    }
  }, [avatarUrl, channel.skip, updateStatus])
  return <div {...stylex.props(styles.recipePresenceRoot)}>{peers}</div>
}

function RecipeInfo(props: {
  recipe: Recipe
  editingEnabled: boolean
  openImage: () => void
  toggleEditMode: () => void
}) {
  const [showEditor, setShowEditor] = useState(false)
  const inlineLayout = !props.recipe.primaryImage && !props.editingEnabled
  const user = useUserFetch()

  const updateRecipe = useRecipeUpdate()

  return (
    <>
      <div
        {...stylex.props(styles.column, inlineLayout && styles.inlineLayout)}
      >
        <div {...stylex.props(styles.recipeInfoRow)}>
          <div {...stylex.props(styles.titleActions)}>
            <RecipeTitleDropdown
              recipeIsArchived={props.recipe.archived_at != null}
              recipeId={props.recipe.id}
              recipeAuthor={props.recipe.author}
              versions={props.recipe.versions}
              recipeImageUrl={props.recipe.primaryImage}
              recipeName={props.recipe.name}
              recipeIngredients={props.recipe.ingredients}
              recipeRecentScheduleHistory={props.recipe.recentSchedules}
              editingEnabled={props.editingEnabled}
              toggleEditing={props.toggleEditMode}
            />

            <Button
              xstyle={styles.recipeInfoButton}
              onClick={() => {
                updateRecipe.mutate({
                  update: { user_favorite: !props.recipe.user_favorite },
                  recipeId: props.recipe.id,
                })
              }}
            >
              {props.recipe.user_favorite ? (
                <Heart
                  size={18}
                  fill="rgb(255, 48, 64"
                  stroke={"rgb(255, 48, 64"}
                />
              ) : (
                <Heart size={18} />
              )}
            </Button>
          </div>
          {user.data && <RecipePresence user={user.data} />}
        </div>
        {showEditor ? (
          <RecipeEditor
            recipe={props.recipe}
            onClose={() => {
              setShowEditor(false)
            }}
          />
        ) : (
          <>
            <div {...stylex.props(styles.titleRow)}>
              <div {...stylex.props(styles.recipeInfoColumn)}>
                <div {...stylex.props(styles.recipeInfoContainer)}>
                  {props.recipe.name}
                </div>
                {notEmpty(props.recipe.author) && (
                  <div {...stylex.props(styles.container)}>
                    By{" "}
                    <Link
                      to={{
                        pathname: pathRecipesList({}),
                        search: `search='${encodeURIComponent(
                          props.recipe.author,
                        )}'`,
                      }}
                    >
                      {props.recipe.author}
                    </Link>
                  </div>
                )}
              </div>
            </div>
            <div
              {...stylex.props(
                styles.metaRow,
                inlineLayout
                  ? styles.recipeInfoInlineLayout
                  : styles.notInlineLayout,
              )}
            >
              {notEmpty(props.recipe.time) && (
                <RecipeMetaItem inline={inlineLayout} label={"Time"}>
                  {props.recipe.time}
                </RecipeMetaItem>
              )}
              {notEmpty(props.recipe.servings) && (
                <RecipeMetaItem inline={inlineLayout} label={"Servings"}>
                  <RecipeSource source={props.recipe.servings} />
                </RecipeMetaItem>
              )}
              {notEmpty(props.recipe.source) && (
                <RecipeMetaItem inline={inlineLayout} label={"From"}>
                  <RecipeSource source={props.recipe.source} />
                </RecipeMetaItem>
              )}
              {(props.recipe.tags?.length ?? 0) > 0 && (
                <RecipeMetaItem inline={inlineLayout} label={"Tags"}>
                  <div {...stylex.props(styles.tags)}>
                    {props.recipe.tags?.map((x) => (
                      <Link
                        key={x}
                        to={{
                          pathname: pathRecipesList({}),
                          search: `search=${encodeURIComponent(`tag:${x}`)}`,
                        }}
                      >
                        <Tag selectable>{x}</Tag>
                      </Link>
                    ))}
                  </div>
                </RecipeMetaItem>
              )}

              {props.editingEnabled && (
                <Button
                  size="small"
                  type="button"
                  xstyle={styles.button}
                  aria-label="edit metadata"
                  onClick={() => {
                    setShowEditor(true)
                  }}
                >
                  Edit Details
                </Button>
              )}
            </div>
          </>
        )}
      </div>
      {(props.recipe.primaryImage || props.editingEnabled) && (
        <>
          <div {...stylex.props(styles.primaryImageFrame)}>
            <Image
              sources={props.recipe.primaryImage}
              size="large"
              roundDesktop
              onClick={() => {
                props.openImage()
              }}
              loading="eager"
              ariaLabel="open primary image"
            />
            {props.recipe.primaryImage?.author != null && (
              <div {...stylex.props(styles.imageAuthor)}>
                {props.recipe.primaryImage.author}
              </div>
            )}
          </div>
          {props.editingEnabled && (
            <>
              <div {...stylex.props(styles.imagePlaceholder)} />
              <div {...stylex.props(styles.imageUploadPrompt)}>
                <HeaderImgUploader>
                  <div>Select a primary image from note uploads.</div>
                </HeaderImgUploader>
              </div>
            </>
          )}
        </>
      )}
    </>
  )
}

function useCookModeUsers() {
  const channel = useTeamChannel("cookChecklist")
  const user = useUser()

  const { presenceData } = usePresenceListener<PresenceEventData>(channel)
  const usersInCookMode = presenceData.filter(
    (x) => x.clientId !== user.id?.toString(),
  )
  return uniqBy(usersInCookMode, (x) => x.clientId)
}

export function RecipeDetailPageInner(props: IRecipeProps) {
  const recipeId = parseInt(props.match.params.recipeId, 10)

  const maybeRecipe = useRecipeFetch({ recipeId })
  const history = useHistory()
  useRecipeViewCreate({ recipeId })
  const parsed = new URLSearchParams(props.location.search)
  const editingEnabled = parsed.get("edit") === "1"

  const cookModeUsers = useCookModeUsers()

  useAddSlugToUrl(
    pathRecipeDetail({ recipeId: recipeId.toString() }),
    maybeRecipe.data?.name,
  )

  const myRecipe = maybeRecipe.isSuccess ? maybeRecipe.data : null
  const notes = myRecipe?.timelineItems.filter(isNote) ?? []
  const uploads = flatten(notes.map((x) => x.attachments))

  const {
    openImage,
    onStar,
    onClose,
    onNavigate,
    images,
    imagePosition,
    openPrimaryImage,
  } = useGallery(uploads, myRecipe?.id ?? null, myRecipe?.primaryImage ?? null)

  if (maybeRecipe.isPending) {
    return (
      <NavPage title="Recipe">
        <Loader />
      </NavPage>
    )
  }

  if (maybeRecipe.isError) {
    return (
      <NavPage title="Recipe not found">
        <div {...stylex.props(styles.recipeDetailPageInnerText)}>
          recipe not found
        </div>
      </NavPage>
    )
  }

  const recipe = maybeRecipe.data

  const isTimeline = !!parsed.get("timeline")
  const archivedAt = recipe.archived_at
    ? formatHumanDate(new Date(recipe.archived_at))
    : null

  const toggleEditMode = () => {
    const params = new URLSearchParams(props.location.search)
    if (params.get("edit")) {
      params.delete("edit")
    } else {
      params.set("edit", "1")
    }
    history.push({ search: "?" + params.toString() })
  }

  let recipeTitle = recipe.name
  if (recipe.author) {
    recipeTitle = recipeTitle + ` by ${recipe.author}`
  }

  const enableLargeImageRow = !!recipe.primaryImage?.url || editingEnabled

  return (
    <NavPage title={recipe.name}>
      <Meta
        title={recipeTitle}
        image={formatImgOpenGraph(recipe.primaryImage?.url ?? "")}
      />
      {editingEnabled ? (
        <RecipeBanner>
          Editing
          <Button
            size="small"
            type="button"
            xstyle={styles.recipeDetailPageInnerButton}
            aria-label="exit edit mode"
            onClick={toggleEditMode}
          >
            Exit
          </Button>
        </RecipeBanner>
      ) : cookModeUsers.length > 0 ? (
        <RecipeBanner>
          Cook mode active
          {cookModeUsers.map((u) => (
            <Avatar key={u.id} avatarURL={u.data.avatarUrl} />
          ))}{" "}
          <Button
            size={"small"}
            onClick={() => {
              history.push(cookDetailURL(recipeId, recipe.name))
            }}
          >
            Join
          </Button>
        </RecipeBanner>
      ) : archivedAt != null ? (
        <RecipeBanner>Archived {archivedAt}</RecipeBanner>
      ) : null}
      {imagePosition >= 0 && (
        <Gallery
          images={images}
          index={imagePosition}
          onNavigate={onNavigate}
          onStar={onStar}
          onClose={onClose}
        />
      )}

      <div
        {...stylex.props(
          styles.grid,
          enableLargeImageRow
            ? styles.enableLargeImageRow
            : styles.notEnableLargeImageRow,
        )}
      >
        <RecipeInfo
          recipe={recipe}
          editingEnabled={editingEnabled}
          toggleEditMode={toggleEditMode}
          openImage={openPrimaryImage}
        />

        {isTimeline ? (
          <RecipeTimeline
            schedules={recipe.schedules}
            createdAt={recipe.created}
          />
        ) : (
          <RecipeDetails
            recipe={recipe}
            editingEnabled={editingEnabled}
            openImage={openImage}
          />
        )}
      </div>
    </NavPage>
  )
}

export function RecipeDetailPage(props: IRecipeProps) {
  const recipeId = parseInt(props.match.params.recipeId, 10)

  return (
    <TeamChannelProvider kind="recipe" id={recipeId}>
      <TeamChannelProvider kind="cookChecklist" id={recipeId}>
        <RecipeDetailPageInner {...props} />
      </TeamChannelProvider>
    </TeamChannelProvider>
  )
}
