import * as stylex from "@stylexjs/stylex"
import { RouteComponentProps } from "react-router"
import { Link } from "react-router-dom"

import { Loader } from "@/components/Loader"
import { NavPage } from "@/components/Page"
import { ProfilePageContainer } from "@/pages/profile/Profile.page"
import { Note } from "@/pages/recipe-detail/Notes"
import { useUserCommentsList } from "@/queries/useUserCommentsList"
import { fontSizes, lineHeights } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  heading: {
    fontSize: fontSizes["2xl"],
    lineHeight: lineHeights["2xl"],
  },
  comments: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  comment: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  recipeName: {
    fontSize: fontSizes.lg,
    lineHeight: lineHeights.lg,
  },
})

export function UserCommentsPage(
  props: RouteComponentProps<{ userId: string }>,
) {
  const comments = useUserCommentsList({ id: props.match.params.userId })

  if (comments.isPending) {
    return (
      <NavPage title="Comments">
        <Loader />
      </NavPage>
    )
  }

  if (comments.isError) {
    return (
      <NavPage title="Comments">
        <div>error loading comments</div>
      </NavPage>
    )
  }

  return (
    <ProfilePageContainer userId={props.match.params.userId} title="Comments">
      <span {...stylex.props(styles.heading)}>Comments</span>
      <div {...stylex.props(styles.comments)}>
        {comments.data?.comments.map((comment) => (
          <div key={comment.note.id} {...stylex.props(styles.comment)}>
            <Link
              to={
                recipeURL(comment.recipe.id, comment.recipe.name) +
                `#note-${comment.note.id}`
              }
            >
              <div {...stylex.props(styles.recipeName)}>
                {comment.recipe.name}
              </div>
            </Link>
            <Note
              note={comment.note}
              readonly
              recipeId={comment.recipe.id}
              openImage={() => {}}
            />
          </div>
        ))}
      </div>
    </ProfilePageContainer>
  )
}
