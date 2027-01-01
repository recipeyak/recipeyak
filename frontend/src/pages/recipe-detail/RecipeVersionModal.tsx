import {
  cleanupSemantic,
  Diff,
  DIFF_DELETE,
  DIFF_EQUAL,
  DIFF_INSERT,
  makeDiff,
} from "@sanity/diff-match-patch"
import * as stylex from "@stylexjs/stylex"
import { isSameYear, parseISO } from "date-fns"
import { clamp, sortBy } from "lodash-es"
import { useState } from "react"

import { assertNever } from "@/assert"
import { Avatar } from "@/components/Avatar"
import { Image } from "@/components/Image"
import { Modal } from "@/components/Modal"
import { formatAbsoluteDateTime, formatHumanDate } from "@/date"
import { RecipeFetchResponse } from "@/queries/useRecipeFetch"
import { urlToDomain } from "@/text"
import { breakpoints, colors } from "@/tokens.stylex"
import { useGlobalEvent } from "@/useGlobalEvent"

const styles = stylex.create({
  root: {
    backgroundColor: "#f26f6fad",
  },
  insRoot: {
    backgroundColor: "#5ede7aa9",
    textDecorationLine: "none",
  },
  archivedAtDiffRoot: {
    marginBottom: "0.5rem",
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
  },
  container: {
    paddingInline: "0.25rem",
    fontWeight: 500,
  },
  added: {
    backgroundColor: "#5ede7aa9",
  },
  removed: {
    backgroundColor: "#f26f6fad",
    textDecorationLine: "line-through",
  },
  nameDiffRoot: {
    fontFamily: 'ui-serif, Georgia, Cambria, "Times New Roman", Times, serif',
    fontSize: "2.5rem",
    lineHeight: "2.5rem",
  },
  fieldRoot: {
    display: "flex",
    wordBreak: "break-word",
  },
  fieldContainer: {
    width: "90px",
    minWidth: "90px",
    fontWeight: 600,
  },
  stepsDiffContainer: {
    paddingTop: "0.25rem",
    fontWeight: 600,
  },
  column: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  text: {
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    fontWeight: 600,
  },
  stepDiffText: {
    maxWidth: "max-content",
  },
  ingredientsDiffContainer: {
    paddingTop: "0.25rem",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    fontWeight: 600,
  },
  imageDiffRoot: {
    margin: "0.25rem",
    height: "100px",
    width: "100px",
    minWidth: "max-content",
    flexShrink: 0,
    borderRadius: "0.125rem",
    backgroundColor: colors.backgroundEmptyImage,
  },
  after: {
    outlineStyle: "solid",
    outlineWidth: "2px",
    outlineOffset: "2px",
    outlineColor: "#5ede7aa9",
  },
  before: {
    outlineStyle: "solid",
    outlineWidth: "2px",
    outlineOffset: "2px",
    outlineColor: "#f26f6fad",
  },
  recipeViewRoot: {
    flexGrow: 1,
    flexShrink: 1,
    flexBasis: "0%",
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "0.5rem",
  },
  sideBySideDiffRoot: {
    display: "flex",
    height: "100%",
    flexGrow: 1,
    flexDirection: { default: "column", [breakpoints.md]: "row" },
    gap: "1rem",
    overflowY: { default: null, [breakpoints.md]: "auto" },
  },
  versionListRoot: {
    flexGrow: 1,
    height: { default: null, [breakpoints.md]: "100%" },
    minWidth: { default: null, [breakpoints.md]: "350px" },
    maxWidth: { default: null, [breakpoints.md]: "350px" },
  },
  versionListContainer: {
    cursor: "pointer",
    borderRadius: "0.125rem",
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
  },
  idx: {
    backgroundColor: "#374151",
  },
  versionListRow: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  versionListText: {
    fontWeight: 500,
  },
  recipeVersionDiffRoot: {
    marginTop: "2.5rem",
    textAlign: "center",
  },
  versionDiffLayout: {
    display: "flex",
    height: "100%",
    width: "100%",
    flexWrap: { default: "wrap", [breakpoints.md]: "nowrap" },
    gap: "0.5rem",
    overflowY: { default: "auto", [breakpoints.md]: "unset" },
  },
  recipeVersionModalContainer: {
    paddingLeft: "0.5rem",
  },
})

