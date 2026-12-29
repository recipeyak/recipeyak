--: UserCredentials()

--! credentials_by_email : UserCredentials
--- The email column is citext, so this ignores case.
SELECT id, email::text AS email, password
FROM core_myuser
WHERE email = :email::text::citext;

--! credentials_by_id : UserCredentials
SELECT id, email::text AS email, password
FROM core_myuser
WHERE id = :id;

--! update_password
--- Returns the id, or no row when the password was changed since `current`
--- was read.
UPDATE core_myuser
SET password = :new, last_updated = now()
WHERE id = :id AND password = :current
RETURNING id;

--! insert_reset_token
--- Also deletes everyone's expired tokens.
WITH expired AS (
    DELETE FROM password_reset_token WHERE expires <= now()
)
INSERT INTO password_reset_token (token_hash, user_id, email, expires)
VALUES (
    sha256(convert_to(:token, 'UTF8')),
    :user_id,
    :email::text::citext,
    now() + interval '3 days'
);

--! is_reset_token_valid
--- The email is the user's current one, as changing it should stop links sent
--- to the old one from working.
SELECT EXISTS (
    SELECT FROM password_reset_token
    WHERE token_hash = sha256(convert_to(:token, 'UTF8'))
        AND user_id = :user_id
        AND email = :email::text::citext
        AND expires > now()
);

--! delete_reset_tokens
DELETE FROM password_reset_token WHERE user_id = :user_id;

--! insert_email_change_token
WITH cleanup AS (
    DELETE FROM email_change_token WHERE expires <= now() OR user_id = :user_id
)
INSERT INTO email_change_token (token_hash, user_id, current_email, new_email, expires)
VALUES (
    sha256(convert_to(:token, 'UTF8')),
    :user_id,
    :current_email::text::citext,
    :new_email::text::citext,
    now() + interval '1 hour'
);

--! consume_email_change_token
DELETE FROM email_change_token t
USING core_myuser u
WHERE t.token_hash = sha256(convert_to(:token, 'UTF8'))
    AND t.user_id = u.id
    AND t.current_email = u.email
    AND t.expires > now()
RETURNING t.user_id, t.new_email::text AS new_email;

--! update_email
UPDATE core_myuser
SET email = :new_email::text::citext, last_updated = now()
WHERE id = :id
    AND NOT EXISTS (
        SELECT 1 FROM core_myuser WHERE email = :new_email::text::citext AND id <> :id
    )
RETURNING id;

--! delete_email_change_tokens
DELETE FROM email_change_token WHERE user_id = :user_id;

--! insert_user
--- Returns the id, or no row when there's already a user with the email.
INSERT INTO core_myuser (
    email, password, theme, theme_night, theme_mode,
    schedule_team_id, pinned_calendar_id, created, last_updated
)
VALUES (
    :email::text::citext, :password, 'light', 'dark', 'single',
    :schedule_team_id, :pinned_calendar_id, now(), now()
)
ON CONFLICT (email) DO NOTHING
RETURNING id;
