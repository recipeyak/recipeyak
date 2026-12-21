--: Section()

--! recipe_team : (team_id?)
--- The recipe's team, for `has_recipe_access`.
SELECT team_id FROM core_recipe WHERE id = :id;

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

--: SectionWithTeam(team_id?)

--! section_with_team : SectionWithTeam
--- `get_object_or_404(Section, pk=...)`, with its recipe's team for
--- `has_recipe_access`. Locked for the update.
SELECT s.id, s.recipe_id, s.title, s."position", r.team_id
FROM core_section s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.id = :id
FOR UPDATE OF s;

--! update_section
UPDATE core_section
SET title = :title, "position" = :position, modified = now()
WHERE id = :id;

--! delete_section
DELETE FROM core_section WHERE id = :id;
