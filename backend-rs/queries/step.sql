--: Step()

--! insert_step : Step
INSERT INTO core_step (recipe_id, text, "position", created, modified)
VALUES (:recipe_id, :text, :position, now(), now())
RETURNING id, recipe_id, text, "position";

--! team_step : Step
--- `filter_steps(team=team).get(pk=...)`, locked for the update.
SELECT s.id, s.recipe_id, s.text, s."position"
FROM core_step s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.id = :id AND r.team_id = :team_id
FOR UPDATE OF s;

--! update_step
UPDATE core_step
SET text = :text, "position" = :position, modified = now()
WHERE id = :id;

--! delete_step
DELETE FROM core_step WHERE id = :id;
