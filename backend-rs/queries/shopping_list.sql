--! shopping_list_recipes
--- The pinned calendar's scheduled recipes in the date range, by the model's
--- `ordering = ["-on"]`, then by id where Django's order is arbitrary.
SELECT s.id, s.recipe_id, r.name AS recipe_name
FROM core_scheduledrecipe s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.team_id = :team_id
  AND s.calendar_id = :calendar_id
  AND s."on" >= :start
  AND s."on" <= :end
ORDER BY s."on" DESC, s.id;

--! shopping_list_ingredients
--- The recipes' ingredients, each recipe's in the model's
--- `ordering = ["position"]`.
SELECT recipe_id, quantity, name
FROM core_ingredient
WHERE recipe_id = ANY(:recipe_ids)
ORDER BY recipe_id, "position";

--! insert_shopping_list
--- Django saves each shopping list it serves. It passes the JSON as a string
--- to the JSONField, so the stored value is a JSON string of the JSON.
INSERT INTO core_shoppinglist (ingredients, created, modified)
VALUES (to_jsonb(:ingredients::text), now(), now());
