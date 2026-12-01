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
