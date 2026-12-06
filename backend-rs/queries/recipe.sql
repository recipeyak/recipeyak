--! recipe_exists
--- `filter_recipes(team=team).filter(id=...)`
SELECT EXISTS (SELECT 1 FROM core_recipe WHERE id = :id AND team_id = :team_id);

--: RecipeDetail(author?, source?, time?, servings?, archived_at?, tags?, scrape_id?, image_id?, image_key?, image_background_url?, image_content_type?, image_created_by_id?, image_created_by_name?, image_recipe_source?)

--! recipe_detail : RecipeDetail
--- `filter_recipe_or_404`, with the primary image `serialize_upload` needs.
SELECT
    r.id,
    r.name,
    r.author,
    r.source,
    r."time",
    r.servings,
    r.created,
    r.modified,
    r.archived_at,
    r.tags,
    r.scrape_id,
    image.id AS image_id,
    image.key AS image_key,
    image.background_url AS image_background_url,
    image.content_type AS image_content_type,
    image.created_by_id AS image_created_by_id,
    image_creator.name AS image_created_by_name,
    image_recipe.source AS image_recipe_source
FROM core_recipe r
LEFT JOIN core_upload image ON image.id = r.primary_image_id
LEFT JOIN core_myuser image_creator ON image_creator.id = image.created_by_id
LEFT JOIN core_recipe image_recipe ON image_recipe.id = image.recipe_id
WHERE r.id = :id AND r.team_id = :team_id;

--! recipe_ingredients
--- The model's `ordering = ["position"]`.
SELECT id, quantity, name, description, "position", optional
FROM core_ingredient
WHERE recipe_id = :recipe_id
ORDER BY "position";

--! recipe_steps
--- The model's `ordering = ["position"]`.
SELECT id, text, "position"
FROM core_step
WHERE recipe_id = :recipe_id
ORDER BY "position";

--! recipe_sections
--- The model's `ordering = ["position"]`.
SELECT id, title, "position"
FROM core_section
WHERE recipe_id = :recipe_id
ORDER BY "position";

--: RecipeTimelineEvent(created_by_id?, created_by_name?, created_by_email?, created_by_profile_key?)

--! recipe_timeline_events : RecipeTimelineEvent
--- The model's `ordering = ["-created"]`. `IGNORED_TIMELINE_EVENTS` are
--- filtered out in Rust, like the serializer does.
SELECT
    e.id,
    e.action,
    e.created,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM timeline_event e
LEFT JOIN core_myuser u ON u.id = e.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE e.recipe_id = :recipe_id
ORDER BY e.created DESC;

--! recipe_recent_schedules
--- The model's `ordering = ["-on"]`.
SELECT id, "on"
FROM core_scheduledrecipe
WHERE recipe_id = :recipe_id
  AND calendar_id = :calendar_id
  AND "on" >= :start
  AND "on" <= :end
ORDER BY "on" DESC;

--! recipe_schedules
--- Every ScheduledRecipe of the recipe in its team, on any calendar. The
--- model's `ordering = ["-on"]`.
SELECT s.id, s."on"
FROM core_scheduledrecipe s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.recipe_id = :recipe_id AND s.team_id = r.team_id
ORDER BY s."on" DESC;

--! recipe_is_favorite
SELECT EXISTS (
    SELECT 1 FROM recipe_favorite WHERE recipe_id = :recipe_id AND user_id = :user_id
);
