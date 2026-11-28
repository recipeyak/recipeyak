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
