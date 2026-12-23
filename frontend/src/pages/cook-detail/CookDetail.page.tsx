import { RouteComponentProps } from "react-router"

import { Loader } from "@/components/Loader"
import { Meta } from "@/components/Meta"
import { NavPage } from "@/components/Page"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { CookingFullscreen } from "@/pages/cook-detail/CookingFullscreen"
import { pathCookDetail } from "@/paths"
import { useCookChecklistFetch } from "@/queries/useCookChecklistFetch"
import { PickVariant } from "@/queries/useQueryUtilTypes"
import {
  RecipeFetchResponse as Recipe,
  useRecipeFetch,
} from "@/queries/useRecipeFetch"
import { useRecipeViewCreate } from "@/queries/useRecipeViewCreate"
import { formatImgOpenGraph } from "@/url"
import { useAddSlugToUrl } from "@/useAddSlugToUrl"

type TimelineItem = Recipe["timelineItems"][number]
type Note = PickVariant<TimelineItem, "note">

function isNote(x: TimelineItem): x is Note {
  return x.type === "note"
}

function CookDetailPageInner(props: RouteComponentProps<{ recipeId: string }>) {
  const recipeId = parseInt(props.match.params.recipeId, 10)
  const maybeRecipe = useRecipeFetch({ recipeId })
  useRecipeViewCreate({ recipeId })
  // Fetch in parallel with the recipe so the ingredients render with their
  // checked state on first paint instead of popping in afterwards.
  const checklist = useCookChecklistFetch({ recipeId })
  const myRecipe = maybeRecipe.isSuccess ? maybeRecipe.data : null
  const notes = myRecipe?.timelineItems.filter(isNote) ?? []

  useAddSlugToUrl(
    pathCookDetail({ recipeId: recipeId.toString() }),
    maybeRecipe.data?.name,
  )

  if (maybeRecipe.isPending || checklist.isPending) {
    return <Loader />
  }

  if (maybeRecipe.isError) {
    return <div>recipe not found</div>
  }

  if (checklist.isError) {
    throw checklist.error
  }

  const recipe = maybeRecipe.data

  let recipeTitle = recipe.name
  if (recipe.author) {
    recipeTitle = recipeTitle + ` by ${recipe.author}`
  }

  return (
    <NavPage title={recipe.name}>
      <Meta
        title={recipeTitle}
        image={formatImgOpenGraph(recipe.primaryImage?.url ?? "")}
      />
      <CookingFullscreen
        recipeId={recipe.id}
        recipeName={recipe.name}
        recipeSource={recipe.source}
        ingredients={recipe.ingredients}
        sections={recipe.sections}
        steps={recipe.steps}
        notes={notes}
        checkedIngredients={checklist.data}
      />
    </NavPage>
  )
}

export function CookDetailPage(
  props: RouteComponentProps<{ recipeId: string }>,
) {
  const recipeId = parseInt(props.match.params.recipeId, 10)

  return (
    <TeamChannelProvider kind="recipe" id={recipeId}>
      <TeamChannelProvider kind="cookChecklist" id={recipeId}>
        <CookDetailPageInner {...props} />
      </TeamChannelProvider>
    </TeamChannelProvider>
  )
}
