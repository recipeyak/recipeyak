--: Ingredient()

--! insert_ingredient : Ingredient
INSERT INTO core_ingredient (recipe_id, quantity, name, description, "position", optional, created, modified)
VALUES (:recipe_id, :quantity, :name, :description, :position, :optional, now(), now())
RETURNING id, recipe_id, quantity, name, description, "position", optional;

--! team_ingredient : Ingredient
--- `filter_ingredients(team=team).get(pk=...)`, locked for the update.
SELECT i.id, i.recipe_id, i.quantity, i.name, i.description, i."position", i.optional
FROM core_ingredient i
JOIN core_recipe r ON r.id = i.recipe_id
WHERE i.id = :id AND r.team_id = :team_id
FOR UPDATE OF i;

--! update_ingredient
UPDATE core_ingredient
SET
    quantity = :quantity,
    name = :name,
    description = :description,
    "position" = :position,
    optional = :optional,
    modified = now()
WHERE id = :id;

--! delete_ingredient
--- Deletes its cook checklist checks too, which cascade in Django.
WITH checks AS (
    DELETE FROM recipe_cook_checklist_check WHERE ingredient_id = :id
)
DELETE FROM core_ingredient WHERE id = :id;
