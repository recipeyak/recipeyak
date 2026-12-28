--! insert_invited_user
--- `create_user(email)`, unless there's already a user with the email.
INSERT INTO core_myuser (
    email, password, theme, theme_night, theme_mode, created, last_updated
)
VALUES (:email::text::citext, :password, 'light', 'dark', 'single', now(), now())
ON CONFLICT (email) DO NOTHING;

--! insert_invite
--- An inactive membership and its invite. No row when the user already has a
--- membership of the team, active or not.
WITH membership AS (
    INSERT INTO core_membership (
        team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified
    )
    SELECT :team_id, u.id, :level, false, false, :calendar_secret_key, now(), now()
    FROM core_myuser u
    WHERE u.email = :email::text::citext
    ON CONFLICT (user_id, team_id) DO NOTHING
    RETURNING id
)
INSERT INTO core_invite (membership_id, creator_id, status, created, modified)
SELECT id, :creator_id, 'open', now(), now() FROM membership
RETURNING id;

--! accept_invite
--- Returns the id, or no row when the invite isn't the user's.
WITH invite AS (
    UPDATE core_invite i
    SET status = 'accepted', modified = now()
    FROM core_membership m
    WHERE i.id = :id AND m.id = i.membership_id AND m.user_id = :user_id
    RETURNING i.membership_id
)
UPDATE core_membership
SET is_active = true, modified = now()
WHERE id IN (SELECT membership_id FROM invite)
RETURNING id;

--! decline_invite
--- Returns the id, or no row when the invite isn't the user's.
UPDATE core_invite i
SET status = 'declined', modified = now()
FROM core_membership m
WHERE i.id = :id AND m.id = i.membership_id AND m.user_id = :user_id
RETURNING i.id;
