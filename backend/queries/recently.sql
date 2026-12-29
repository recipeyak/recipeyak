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

--: RecentlyCreatedRecipe(author?, archived_at?, image_id?, image_key?, image_background_url?, created_by_id?, created_by_name?, created_by_email?, created_by_profile_key?)

--! recently_created_recipes : RecentlyCreatedRecipe
--- The team's 6 newest recipes, with who created them from their `created`
--- timeline event. Django errors if there's more than one; this takes the
--- first.
SELECT
    r.id,
    r.name,
    r.author,
    r.archived_at,
    image.id AS image_id,
    image.key AS image_key,
    image.background_url AS image_background_url,
    creator.id AS created_by_id,
    creator.name AS created_by_name,
    creator.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_recipe r
LEFT JOIN core_upload image ON image.id = r.primary_image_id
LEFT JOIN LATERAL (
    SELECT u.*
    FROM timeline_event e
    JOIN core_myuser u ON u.id = e.created_by_id
    WHERE e.recipe_id = r.id AND e.action = 'created'
    ORDER BY e.created
    LIMIT 1
) creator ON true
LEFT JOIN core_upload profile ON profile.id = creator.profile_upload_id
WHERE r.team_id = :team_id
ORDER BY r.created DESC
LIMIT 6;
