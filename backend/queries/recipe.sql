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

--: RecipeForUpdate(author?, source?, time?, servings?, archived_at?, tags?, primary_image_id?)

--! recipe_for_update : RecipeForUpdate
--- `filter_recipe_or_404`, locked so concurrent updates don't lose changes.
SELECT id, name, author, source, "time", servings, archived_at, tags, primary_image_id
FROM core_recipe
WHERE id = :id AND team_id = :team_id
FOR UPDATE;

--! team_recipe : (primary_image_id?)
--- `filter_recipe_or_404`, with what notes need to mark their primary image.
SELECT id, primary_image_id
FROM core_recipe
WHERE id = :id AND team_id = :team_id;

--! update_recipe (author?, source?, time?, servings?, archived_at?, tags?, primary_image_id?)
--- `recipe.save()`, which writes every field.
UPDATE core_recipe
SET
    name = :name,
    author = :author,
    source = :source,
    "time" = :time,
    servings = :servings,
    archived_at = :archived_at,
    tags = :tags,
    primary_image_id = :primary_image_id,
    modified = now()
WHERE id = :id;

--! recipe_upload_exists
--- `Upload.objects.filter(recipe=recipe, id=...)`
SELECT EXISTS (SELECT 1 FROM core_upload WHERE id = :id AND recipe_id = :recipe_id);

--! insert_recipe_changes
--- `RecipeChange`s, one per element of the arrays.
INSERT INTO core_recipechange (recipe_id, actor_id, before, after, change_type, created, modified)
SELECT :recipe_id, :actor_id, change.before, change.after, change.change_type, now(), now()
FROM unnest(:befores::text[], :afters::text[], :change_types::text[])
    AS change(before, after, change_type);

--! insert_timeline_event (upload_id?)
INSERT INTO timeline_event (action, created_by_id, recipe_id, upload_id, created, modified)
VALUES (:action, :created_by_id, :recipe_id, :upload_id, now(), now());

--! add_favorite
--- `RecipeFavorite.objects.get_or_create`
INSERT INTO recipe_favorite (recipe_id, user_id, created, modified)
VALUES (:recipe_id, :user_id, now(), now())
ON CONFLICT ON CONSTRAINT recipe_user_uniq DO NOTHING;

--! remove_favorite
DELETE FROM recipe_favorite WHERE recipe_id = :recipe_id AND user_id = :user_id;

--! delete_recipes
--- `recipe.delete()` for each of the team's recipes in `ids`. The foreign keys don't cascade in the database, so
--- this does what Django's collector does: delete the rows that cascade and
--- null the ones that are `SET_NULL`. They're deferred, so order doesn't
--- matter. Returns the ids deleted, leaving out recipes not on the team.
WITH recipe AS (
    SELECT id FROM core_recipe WHERE id = ANY(:ids) AND team_id = :team_id
),
notes AS (
    SELECT n.id FROM core_note n JOIN recipe ON recipe.id = n.recipe_id
),
versions AS (
    SELECT h.id FROM recipe_historical h JOIN recipe ON recipe.id = h.recipe_id
),
schedules AS (
    SELECT s.id FROM core_scheduledrecipe s JOIN recipe ON recipe.id = s.recipe_id
),
checks AS (
    DELETE FROM recipe_cook_checklist_check c
    WHERE c.recipe_id IN (SELECT id FROM recipe)
       OR c.ingredient_id IN (
           SELECT i.id FROM core_ingredient i JOIN recipe ON recipe.id = i.recipe_id
       )
),
ingredients AS (
    DELETE FROM core_ingredient WHERE recipe_id IN (SELECT id FROM recipe)
),
steps AS (
    DELETE FROM core_step WHERE recipe_id IN (SELECT id FROM recipe)
),
sections AS (
    DELETE FROM core_section WHERE recipe_id IN (SELECT id FROM recipe)
),
reactions AS (
    DELETE FROM core_reaction WHERE note_id IN (SELECT id FROM notes)
),
note_versions AS (
    DELETE FROM note_historical WHERE note_id IN (SELECT id FROM notes)
),
deleted_notes AS (
    DELETE FROM core_note WHERE id IN (SELECT id FROM notes)
),
ingredient_versions AS (
    DELETE FROM ingredient_historical WHERE recipe_historical_id IN (SELECT id FROM versions)
),
section_versions AS (
    DELETE FROM section_historical WHERE recipe_historical_id IN (SELECT id FROM versions)
),
step_versions AS (
    DELETE FROM step_historical WHERE recipe_historical_id IN (SELECT id FROM versions)
),
recipe_versions AS (
    DELETE FROM recipe_historical WHERE id IN (SELECT id FROM versions)
),
schedule_events AS (
    DELETE FROM schedule_event WHERE scheduled_recipe_id IN (SELECT id FROM schedules)
),
scheduled_recipes AS (
    DELETE FROM core_scheduledrecipe WHERE id IN (SELECT id FROM schedules)
),
timeline_events AS (
    DELETE FROM timeline_event WHERE recipe_id IN (SELECT id FROM recipe)
),
views AS (
    DELETE FROM recipe_view WHERE recipe_id IN (SELECT id FROM recipe)
),
changes AS (
    UPDATE core_recipechange SET recipe_id = NULL WHERE recipe_id IN (SELECT id FROM recipe)
),
favorites AS (
    UPDATE recipe_favorite SET recipe_id = NULL WHERE recipe_id IN (SELECT id FROM recipe)
),
-- An upload can be on the recipe and on one of its notes.
uploads AS (
    UPDATE core_upload
    SET
        recipe_id = CASE WHEN recipe_id IN (SELECT id FROM recipe) THEN NULL ELSE recipe_id END,
        note_id = CASE WHEN note_id IN (SELECT id FROM notes) THEN NULL ELSE note_id END
    WHERE recipe_id IN (SELECT id FROM recipe) OR note_id IN (SELECT id FROM notes)
)
DELETE FROM core_recipe WHERE id IN (SELECT id FROM recipe)
RETURNING id;

