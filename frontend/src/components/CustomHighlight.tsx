import * as stylex from "@stylexjs/stylex"
import { Hit } from "instantsearch.js"
import { get } from "lodash-es"
import { Highlight } from "react-instantsearch"

const styles = stylex.create({
  highlighted: {
    fontWeight: 700,
  },
})

export function CustomHighlight(props: {
  hit: Omit<Hit, "__position">
  attribute: string
}) {
  const hasHighlight = get(props.hit?._highlightResult, props.attribute) != null
  if (!hasHighlight) {
    return <>{get(props.hit, props.attribute) ?? ""}</>
  }
  return (
    <Highlight
      // NOTE: Types say it needs __position but it doesn't
      // oxlint-disable-next-line typescript/consistent-type-assertions
      hit={props.hit as Hit}
      attribute={props.attribute}
      // replace default <mark/> attribute with span to remove yellow highlight.
      highlightedTagName="span"
      classNames={{
        highlighted: stylex.props(styles.highlighted).className,
      }}
    />
  )
}
