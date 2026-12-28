--! is_active_member
SELECT EXISTS (
    SELECT 1
    FROM core_team t
    JOIN core_membership m ON m.team_id = t.id
    WHERE t.id = :team_id AND m.user_id = :user_id AND m.is_active
);

--! user_teams
--- Teams the user has any membership in, invites included, with how many
--- memberships each has, invites included, like Django's `team_list_view`.
--- Django has no ORDER BY; this orders by id to be stable.
SELECT t.id, t.name, t.created, count(*) AS members
FROM core_membership m
JOIN core_team t ON t.id = m.team_id
WHERE m.team_id IN (
    SELECT team_id FROM core_membership WHERE user_id = :user_id
)
GROUP BY t.id
ORDER BY t.id;

--! active_team
--- `get_teams(user)`: a team the user is an active member of.
SELECT t.id, t.name
FROM core_team t
JOIN core_membership m ON m.team_id = t.id
WHERE t.id = :team_id AND m.user_id = :user_id AND m.is_active;

--: TeamMember(name?, profile_key?)

--! team_members : TeamMember
--- Every membership of the team, invites included. Django has no ORDER BY;
--- this orders by id to be stable.
SELECT
    m.id,
    m.created,
    m.level,
    u.id AS user_id,
    u.name,
    u.email::text AS email,
    profile.key AS profile_key
FROM core_membership m
JOIN core_myuser u ON u.id = m.user_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE m.team_id = :team_id
ORDER BY m.id;

--! team_member : TeamMember
--- One of `team_members`, by its membership's id.
SELECT
    m.id,
    m.created,
    m.level,
    u.id AS user_id,
    u.name,
    u.email::text AS email,
    profile.key AS profile_key
FROM core_membership m
JOIN core_myuser u ON u.id = m.user_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE m.id = :id;

--! user_invites : (profile_key?)
--- The user's invites. Like Django's, the "creator" columns are the invited
--- user's, not who sent the invite. Django has no ORDER BY; this orders by id.
SELECT
    i.id,
    i.created,
    i.status,
    m.team_id,
    t.name AS team_name,
    m.user_id,
    u.email::text AS email,
    profile.key AS profile_key
FROM core_invite i
JOIN core_membership m ON m.id = i.membership_id
JOIN core_team t ON t.id = m.team_id
JOIN core_myuser u ON u.id = m.user_id
LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id
WHERE m.user_id = :user_id
ORDER BY i.id;

--! active_team_ids
--- `get_teams(user)`: the teams the user is an active member of.
SELECT team_id FROM core_membership WHERE user_id = :user_id AND is_active;

--! insert_team
INSERT INTO core_team (name, created, modified)
VALUES (:name, now(), now())
RETURNING id;

--! update_team
UPDATE core_team SET name = :name, modified = now() WHERE id = :id;

--! team_recipe_ids
SELECT id FROM core_recipe WHERE team_id = :team_id;

--! delete_team
--- `team.delete()`, after `delete_recipes` for the team's recipes. Like that
--- query, this does what Django's collector does as the foreign keys don't
--- cascade in the database.
---
--- Django's collector refuses to delete a team with scheduled recipes, as
--- `ScheduledRecipe.calendar` is `PROTECT`, and 500s. They belong to the team
--- like its recipes do, so this deletes them.
WITH calendars AS (
    SELECT id FROM core_calendar WHERE team_id = :id
),
memberships AS (
    SELECT id FROM core_membership WHERE team_id = :id
),
schedules AS (
    SELECT id FROM core_scheduledrecipe WHERE team_id = :id
),
versions AS (
    SELECT id FROM recipe_historical WHERE team_id = :id
),
invites AS (
    DELETE FROM core_invite WHERE membership_id IN (SELECT id FROM memberships)
),
deleted_memberships AS (
    DELETE FROM core_membership WHERE id IN (SELECT id FROM memberships)
),
schedule_events AS (
    DELETE FROM schedule_event WHERE scheduled_recipe_id IN (SELECT id FROM schedules)
),
scheduled_recipes AS (
    DELETE FROM core_scheduledrecipe WHERE id IN (SELECT id FROM schedules)
),
-- Versions keep the team the recipe was on, which it may have since left.
ingredient_versions AS (
    DELETE FROM ingredient_historical
    WHERE team_id = :id OR recipe_historical_id IN (SELECT id FROM versions)
),
section_versions AS (
    DELETE FROM section_historical
    WHERE team_id = :id OR recipe_historical_id IN (SELECT id FROM versions)
),
step_versions AS (
    DELETE FROM step_historical
    WHERE team_id = :id OR recipe_historical_id IN (SELECT id FROM versions)
),
recipe_versions AS (
    DELETE FROM recipe_historical WHERE id IN (SELECT id FROM versions)
),
users AS (
    UPDATE core_myuser
    SET
        schedule_team_id = CASE WHEN schedule_team_id = :id THEN NULL ELSE schedule_team_id END,
        pinned_calendar_id = CASE
            WHEN pinned_calendar_id IN (SELECT id FROM calendars) THEN NULL
            ELSE pinned_calendar_id
        END
    WHERE schedule_team_id = :id OR pinned_calendar_id IN (SELECT id FROM calendars)
),
deleted_calendars AS (
    DELETE FROM core_calendar WHERE id IN (SELECT id FROM calendars)
)
DELETE FROM core_team WHERE id = :id;
