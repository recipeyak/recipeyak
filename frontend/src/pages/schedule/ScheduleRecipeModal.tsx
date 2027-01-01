import { Hit } from "@algolia/client-search"
import * as stylex from "@stylexjs/stylex"
import { useState } from "react"
import { useFocusVisible } from "react-aria"
import {
  ComboBox,
  Group,
  Input,
  Label,
  ListBox,
  ListBoxItem,
  ListBoxItemProps,
  Popover,
} from "react-aria-components"

import { Button } from "@/components/Buttons"
import { CustomHighlight } from "@/components/CustomHighlight"
import { DateInput } from "@/components/DateInput"
import { Image } from "@/components/Image"
import { Modal } from "@/components/Modal"
import { toISODateString } from "@/date"
import { useScheduleRecipeCreate } from "@/queries/useScheduledRecipeCreate"
import { useSearchRecipes } from "@/queries/useSearchRecipes"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    width: "100%",
  },
  label: {
    cursor: "default",
    fontWeight: 500,
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  recipeSelectRoot: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
    gap: "0.25rem",
  },
  group: {
    display: "flex",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
  },
  input: {
    width: "100%",
    flexGrow: 1,
    flexShrink: 1,
    flexBasis: "0%",
    borderRadius: "0.375rem",
    borderStyle: "none",
    backgroundColor: "transparent",
    paddingInline: "0.75rem",
    paddingBlock: "0.5rem",
    fontSize: "1rem",
    lineHeight: "1.25rem",
    color: colors.text,
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "-1px",
    "::placeholder": { color: colors.inputPlaceholder },
  },
  focusVisible: {
    outlineColor: {
      default: "transparent",
      ":focus-within": "rgb(47,129,247)",
    },
  },
  button: {
    display: "flex",
    alignItems: "center",
    borderTopLeftRadius: 0,
    borderBottomLeftRadius: 0,
    borderTopRightRadius: "0.375rem",
    borderBottomRightRadius: "0.375rem",
    borderTopWidth: 0,
    borderRightWidth: 0,
    borderBottomWidth: 0,
    borderLeftWidth: "1px",
    borderStyle: "solid",
    paddingInline: "0.75rem",
  },
  popover: {
    width: "var(--trigger-width)",
    overflow: "auto",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    fontSize: "1rem",
    lineHeight: "1.5rem",
    boxShadow:
      "0 0 0 0px #fff, 0 0 0 calc(1px + 0px) rgba(0, 0, 0, 0.05), 0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -4px rgba(0, 0, 0, 0.1)",
  },
  listBox: {
    maxHeight: "375px",
    padding: "0.25rem",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  userItemRoot: {
    display: "flex",
    cursor: "default",
    userSelect: "none",
    alignItems: "center",
    gap: "0.5rem",
    padding: "0.25rem",
  },
  text: {
    display: "flex",
    flexGrow: 1,
    flexShrink: 1,
    flexBasis: "0%",
    alignItems: "center",
    gap: "0.75rem",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    fontWeight: 400,
  },
  userItemFocusVisible: {
    borderRadius: "0.375rem",
    outlineStyle: "solid",
    outlineWidth: "3px",
    outlineColor: "rgb(47,129,247)",
  },
  userItemText: {
    display: "flex",
    width: "1.25rem",
    alignItems: "center",
  },
  recipeItemRoot: {
    display: "flex",
    cursor: "pointer",
    alignItems: "center",
    gap: "0.5rem",
  },
  container: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
  },
  archived: {
    textDecorationLine: "line-through",
  },
  recipeItemContainer: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
  },
  form: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
    alignItems: "flex-start",
    gap: "0.5rem",
  },
  scheduleRecipeModalLabel: {
    fontWeight: 500,
  },
  scheduleRecipeModalRow: {
    marginTop: "auto",
    display: "flex",
    width: "100%",
    alignItems: "center",
    gap: "0.5rem",
  },
  scheduleRecipeModalButton: {
    flexGrow: 1,
  },
  scheduleRecipeModalText: {
    color: "#fb7185",
  },
})

const CheckIcon = () => (
  <svg
    xmlns="http://www.w3.org/2000/svg"
    width="24"
    height="24"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
  >
    <path d="M20 6 9 17l-5-5" />
  </svg>
)

