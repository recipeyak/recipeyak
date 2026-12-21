--! export_recipes (recipe_id?) : (author?, "time"?, source?, tags?)
--- The team's recipes, or one of them, with blanks as NULL. Django has no
--- order; this orders by id.
SELECT
  id,
  name,
  NULLIF(author, '') AS author,
  NULLIF("time", '') AS "time",
  NULLIF(source, '') AS source,
  NULLIF(tags, '{}') AS tags
FROM core_recipe
WHERE team_id = :team_id AND (:recipe_id::int4 IS NULL OR id = :recipe_id)
ORDER BY id;

--! export_items : (quantity?, name?, description?, optional?, section?)
--- Ingredients and sections together, by position compared by code point
--- like Python, ingredients first on a tie.
SELECT recipe_id, quantity, name, description, optional, section
FROM (
  SELECT recipe_id, quantity, name, description, optional, NULL AS section, "position", 0 AS kind, id
  FROM core_ingredient
  WHERE recipe_id = ANY(:recipe_ids)
  UNION ALL
  SELECT recipe_id, NULL, NULL, NULL, NULL, title, "position", 1, id
  FROM core_section
  WHERE recipe_id = ANY(:recipe_ids)
) items
ORDER BY recipe_id, "position" COLLATE "C", kind, id;

--! export_steps
SELECT recipe_id, text
FROM core_step
WHERE recipe_id = ANY(:recipe_ids)
ORDER BY recipe_id, "position" COLLATE "C", id;

--! bot_recipe : (author?, image_key?)
--- Any recipe, for link previews, which have no session.
SELECT r.id, r.name, r.author, image.key AS image_key
FROM core_recipe r
LEFT JOIN core_upload image ON image.id = r.primary_image_id
WHERE r.id = :id;
