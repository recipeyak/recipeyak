--! session_user : (schedule_team_id?, pinned_calendar_id?)
SELECT u.id, u.schedule_team_id, u.pinned_calendar_id
FROM user_sessions_session s
JOIN core_myuser u ON u.id = s.user_id
WHERE s.session_key = :session_key AND s.expire_date > now();

--! user_profile : (name?, schedule_team_id?, pinned_calendar_id?, profile_key?)
--- The user with what `serialize_user` and `get_avatar_url` need.
SELECT
    u.id,
    u.name,
    u.email::text AS email,
    u.theme AS theme_day,
    u.theme_night,
    u.theme_mode,
    u.schedule_team_id,
    u.pinned_calendar_id,
    u.created,
    profile.key AS profile_key
FROM core_myuser u
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE u.id = :id;

--! has_team_connection
--- Whether two users are both active members of a team. Django's also counts
--- invites, pending or declined.
SELECT EXISTS (
    SELECT 1
    FROM core_membership a
    JOIN core_membership b ON b.user_id = :user_b AND b.team_id = a.team_id AND b.is_active
    WHERE a.user_id = :user_a AND a.is_active
);

--! user_stats
--- `user_retrieve_by_id_view`'s six counts, only for recipes in teams the
--- viewer and the user both actively belong to. Django's count every team.
WITH shared AS (
    SELECT a.team_id
    FROM core_membership a
    JOIN core_membership b ON b.team_id = a.team_id AND b.user_id = :viewer_id AND b.is_active
    WHERE a.user_id = :user_id AND a.is_active
)
SELECT
    (
        SELECT count(DISTINCT recipe_id)
        FROM timeline_event
        JOIN core_recipe ON core_recipe.id = timeline_event.recipe_id
        WHERE action = 'created'
          AND created_by_id = :user_id
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS recipes_added,
    (
        WITH ranked_events AS (
            SELECT
                recipe_id,
                action,
                ROW_NUMBER() OVER (PARTITION BY recipe_id ORDER BY created DESC) AS rn
            FROM timeline_event
            WHERE action IN ('archived', 'unarchived') AND created_by_id = :user_id
        )
        SELECT count(*)
        FROM ranked_events
        JOIN core_recipe ON core_recipe.id = ranked_events.recipe_id
        WHERE rn = 1
          AND action = 'archived'
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS recipes_archived,
    (
        SELECT count(*)
        FROM core_note
        JOIN core_recipe ON core_recipe.id = core_note.recipe_id
        WHERE core_note.created_by_id = :user_id
          AND core_recipe.archived_at IS NULL
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS comments,
    (
        SELECT count(*)
        FROM core_scheduledrecipe
        JOIN core_recipe ON core_recipe.id = core_scheduledrecipe.recipe_id
        WHERE created_by_id = :user_id
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS scheduled,
    (
        SELECT count(*)
        FROM core_upload
        JOIN core_recipe ON core_recipe.id = core_upload.recipe_id
        WHERE core_upload.created_by_id = :user_id
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS photos,
    (
        SELECT count(*)
        FROM core_recipe
        JOIN core_upload ON core_upload.recipe_id = core_recipe.id
            AND core_recipe.primary_image_id = core_upload.id
        WHERE core_upload.created_by_id = :user_id
          AND core_recipe.team_id IN (SELECT team_id FROM shared)
    ) AS primary_photos;

--! user_activity : (note_id?)
--- `get_activity`: the user's last 3 months of activity, newest day first,
--- only on recipes in teams the viewer and the user both actively belong
--- to. Django's covers every team. Only comments and photos on notes have a
--- note id; Django uses -1 for the rest.
WITH shared AS (
    SELECT a.team_id
    FROM core_membership a
    JOIN core_membership b ON b.team_id = a.team_id AND b.user_id = :viewer_id AND b.is_active
    WHERE a.user_id = :user_id AND a.is_active
)
SELECT recipe_id, name, created_date, created, note_id, type FROM (
-- recipes created
SELECT DISTINCT
    recipe_id,
    core_recipe.name,
    core_recipe.created::date AS created_date,
    core_recipe.created,
    NULL::int4 AS note_id,
    'recipe_create' AS type,
    core_recipe.team_id
FROM timeline_event
JOIN core_recipe ON core_recipe.id = timeline_event.recipe_id
WHERE action = 'created' AND created_by_id = :user_id
UNION
-- comments created
SELECT DISTINCT
    core_note.recipe_id,
    core_recipe.name,
    core_note.created::date AS created_date,
    core_note.created,
    core_note.id,
    'comment_create' AS type,
    core_recipe.team_id
FROM timeline_event
JOIN core_note ON core_note.recipe_id = timeline_event.recipe_id
JOIN core_recipe ON core_recipe.id = core_note.recipe_id
WHERE action = 'created' AND core_note.created_by_id = :user_id
UNION
-- recipes archived
SELECT
    t.recipe_id,
    core_recipe.name,
    t.created::date AS created_date,
    t.created,
    NULL,
    'recipe_archived' AS type,
    core_recipe.team_id
FROM (
    SELECT
        te.recipe_id,
        te.created,
        te.action,
        ROW_NUMBER() OVER (PARTITION BY te.recipe_id ORDER BY te.created DESC) AS rn
    FROM timeline_event te
    WHERE te.action IN ('archived', 'unarchived') AND te.created_by_id = :user_id
) AS t
JOIN core_recipe ON core_recipe.id = t.recipe_id
WHERE t.rn = 1 AND t.action = 'archived'
UNION
-- recipes scheduled
SELECT
    core_scheduledrecipe.recipe_id,
    core_recipe.name,
    core_scheduledrecipe.created::date AS created_date,
    core_scheduledrecipe.created,
    NULL,
    'recipe_scheduled' AS type,
    core_recipe.team_id
FROM core_scheduledrecipe
JOIN core_recipe ON core_recipe.id = core_scheduledrecipe.recipe_id
WHERE created_by_id = :user_id
UNION
-- photo created
SELECT
    core_upload.recipe_id,
    core_recipe.name,
    core_upload.created::date AS created_date,
    core_upload.created,
    core_upload.note_id,
    'photo_created' AS type,
    core_recipe.team_id
FROM core_upload
JOIN core_recipe ON core_recipe.id = core_upload.recipe_id
WHERE created_by_id = :user_id AND recipe_id IS NOT NULL
UNION
-- photo primary created
SELECT
    core_upload.recipe_id,
    core_recipe.name,
    core_upload.created::date AS created_date,
    core_upload.created,
    NULL,
    'primary_photo_created' AS type,
    core_recipe.team_id
FROM core_recipe
JOIN core_upload ON core_upload.recipe_id = core_recipe.id
    AND core_recipe.primary_image_id = core_upload.id
WHERE core_upload.created_by_id = :user_id
ORDER BY 3 DESC
) AS activity
WHERE created_date >= (now() - '3 months'::interval)::date
  AND team_id IN (SELECT team_id FROM shared);