function RecipeSelect({
  onSelect,
  value,
}: {
  onSelect: (_: RecipeSearchItemSelection | undefined) => void
  value: RecipeSearchItemSelection | undefined
}) {
  const [query, setQuery] = useState("")
  const { data } = useSearchRecipes({ query })
  const hits = data?.hits ?? []
  const { isFocusVisible } = useFocusVisible()

  if (value != null) {
    return (
      <div {...stylex.props(styles.root)}>
        <label {...stylex.props(styles.label)}>Recipe</label>
        <div {...stylex.props(styles.row)}>
          <RecipeItem
            key={value.id}
            sources={value.primary_image}
            archived={value.archived_at != null}
            name={value.name}
            author={value.author ?? ""}
          />
          <Button
            size="small"
            onClick={() => {
              onSelect(undefined)
            }}
          >
            Change
          </Button>
        </div>
      </div>
    )
  }

  return (
    <ComboBox
      {...stylex.props(styles.recipeSelectRoot)}
      inputValue={query}
      onInputChange={setQuery}
      items={hits}
      menuTrigger="focus"
      onSelectionChange={(key) => {
        const item = hits.find((x) => x.id === key)
        onSelect(item)
      }}
    >
      <Label {...stylex.props(styles.label)}>Recipe</Label>

      <Group {...stylex.props(styles.group)}>
        <Input
          className={() =>
            stylex.props(styles.input, isFocusVisible && styles.focusVisible)
              .className ?? ""
          }
          placeholder={"search recipes"}
        />
        <Button xstyle={styles.button}>▼</Button>
      </Group>
      <Popover {...stylex.props(styles.popover)}>
        <ListBox<(typeof hits)[number]> {...stylex.props(styles.listBox)}>
          {(hit) => {
            return (
              <UserItem textValue={hit.name}>
                <RecipeItem
                  key={hit.id}
                  sources={hit.primary_image}
                  archived={hit.archived_at != null}
                  hit={hit}
                  name={hit.name}
                  author={hit.author ?? ""}
                />
              </UserItem>
            )
          }}
        </ListBox>
      </Popover>
    </ComboBox>
  )
}

function UserItem(props: ListBoxItemProps & { children: React.ReactNode }) {
  return (
    <ListBoxItem {...props} {...stylex.props(styles.userItemRoot)}>
      {({ isSelected, isFocusVisible }) => {
        return (
          <>
            <span
              {...stylex.props(
                styles.text,
                isFocusVisible && styles.userItemFocusVisible,
              )}
            >
              {props.children}
            </span>
            {isSelected && (
              <span {...stylex.props(styles.userItemText)}>
                <CheckIcon />
              </span>
            )}
          </>
        )
      }}
    </ListBoxItem>
  )
}

function RecipeItem({
  sources,
  name,
  author,
  archived,
  onClick,
  hit,
}: {
  sources: {
    readonly url: string
    readonly background_url: string | null
  } | null
  name: string
  author: string
  archived: boolean
  onClick?: () => void
  hit?: Hit<{}>
}) {
  return (
    <div
      {...stylex.props(styles.recipeItemRoot)}
      onClick={onClick}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          onClick?.()
        }
      }}
    >
      <Image
        size="small"
        sources={
          sources
            ? { backgroundUrl: sources.background_url, url: sources.url }
            : null
        }
        height={40}
        rounded
        grayscale={archived}
        width={40}
      />
      <div>
        <div {...stylex.props(styles.container, archived && styles.archived)}>
          {hit ? <CustomHighlight hit={hit} attribute="name" /> : name}
        </div>
        <div {...stylex.props(styles.recipeItemContainer)}>
          {hit ? <CustomHighlight hit={hit} attribute="author" /> : author}
        </div>
      </div>
    </div>
  )
}

type RecipeSearchItem = {
  readonly id: number
  readonly name: string
  readonly author: string | null
  readonly archived_at: string | null
  readonly primary_image: {
    readonly url: string
    readonly background_url: string | null
  } | null
}

type RecipeSearchItemSelection = Pick<
  RecipeSearchItem,
  "id" | "name" | "primary_image" | "author" | "archived_at"
>

export function ScheduleRecipeModal({
  isOpen,
  onOpenChange,
  defaultValue,
}: {
  isOpen?: boolean
  onOpenChange?: (_: boolean) => void
  defaultValue?: string
}) {
  const [isoDate, setIsoDate] = useState(
    defaultValue ?? toISODateString(new Date()),
  )
  const [formError, setFormError] = useState("")
  const handleDateChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setFormError("")
    setIsoDate(e.target.value)
  }
  const [selectedItem, setSelectedItem] = useState<RecipeSearchItemSelection>()
  const scheduledRecipeCreate = useScheduleRecipeCreate()

  return (
    <Modal
      title="Schedule a Recipe"
      isOpen={isOpen}
      onOpenChange={onOpenChange}
      children={({ close }) => (
        <form
          {...stylex.props(styles.form)}
          onSubmit={(e) => {
            e.preventDefault()
            if (selectedItem == null) {
              setFormError("Please select a recipe to schedule.")
              return
            }
            scheduledRecipeCreate.mutate({
              recipeID: selectedItem.id,
              recipeName: selectedItem.name,
              on: isoDate,
            })
            close()
            setFormError("")
            setIsoDate("")
            setSelectedItem(undefined)
          }}
        >
          <RecipeSelect onSelect={setSelectedItem} value={selectedItem} />

          <label {...stylex.props(styles.recipeSelectRoot)}>
            <label
              {...stylex.props(styles.scheduleRecipeModalLabel)}
              htmlFor="schedule-data"
            >
              Date
            </label>
            <DateInput
              id="schedule-data"
              value={isoDate}
              onChange={handleDateChange}
            />
          </label>

          <div {...stylex.props(styles.scheduleRecipeModalRow)}>
            <Button
              xstyle={styles.scheduleRecipeModalButton}
              variant="primary"
              type="submit"
            >
              Schedule
            </Button>
          </div>
          {formError && (
            <div {...stylex.props(styles.scheduleRecipeModalText)}>
              {formError}
            </div>
          )}
        </form>
      )}
    />
  )
}
