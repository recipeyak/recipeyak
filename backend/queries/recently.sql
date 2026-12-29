--: RecentlyViewedRecipe(author?, archived_at?, image_id?, image_key?, image_background_url?)

--! recently_viewed_recipes : RecentlyViewedRecipe
--- The user's 6 most recently viewed recipes in the team.
SELECT
    r.id,
    r.name,
    r.author,
    r.archived_at,
    image.id AS image_id,
    image.key AS image_key,
    image.background_url AS image_background_url
FROM recipe_view rv
JOIN core_recipe r ON r.id = rv.recipe_id
LEFT JOIN core_upload image ON image.id = r.primary_image_id
WHERE rv.user_id = :user_id AND r.team_id = :team_id
ORDER BY rv.last_visited_at DESC
LIMIT 6;