function Del({ children }: { children: React.ReactNode }) {
  return <del {...stylex.props(styles.root)}>{children}</del>
}

function Ins({ children }: { children: React.ReactNode }) {
  return <ins {...stylex.props(styles.insRoot)}>{children}</ins>
}

type FieldDiff<T> = {
  fromValue: T
  toValue: T
}

function ArchivedAtDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string | null>
  type: "before" | "after"
}) {
  const archivedAt = type === "after" ? diff.toValue : diff.fromValue
  if (archivedAt == null) {
    return null
  }

  let action: "unchanged" | "added" | "removed" | "changed"
  if (diff.fromValue === diff.toValue) {
    action = "unchanged"
  } else if (diff.fromValue == null && diff.toValue != null) {
    action = "added"
  } else if (diff.fromValue != null && diff.toValue == null) {
    action = "removed"
  } else {
    action = "changed"
  }

  let diffs: Diff[]
  if (action === "changed") {
    // oxlint-disable-next-line typescript/no-non-null-assertion
    let formattedBefore = formatHumanDate(new Date(diff.fromValue!))
    // oxlint-disable-next-line typescript/no-non-null-assertion
    let formattedAfter = formatHumanDate(new Date(diff.toValue!))
    if (formattedBefore === formattedAfter) {
      diffs = createDiff(diff.fromValue, diff.toValue)
    } else {
      diffs = createDiff(formattedBefore, formattedAfter)
    }
  } else {
    diffs = [[DIFF_EQUAL, formatHumanDate(new Date(archivedAt))]]
  }

  return (
    <div {...stylex.props(styles.archivedAtDiffRoot)}>
      <div
        {...stylex.props(
          styles.container,
          action === "added" && type === "after" && styles.added,
          action === "removed" && type === "before" && styles.removed,
        )}
      >
        Archived {<DiffToText diffs={diffs} type={type} />}
      </div>
    </div>
  )
}

function DiffToText({
  diffs,
  type: kind,
}: {
  diffs: Diff[]
  type: "before" | "after"
}) {
  let out = []
  for (const [type, value] of diffs) {
    if (type === DIFF_DELETE) {
      if (kind === "after") {
        continue
      }
      out.push(<Del key={type + value}>{value}</Del>)
    } else if (type === DIFF_EQUAL) {
      out.push(<span key={type + value}>{value}</span>)
    } else if (type === DIFF_INSERT) {
      if (kind === "before") {
        continue
      }
      out.push(<Ins key={type + value}>{value}</Ins>)
    } else {
      assertNever(type)
    }
  }
  return <span>{out}</span>
}

function createDiff(
  from: string | null | undefined,
  to: string | null | undefined,
): Diff[] {
  return cleanupSemantic(makeDiff(from ?? "", to ?? ""))
}

function NameDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string | null>
  type: "before" | "after"
}) {
  const diffs = createDiff(diff.fromValue, diff.toValue)
  return (
    <div {...stylex.props(styles.nameDiffRoot)}>
      <DiffToText diffs={diffs} type={type} />
    </div>
  )
}

function AuthorDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string | null>
  type: "before" | "after"
}) {
  return (
    <div>
      <DiffToText
        diffs={createDiff(diff.fromValue, diff.toValue)}
        type={type}
      />
    </div>
  )
}

function SourceDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string | null>
  type: "before" | "after"
}) {
  let diffs: Diff[]
  if (diff.fromValue === diff.toValue) {
    diffs = [[DIFF_EQUAL, urlToDomain(diff.toValue ?? "")]]
  } else {
    diffs = createDiff(diff.fromValue, diff.toValue)
  }

  return (
    <Field label="From">
      <DiffToText diffs={diffs} type={type} />
    </Field>
  )
}

function TimeDiff({
  diff,

  type,
}: {
  diff: FieldDiff<string | null>

  type: "before" | "after"
}) {
  if (
    (diff.fromValue == null || diff.fromValue.length === 0) &&
    type === "before"
  ) {
    return null
  }
  if ((diff.toValue == null || diff.toValue.length === 0) && type === "after") {
    return null
  }
  const diffs = createDiff(diff.fromValue, diff.toValue)
  return (
    <Field label="Time">
      <DiffToText diffs={diffs} type={type} />
    </Field>
  )
}

