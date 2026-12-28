--: CalendarSettings()

--! calendar_settings : CalendarSettings
SELECT calendar_sync_enabled, calendar_secret_key
FROM core_membership
WHERE team_id = :team_id AND user_id = :user_id;

--! update_calendar_sync_enabled : CalendarSettings
UPDATE core_membership
SET calendar_sync_enabled = :sync_enabled, modified = now()
WHERE team_id = :team_id AND user_id = :user_id
RETURNING calendar_sync_enabled, calendar_secret_key;

--! update_calendar_secret_key : CalendarSettings
UPDATE core_membership
SET calendar_secret_key = :secret_key, modified = now()
WHERE team_id = :team_id AND user_id = :user_id
RETURNING calendar_sync_enabled, calendar_secret_key;

--! is_team_admin
--- Only active admins count, not ones with an invite they haven't accepted.
SELECT EXISTS (
    SELECT 1
    FROM core_membership
    WHERE team_id = :team_id AND user_id = :user_id AND level = 'admin' AND is_active
);

--! insert_admin
--- `team.force_join_admin(user)` for a team without members.
INSERT INTO core_membership (
    team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified
)
VALUES (:team_id, :user_id, 'admin', true, false, :calendar_secret_key, now(), now());

--! membership_with_counts
--- With what `Membership.save` and `Membership.delete` check, how many active
--- admins the team has, and how many memberships, invites included.
SELECT
    m.team_id,
    m.user_id,
    m.level,
    (
        SELECT count(*)
        FROM core_membership a
        WHERE a.team_id = m.team_id AND a.is_active AND a.level = 'admin'
    ) AS team_admins,
    (SELECT count(*) FROM core_membership a WHERE a.team_id = m.team_id) AS team_memberships
FROM core_membership m
WHERE m.id = :id;

--! update_membership_level
UPDATE core_membership SET level = :level, modified = now() WHERE id = :id;

--! delete_membership
--- Its invite cascades, which the foreign key doesn't do in the database.
WITH invite AS (
    DELETE FROM core_invite WHERE membership_id = :id
)
DELETE FROM core_membership WHERE id = :id;
