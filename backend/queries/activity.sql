--: ActivityEvent(note_id?, note_text?, recipe_author?, archived_at?, image_id?, image_key?, image_background_url?, created_by_id?, created_by_name?, created_by_email?, created_by_profile_key?)

--! team_activity : ActivityEvent
SELECT
    e.id,
    e.action,
    e.created,
    e.note_id,
    e.note_text,
    r.id AS recipe_id,
    r.name AS recipe_name,
    r.author AS recipe_author,
    r.archived_at,
    image.id AS image_id,
    image.key AS image_key,
    image.background_url AS image_background_url,
    u.id AS created_by_id,
    u.name AS created_by_name,
    u.email::text AS created_by_email,
    profile.key AS created_by_profile_key
FROM (
    SELECT
        'note-' || n.id AS id,
        'commented' AS action,
        n.created,
        n.recipe_id,
        n.created_by_id,
        n.id AS note_id,
        n.text AS note_text
    FROM core_note n
    UNION ALL
    SELECT
        'event-' || te.id AS id,
        te.action,
        te.created,
        te.recipe_id,
        te.created_by_id,
        NULL AS note_id,
        NULL AS note_text
    FROM timeline_event te
    WHERE te.action = 'created'
       OR (
            te.action = 'archived'
            AND NOT EXISTS (
                SELECT 1
                FROM timeline_event later
                WHERE later.recipe_id = te.recipe_id
                  AND later.action = 'unarchived'
                  AND later.created >= te.created
            )
       )
) e
JOIN core_recipe r ON r.id = e.recipe_id
LEFT JOIN core_upload image ON image.id = r.primary_image_id
LEFT JOIN core_myuser u ON u.id = e.created_by_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE r.team_id = :team_id
  AND e.created >= now() - interval '14 days'
ORDER BY e.created DESC, e.id DESC
LIMIT 50;