function Field({
  label,
  children,
}: {
  label: string
  children: React.ReactNode
}) {
  return (
    <div {...stylex.props(styles.fieldRoot)}>
      <div {...stylex.props(styles.fieldContainer)}>{label}</div> {children}
    </div>
  )
}

function ServingsDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string | null>
  type: "before" | "after"
}) {
  if (
    (diff.fromValue == null || diff.fromValue.length === 0) &&
    type === "before"
  ) {
    return null
  }
  if ((diff.toValue == null || diff.toValue.length === 0) && type === "after") {
    return null
  }
  const diffs = createDiff(diff.fromValue, diff.toValue)
  return (
    <Field label="Servings">
      <DiffToText diffs={diffs} type={type} />
    </Field>
  )
}

function TagsDiff({
  diff,
  type,
}: {
  diff: FieldDiff<string[] | null>
  type: "before" | "after"
}) {
  if (
    type === "before" &&
    (diff.fromValue == null || diff.fromValue.length === 0)
  ) {
    return null
  }
  if (
    type === "after" &&
    (diff.fromValue == null || diff.fromValue.length === 0)
  ) {
    return null
  }
  const diffs = createDiff(diff.fromValue?.join(", "), diff.toValue?.join(", "))
  return (
    <Field label="Tags">
      <DiffToText diffs={diffs} type={type} />
    </Field>
  )
}

function StepsDiff({
  diff,
  type,
}: {
  diff: FieldDiff<Versions[number]["steps"]>
  type: "before" | "after"
}) {
  const stepsAfter = diff.toValue
  const stepsBefore = diff.fromValue
  const stepsBeforeMapping = new Map<string, string>()
  for (const s of stepsBefore) {
    stepsBeforeMapping.set(s.id + s.position, s.text)
  }
  const stepsAfterMapping = new Map<string, string>()
  for (const s of stepsAfter) {
    stepsAfterMapping.set(s.id + s.position, s.text)
  }
  const stepsToWorkWith = type === "before" ? stepsBefore : stepsAfter

  return (
    <>
      <div {...stylex.props(styles.stepsDiffContainer)}>Preparation</div>
      <div {...stylex.props(styles.column)}>
        {stepsToWorkWith.map((step, index) => {
          const before = stepsBeforeMapping.get(step.id + step.position)
          const after = stepsAfterMapping.get(step.id + step.position)
          const diffs = createDiff(before, after)
          return (
            <div key={index}>
              <div {...stylex.props(styles.text)}>Step {index + 1}</div>
              <div {...stylex.props(styles.stepDiffText)}>
                <DiffToText diffs={diffs} type={type} />
              </div>
            </div>
          )
        })}
      </div>
    </>
  )
}

type Ingredient = Versions[number]["ingredients"][number]

function IngredientsDiff({
  diff,
  type,
}: {
  diff: FieldDiff<Ingredient[]>
  type: "before" | "after"
}) {
  const ingredientsAfter = diff.toValue
  const ingredientsBefore = diff.fromValue

  const ingredientsBeforeMapping = new Map<string, Ingredient>()
  for (const s of ingredientsBefore) {
    ingredientsBeforeMapping.set(s.id + s.type + s.position, s)
  }
  const ingredientsAfterMapping = new Map<string, Ingredient>()
  for (const s of ingredientsAfter) {
    ingredientsAfterMapping.set(s.id + s.type + s.position, s)
  }

  function toText(
    i:
      | {
          type: "ingredient"
          description: string
          quantity: string
          name: string
          optional: boolean
        }
      | undefined,
  ): string {
    if (i == null) {
      return ""
    }
    return (
      i.quantity +
      " " +
      i.name +
      (i.description.length ? ", " + i.description : "") +
      (i.optional ? "[optional]" : "")
    )
  }
  const ingredientsToWorkWith =
    type === "before" ? ingredientsBefore : ingredientsAfter

  return (
    <>
      <div {...stylex.props(styles.stepsDiffContainer)}>Ingredients</div>
      <div>
        {sortBy(ingredientsToWorkWith, (x) => x.position).map((i, index) => {
          const before = ingredientsBeforeMapping.get(
            i.id + i.type + i.position,
          )
          const after = ingredientsAfterMapping.get(i.id + i.type + i.position)
          const beforeText =
            before?.type === "section" ? before.title : toText(before)
          const afterText =
            after?.type === "section" ? after.title : toText(after)

          const diffs = createDiff(beforeText, afterText)
          const ingredient = type === "before" ? before : after
          return (
            <div
              key={index}
              {...stylex.props(styles.stepDiffText)}
              data-meta-id={i.id + i.type + i.position}
              data-pos-id={i.position}
            >
              {ingredient?.type === "section" ? (
                <div {...stylex.props(styles.ingredientsDiffContainer)}>
                  <DiffToText diffs={diffs} type={type} />
                </div>
              ) : (
                <DiffToText diffs={diffs} type={type} />
              )}
            </div>
          )
        })}
      </div>
    </>
  )
}

