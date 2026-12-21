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

--: RecipeNote(created_by_name?, created_by_profile_key?)

--! recipe_notes : RecipeNote
--- The model's `ordering = ["-created"]`.
SELECT
    n.id,
    n.text,
    n.created,
    n.modified,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_note n
JOIN core_myuser u ON u.id = n.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE n.recipe_id = :recipe_id
ORDER BY n.created DESC;

--: RecipeNoteUpload(background_url?)

--! recipe_note_uploads : RecipeNoteUpload
--- Uploads have no default ordering, so this uses the id to be stable.
SELECT up.id, up.note_id, up.key, up.background_url, up.content_type
FROM core_upload up
JOIN core_note n ON n.id = up.note_id
WHERE n.recipe_id = :recipe_id
ORDER BY up.id;

--: RecipeNoteReaction(created_by_name?, created_by_profile_key?)

--! recipe_note_reactions : RecipeNoteReaction
--- The model's `ordering = ["-created"]`.
SELECT
    re.id,
    re.emoji,
    re.note_id,
    re.created,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_reaction re
JOIN core_note n ON n.id = re.note_id
JOIN core_myuser u ON u.id = re.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE n.recipe_id = :recipe_id
ORDER BY re.created DESC;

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

--! recipe_versions
--- Ported from `serializers.recipe._get_versions`, which builds each version
--- as JSON. `:storage_url` replaces its hardcoded images-cdn.recipeyak.com/.
SELECT
  json_object(
    'id': recipe_historical.id,
    'created_at': recipe_historical.created,
    'actor': (
      SELECT json_object(
        'id': id,
        'name': coalesce(name, email),
        'avatar_url': coalesce(
          (
            SELECT :storage_url || key
            FROM core_upload
            WHERE core_myuser.profile_upload_id = core_upload.id
          ),
          '/avatar/' || md5(core_myuser.email) || '?d=identicon&r=g'
        )
      )
      FROM core_myuser
      WHERE core_myuser.id = recipe_historical.actor_id
    ),
    'name': recipe_historical.name,
    'author': recipe_historical.author,
    'source': recipe_historical.source,
    'time': recipe_historical.time,
    'servings': recipe_historical.servings,
    'archived_at': recipe_historical.archived_at,
    'tags': recipe_historical.tags,
    'primary_image': (
      SELECT json_object(
        'id': core_upload.id,
        'url': :storage_url || key,
        'backgroundUrl': background_url
      )
      FROM core_upload
      WHERE core_upload.id = recipe_historical.primary_image_id
    ),
    'ingredients': (
      SELECT coalesce(json_agg(ingredient), '[]'::json)
      FROM (
        SELECT ingredient
        FROM (
          SELECT
            json_object(
              'id': ingredient_id,
              'type': 'ingredient',
              'description': description,
              'quantity': quantity,
              'name': name,
              'position': position,
              'optional': optional
            ) AS ingredient
          FROM ingredient_historical
          WHERE ingredient_historical.recipe_historical_id = recipe_historical.id
          UNION ALL (
            SELECT
              json_object(
                'id': section_id,
                'type': 'section',
                'title': title,
                'position': position
              ) AS ingredient
            FROM section_historical
            WHERE section_historical.recipe_historical_id = recipe_historical.id
          )
        ) all_ingredients
        ORDER BY (ingredient->'position')::text ASC
      ) sub
    ),
    'steps': (
      SELECT coalesce(json_agg(step), '[]'::json)
      FROM (
        SELECT
          json_object(
            'id': step_id,
            'text': text,
            'position': position
          ) AS step
        FROM step_historical
        WHERE step_historical.recipe_historical_id = recipe_historical.id
        ORDER BY position ASC
      ) sub
    )
  )::text AS version
FROM recipe_historical
WHERE recipe_historical.recipe_id = :recipe_id
ORDER BY recipe_historical.created DESC;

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
