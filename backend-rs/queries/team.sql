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

--! team_members : (name?, profile_key?)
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