--! record_recipe_view
--- Counts a view at most once an hour.
INSERT INTO recipe_view (recipe_id, user_id, last_visited_at, count, created, modified)
VALUES (:recipe_id, :user_id, now(), 1, now(), now())
ON CONFLICT ON CONSTRAINT one_user_view_row_per_recipe
DO UPDATE SET
    last_visited_at =
        CASE WHEN recipe_view.last_visited_at < now() - '1 hour'::interval THEN
            now()
        ELSE
            recipe_view.last_visited_at
        END,
    count =
        CASE WHEN recipe_view.last_visited_at < now() - '1 hour'::interval THEN
            recipe_view.count + 1
        ELSE
            recipe_view.count
        END;

--! recipe_id_by_source
--- The recipe that was already imported from this URL.
SELECT id FROM core_recipe WHERE team_id = :team_id AND source = :source ORDER BY id LIMIT 1;

--! insert_recipe (author?, source?, time?, servings?, scrape_id?)
INSERT INTO core_recipe (team_id, name, author, source, "time", servings, scrape_id, created, modified)
VALUES (:team_id, :name, :author, :source, :time, :servings, :scrape_id, now(), now())
RETURNING id;

--! insert_scrape
INSERT INTO scrape (html, url, duration_sec, parsed, created, modified)
VALUES (:html, :url, :duration_sec, :parsed::text::jsonb, now(), now())
RETURNING id;

--! insert_primary_image
--- An image that's already been uploaded, as the recipe's primary image.
WITH upload AS (
    INSERT INTO core_upload (scraped_by_id, bucket, key, recipe_id, content_type, completed, created, modified)
    VALUES (:scraped_by_id, :bucket, :key, :recipe_id, :content_type, true, now(), now())
    RETURNING id
)
UPDATE core_recipe
SET primary_image_id = upload.id
FROM upload
WHERE core_recipe.id = :recipe_id;

--! insert_ingredients
INSERT INTO core_ingredient (recipe_id, quantity, name, description, "position", optional, created, modified)
SELECT :recipe_id, quantity, name, description, "position", optional, now(), now()
FROM unnest(:quantities::text[], :names::text[], :descriptions::text[], :positions::text[], :optionals::bool[])
    AS ingredient(quantity, name, description, "position", optional);

--! insert_sections
INSERT INTO core_section (recipe_id, title, "position", created, modified)
SELECT :recipe_id, title, "position", now(), now()
FROM unnest(:titles::text[], :positions::text[]) AS section(title, "position");

--! insert_steps
INSERT INTO core_step (recipe_id, text, "position", created, modified)
SELECT :recipe_id, text, "position", now(), now()
FROM unnest(:texts::text[], :positions::text[]) AS step(text, "position");
