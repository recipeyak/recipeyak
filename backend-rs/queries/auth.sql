--: UserCredentials(last_login?)

--! credentials_by_email : UserCredentials
--- The email column is citext, so this ignores case.
SELECT id, email::text AS email, password, last_login
FROM core_myuser
WHERE email = :email::text::citext;

--! credentials_by_id : UserCredentials
SELECT id, email::text AS email, password, last_login
FROM core_myuser
WHERE id = :id;

--! update_password
--- Returns the id, or no row when the password was changed since `current`
--- was read.
UPDATE core_myuser
SET password = :new, last_updated = now()
WHERE id = :id AND password = :current
RETURNING id;

--! update_last_login
UPDATE core_myuser SET last_login = now() WHERE id = :id;

--! insert_user
--- Returns the id, or no row when there's already a user with the email.
INSERT INTO core_myuser (
    email, password, theme, theme_night, theme_mode,
    schedule_team_id, pinned_calendar_id, last_login, created, last_updated
)
VALUES (
    :email::text::citext, :password, 'light', 'dark', 'single',
    :schedule_team_id, :pinned_calendar_id, now(), now(), now()
)
ON CONFLICT (email) DO NOTHING
RETURNING id;
