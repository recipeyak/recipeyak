--! insert_recipe_version (actor_id?, created?)
--- `save_recipe_version`'s RecipeHistorical, a copy of the recipe's fields.
INSERT INTO recipe_historical (
    team_id, recipe_id, actor_id, name, author, source, "time", servings,
    archived_at, tags, primary_image_id, created, modified
)
SELECT
    team_id, id, :actor_id, name, author, source, "time", servings,
    archived_at, tags, primary_image_id, coalesce(:created, now()), now()
FROM core_recipe
WHERE id = :recipe_id
RETURNING id;

--! insert_ingredient_versions
--- Ordered like `recipe.ingredient_set.all()`, so ids follow position.
INSERT INTO ingredient_historical (
    ingredient_id, team_id, recipe_historical_id, quantity, name, description,
    "position", optional, created, modified
)
SELECT i.id, r.team_id, :recipe_historical_id, i.quantity, i.name, i.description,
    i."position", i.optional, now(), now()
FROM core_ingredient i
JOIN core_recipe r ON r.id = i.recipe_id
WHERE i.recipe_id = :recipe_id
ORDER BY i."position";

--! insert_section_versions
INSERT INTO section_historical (
    section_id, team_id, recipe_historical_id, title, "position", created, modified
)
SELECT s.id, r.team_id, :recipe_historical_id, s.title, s."position", now(), now()
FROM core_section s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.recipe_id = :recipe_id
ORDER BY s."position";

--! insert_step_versions
INSERT INTO step_historical (
    step_id, team_id, recipe_historical_id, text, "position", created, modified
)
SELECT s.id, r.team_id, :recipe_historical_id, s.text, s."position", now(), now()
FROM core_step s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.recipe_id = :recipe_id
ORDER BY s."position";

--! insert_note_version
--- `save_note_version`, with the ids of the note's current uploads.
INSERT INTO note_historical (note_id, actor_id, text, upload_ids, created, modified)
SELECT
    n.id,
    :actor_id,
    n.text,
    ARRAY(SELECT id FROM core_upload WHERE note_id = n.id ORDER BY id),
    now(),
    now()
FROM core_note n
WHERE n.id = :note_id
RETURNING id;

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
