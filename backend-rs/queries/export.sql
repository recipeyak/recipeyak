--! export_recipes (recipe_id?) : (author?, "time"?, source?, tags?)
--- The team's recipes, or one of them. Django has no order; this orders by
--- id.
SELECT id, name, author, "time", source, tags
FROM core_recipe
WHERE team_id = :team_id AND (:recipe_id::int4 IS NULL OR id = :recipe_id)
ORDER BY id;

--! export_ingredients
SELECT recipe_id, quantity, name, description, optional, "position"
FROM core_ingredient
WHERE recipe_id = ANY(:recipe_ids)
ORDER BY recipe_id, "position";

--! export_sections
SELECT recipe_id, title, "position"
FROM core_section
WHERE recipe_id = ANY(:recipe_ids)
ORDER BY recipe_id, "position";

--! export_steps
SELECT recipe_id, text, "position"
FROM core_step
WHERE recipe_id = ANY(:recipe_ids)
ORDER BY recipe_id, "position";

--! bot_recipe : (author?, image_key?)
--- Any recipe, for link previews, which have no session.
SELECT r.id, r.name, r.author, image.key AS image_key
FROM core_recipe r
LEFT JOIN core_upload image ON image.id = r.primary_image_id
WHERE r.id = :id;
