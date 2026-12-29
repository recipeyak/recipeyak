--! user_sessions : (user_agent?, ip?)
SELECT
    encode(
        sha256(
            convert_to(
                'session-id:' || CASE
                    WHEN length(session_key) = 64 THEN session_key
                    ELSE encode(sha256(convert_to(session_key, 'UTF8')), 'hex')
                END,
                'UTF8'
            )
        ),
        'hex'
    ) AS id,
    session_key = :current_key AS current,
    user_agent,
    last_activity,
    host(ip) AS ip
FROM user_sessions_session
WHERE user_id = :user_id AND expire_date > now()
ORDER BY last_activity DESC;

--! delete_other_sessions
DELETE FROM user_sessions_session WHERE user_id = :user_id AND session_key <> :current_key;

--! delete_session
DELETE FROM user_sessions_session
WHERE encode(
    sha256(
        convert_to(
            'session-id:' || CASE
                WHEN length(session_key) = 64 THEN session_key
                ELSE encode(sha256(convert_to(session_key, 'UTF8')), 'hex')
            END,
            'UTF8'
        )
    ),
    'hex'
) = :id
  AND user_id = :user_id
RETURNING user_id;

--! insert_session (user_agent?, ip?)
--- `session_data` is unused, but not nullable.
INSERT INTO user_sessions_session (
    session_key, session_data, expire_date, user_agent, last_activity, ip, user_id
)
VALUES (
    :session_key,
    '',
    now() + make_interval(days => :age_days),
    :user_agent,
    now(),
    :ip::text::inet,
    :user_id
);

--! upgrade_session_key
UPDATE user_sessions_session
SET session_key = :session_key_hash
WHERE length(session_key) <> 64 AND session_key = :session_key;

--! touch_session
--- Checks the time again so that only one of a page's requests writes.
UPDATE user_sessions_session
SET last_activity = now()
WHERE session_key = :session_key AND last_activity < now() - interval '1 hour';

--! delete_session_by_key
DELETE FROM user_sessions_session
WHERE session_key = :session_key_hash
   OR (length(session_key) <> 64 AND session_key = :session_key);

--! delete_user_sessions
DELETE FROM user_sessions_session WHERE user_id = :user_id;
