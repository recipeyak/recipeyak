--: Section()

--! last_section_position : (position?)
--- `recipe.section_set.last()`, by the model's `ordering = ["position"]`.
SELECT max("position") AS "position" FROM core_section WHERE recipe_id = :recipe_id;

--! last_ingredient_position : (position?)
--- `recipe.ingredient_set.last()`, by the model's `ordering = ["position"]`.
SELECT max("position") AS "position" FROM core_ingredient WHERE recipe_id = :recipe_id;

--! insert_section : Section
INSERT INTO core_section (recipe_id, title, "position", created, modified)
VALUES (:recipe_id, :title, :position, now(), now())
RETURNING id, recipe_id, title, "position";

--! team_section : Section
--- The team's section, locked for the update.
SELECT s.id, s.recipe_id, s.title, s."position"
FROM core_section s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.id = :id AND r.team_id = :team_id
FOR UPDATE OF s;

--! update_section
UPDATE core_section
SET title = :title, "position" = :position, modified = now()
WHERE id = :id;

--! delete_section
DELETE FROM core_section WHERE id = :id;