function ImageDiff({
  diff,
  type,
}: {
  diff: FieldDiff<Versions[number]["primary_image"] | null>
  type: "before" | "after"
}) {
  if (type === "before" && diff.fromValue == null) {
    return null
  }
  if (type === "after" && diff.toValue == null) {
    return null
  }
  const image = type === "before" ? diff.fromValue : diff.toValue
  return (
    <div
      {...stylex.props(
        styles.imageDiffRoot,
        type === "after" &&
          diff.toValue?.id !== diff.fromValue?.id &&
          styles.after,
        type === "before" &&
          diff.toValue?.id !== diff.fromValue?.id &&
          styles.before,
      )}
    >
      <Image
        size="large"
        sources={
          image && {
            url: image.url,
            backgroundUrl: image.backgroundUrl,
          }
        }
      />
    </div>
  )
}

type DiffMapping = {
  archived_at: FieldDiff<string | null>
  name: FieldDiff<string | null>
  author: FieldDiff<string | null>
  source: FieldDiff<string | null>
  time: FieldDiff<string | null>
  servings: FieldDiff<string | null>
  tags: FieldDiff<string[] | null>
  primary_image: FieldDiff<Versions[number]["primary_image"] | null>
  ingredients: FieldDiff<Versions[number]["ingredients"]>
  steps: FieldDiff<Versions[number]["steps"]>
}

function RecipeView({
  recipeVersion,
  diffs: diffMap,
  type,
}: {
  recipeVersion: Ver | undefined
  diffs: DiffMapping
  type: "before" | "after"
}) {
  if (recipeVersion == null) {
    return <div {...stylex.props(styles.recipeViewRoot)} />
  }
  return (
    <div {...stylex.props(styles.recipeViewRoot)}>
      <ArchivedAtDiff diff={diffMap.archived_at} type={type} />
      <NameDiff diff={diffMap.name} type={type} />
      <AuthorDiff diff={diffMap.author} type={type} />
      <div {...stylex.props(styles.row)}>
        <div>
          <SourceDiff diff={diffMap.source} type={type} />
          <TimeDiff diff={diffMap.time} type={type} />
          <ServingsDiff diff={diffMap.servings} type={type} />
          <TagsDiff diff={diffMap.tags} type={type} />
        </div>
        <ImageDiff diff={diffMap.primary_image} type={type} />
      </div>

      <IngredientsDiff diff={diffMap.ingredients} type={type} />

      <StepsDiff diff={diffMap.steps} type={type} />
    </div>
  )
}

type Ver = Versions[number]

