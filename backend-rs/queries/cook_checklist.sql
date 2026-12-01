--! cook_checklist
--- `filter_cook_checklist(team=team).filter(recipe_id=...)`
SELECT c.ingredient_id, c.checked
FROM recipe_cook_checklist_check c
JOIN core_recipe r ON r.id = c.recipe_id
WHERE c.recipe_id = :recipe_id AND r.team_id = :team_id;
