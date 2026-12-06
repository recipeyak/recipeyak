--! insert_upload (recipe_id?, profile_id?)
--- CommonInfo's `created` default and `modified` auto_now are set by Django,
--- not the database.
INSERT INTO core_upload (created_by_id, bucket, key, recipe_id, profile_id, content_type, completed, created, modified)
VALUES (:created_by_id, :bucket, :key, :recipe_id, :profile_id, :content_type, false, now(), now())
RETURNING id;

--! complete_upload
--- Also sets the upload as the user's avatar when it's for their profile.
WITH upload AS (
    UPDATE core_upload
    SET completed = true, modified = now()
    WHERE id = :id AND created_by_id = :user_id
    RETURNING id, key, content_type, profile_id
), profile AS (
    UPDATE core_myuser u
    SET profile_upload_id = upload.id, last_updated = current_date
    FROM upload
    WHERE u.id = upload.profile_id
)
SELECT id, key, content_type FROM upload;

--! user_uploads : (background_url?)
--- Uploads the user attached to notes on the team's recipes, newest first,
--- like `filter_uploads(...).exclude(recipe_id=None).exclude(note=None)`.
SELECT
    up.id,
    up.key,
    up.background_url,
    up.content_type,
    up.note_id,
    r.id AS recipe_id,
    r.name AS recipe_name
FROM core_upload up
JOIN core_recipe r ON r.id = up.recipe_id
WHERE up.created_by_id = :user_id
  AND r.team_id = :team_id
  AND up.note_id IS NOT NULL
ORDER BY up.created DESC;