function getVersions(
  currentVersion: number,
  chngs: Versions,
): [Ver | undefined, Ver, DiffMapping] {
  const prev = chngs.at(currentVersion + 1)
  const cur = chngs[currentVersion]

  const diffMapping: DiffMapping = {
    archived_at: {
      fromValue: prev?.archived_at ?? null,
      toValue: cur.archived_at,
    },
    name: {
      fromValue: prev?.name ?? null,
      toValue: cur.name,
    },
    author: {
      fromValue: prev?.author ?? null,
      toValue: cur.author,
    },
    source: {
      fromValue: prev?.source ?? null,
      toValue: cur.source,
    },
    time: {
      fromValue: prev?.time ?? null,
      toValue: cur.time,
    },
    servings: {
      fromValue: prev?.servings ?? null,
      toValue: cur.servings,
    },
    tags: {
      fromValue: prev?.tags ?? null,
      toValue: cur.tags,
    },
    primary_image: {
      fromValue: prev?.primary_image ?? null,
      toValue: cur.primary_image,
    },
    ingredients: {
      fromValue: prev?.ingredients ?? [],
      toValue: cur.ingredients ?? [],
    },
    steps: {
      fromValue: prev?.steps ?? [],
      toValue: cur.steps ?? [],
    },
  }
  return [prev, cur, diffMapping]
}

type Versions = RecipeFetchResponse["versions"]

function SideBySideDiff({
  versions,
  currentVersion,
}: {
  versions: Versions
  currentVersion: number
}) {
  const [prev, cur, diffMapping] = getVersions(currentVersion, versions)
  return (
    <div {...stylex.props(styles.sideBySideDiffRoot)}>
      {/* in a side by side diff, we show the deleted changes on the left side (previous version), and the added changes on the right side (current version) */}
      <RecipeView recipeVersion={prev} diffs={diffMapping} type={"before"} />
      <RecipeView recipeVersion={cur} diffs={diffMapping} type={"after"} />
    </div>
  )
}

function VersionCreatedTimestamp({ createdAt }: { createdAt: string }) {
  const date = parseISO(createdAt)
  const now = new Date()
  const datestr = formatAbsoluteDateTime(date, {
    includeYear: !isSameYear(date, now),
  })
  return <div>{datestr}</div>
}

function VersionList({
  versions,
  currentVersion,
  setCurrentVersion,
}: {
  versions: Versions
  currentVersion: number
  setCurrentVersion: (_: number) => void
}) {
  return (
    <div {...stylex.props(styles.versionListRoot)}>
      {versions.map((change, idx) => (
        <div
          key={change.id}
          {...stylex.props(
            styles.versionListContainer,
            idx === currentVersion && styles.idx,
          )}
          onPointerDown={() => {
            setCurrentVersion(idx)
          }}
        >
          <div {...stylex.props(styles.versionListRow)}>
            <VersionCreatedTimestamp createdAt={change.created_at} />
          </div>
          <div {...stylex.props(styles.versionListRow)}>
            <Avatar avatarURL={change.actor?.avatar_url ?? null} size={20} />
            <div {...stylex.props(styles.versionListText)}>
              {change.actor?.name ?? "User"}
            </div>
          </div>
        </div>
      ))}
    </div>
  )
}
function RecipeVersionDiff({ versions }: { versions: Versions }) {
  const [currentVersion, setCurrentVersion] = useState<number>(0)
  useGlobalEvent({
    keyDown: (e) => {
      switch (e.key) {
        case "ArrowUp":
          // prevent arrow key from moving cursor to start of input
          e.preventDefault()
          setCurrentVersion((s) => clamp(s - 1, 0, versions.length - 1))
          break
        case "ArrowDown":
          // prevent arrow key from moving cursor to end of input
          e.preventDefault()
          setCurrentVersion((s) => clamp(s + 1, 0, versions.length - 1))
          break
      }
    },
  })
  if (versions.length === 0) {
    return (
      <div {...stylex.props(styles.recipeVersionDiffRoot)}>
        No versions found
      </div>
    )
  }
  return (
    <div {...stylex.props(styles.versionDiffLayout)}>
      <VersionList
        currentVersion={currentVersion}
        versions={versions}
        setCurrentVersion={setCurrentVersion}
      />
      <SideBySideDiff currentVersion={currentVersion} versions={versions} />
    </div>
  )
}

export function RecipeVersionModal({
  versions,
  isOpen,
  onOpenChange,
}: {
  versions: Versions
  isOpen: boolean
  onOpenChange: (_: boolean) => void
}) {
  return (
    <Modal
      title={
        <div {...stylex.props(styles.recipeVersionModalContainer)}>
          Version History
        </div>
      }
      isOpen={isOpen}
      full
      onOpenChange={onOpenChange}
    >
      <RecipeVersionDiff versions={versions} />
    </Modal>
  )
}
