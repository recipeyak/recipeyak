--: Note(created_by_name?, created_by_profile_key?)

--! recipe_notes : Note
--- The recipe's notes. The model's `ordering = ["-created"]`.
SELECT
    n.id,
    n.text,
    n.created,
    n.modified,
    n.recipe_id,
    r.name AS recipe_name,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_note n
JOIN core_recipe r ON r.id = n.recipe_id
JOIN core_myuser u ON u.id = n.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE n.recipe_id = :recipe_id
ORDER BY n.created DESC;

--! user_notes : Note
--- Notes the user wrote on the team's recipes, newest first, like
--- `filter_notes(team=team).filter(created_by=user_id)`.
SELECT
    n.id,
    n.text,
    n.created,
    n.modified,
    n.recipe_id,
    r.name AS recipe_name,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_note n
JOIN core_recipe r ON r.id = n.recipe_id
JOIN core_myuser u ON u.id = n.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE n.created_by_id = :user_id AND r.team_id = :team_id
ORDER BY n.created DESC;

--: NoteUpload(background_url?)

--! note_uploads : NoteUpload
--- The notes' uploads. Uploads have no default ordering, so this uses the id
--- to be stable.
SELECT id, note_id, key, background_url, content_type
FROM core_upload
WHERE note_id = ANY(:note_ids)
ORDER BY id;

--: NoteReaction(created_by_name?, created_by_profile_key?)

--! note_reactions : NoteReaction
--- The notes' reactions. The model's `ordering = ["-created"]`.
SELECT
    re.id,
    re.emoji,
    re.note_id,
    re.created,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_reaction re
JOIN core_myuser u ON u.id = re.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE re.note_id = ANY(:note_ids)
ORDER BY re.created DESC;

--! note : Note
--- A note for `serialize_note`.
SELECT
    n.id,
    n.text,
    n.created,
    n.modified,
    n.recipe_id,
    r.name AS recipe_name,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_note n
JOIN core_recipe r ON r.id = n.recipe_id
JOIN core_myuser u ON u.id = n.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE n.id = :id;

--: TeamNote(primary_image_id?)

--! team_note : TeamNote
--- `filter_notes(team=team).get(pk=...)`, with the recipe's primary image
--- for `serialize_note`.
SELECT n.id, n.created_by_id, n.recipe_id, r.primary_image_id
FROM core_note n
JOIN core_recipe r ON r.id = n.recipe_id
WHERE n.id = :id AND r.team_id = :team_id;

--! insert_note
INSERT INTO core_note (text, created_by_id, last_modified_by_id, recipe_id, created, modified)
VALUES (:text, :user_id, :user_id, :recipe_id, now(), now())
RETURNING id;

--! update_note_text
UPDATE core_note SET text = :text, modified = now() WHERE id = :id;

--! touch_note
--- `note.save()` with nothing changed.
UPDATE core_note SET modified = now() WHERE id = :id;

--! attach_uploads
--- Only the user's own uploads. Like `QuerySet.update`, this doesn't touch
--- `modified`.
UPDATE core_upload
SET note_id = :note_id
WHERE id = ANY(:upload_ids) AND created_by_id = :user_id;

--! detach_uploads
UPDATE core_upload SET note_id = NULL WHERE note_id = :note_id;

--! delete_note
--- `note.delete()`. The foreign keys don't cascade in the database, so this
--- deletes its reactions and versions and detaches its uploads, like Django.
--- Only the user's own note; returns no row otherwise.
WITH note AS (
    SELECT n.id
    FROM core_note n
    JOIN core_recipe r ON r.id = n.recipe_id
    WHERE n.id = :id AND r.team_id = :team_id AND n.created_by_id = :user_id
),
reactions AS (
    DELETE FROM core_reaction WHERE note_id IN (SELECT id FROM note)
),
versions AS (
    DELETE FROM note_historical WHERE note_id IN (SELECT id FROM note)
),
uploads AS (
    UPDATE core_upload SET note_id = NULL WHERE note_id IN (SELECT id FROM note)
)
DELETE FROM core_note WHERE id IN (SELECT id FROM note)
RETURNING recipe_id;

--! insert_reaction
--- Returns the existing reaction when the user already reacted with the
--- emoji. The no-op update is so `RETURNING` includes it.
INSERT INTO core_reaction (emoji, created_by_id, note_id, created, modified)
VALUES (:emoji, :user_id, :note_id, now(), now())
ON CONFLICT ON CONSTRAINT one_reaction_per_user
DO UPDATE SET emoji = EXCLUDED.emoji
RETURNING id;

--! reaction : NoteReaction
SELECT
    re.id,
    re.emoji,
    re.note_id,
    re.created,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM core_reaction re
JOIN core_myuser u ON u.id = re.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE re.id = :id;

--! delete_reaction : (team_id?)
--- `user_reactions(user=user).filter(pk=...).delete()`, returning what
--- `publish_recipe` needs.
DELETE FROM core_reaction re
USING core_note n, core_recipe r
WHERE re.id = :id
  AND re.created_by_id = :user_id
  AND n.id = re.note_id
  AND r.id = n.recipe_id
RETURNING r.id AS recipe_id, r.team_id;
