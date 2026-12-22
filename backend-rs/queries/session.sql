--! user_sessions : (user_agent?, ip?)
--- The user's unexpired sessions, most recently active first. `host()` gives
--- the address without the /32 a text cast adds, as Django gets it.
SELECT session_key, user_agent, last_activity, host(ip) AS ip
FROM user_sessions_session
WHERE user_id = :user_id AND expire_date > now()
ORDER BY last_activity DESC;

--! delete_other_sessions
DELETE FROM user_sessions_session WHERE user_id = :user_id AND session_key <> :current_key;

--! delete_session
--- Returns the key, or no row when the session isn't the user's.
DELETE FROM user_sessions_session
WHERE session_key = :session_key AND user_id = :user_id
RETURNING session_key;

--! insert_session (user_agent?, ip?)
INSERT INTO user_sessions_session (
    session_key, session_data, expire_date, user_agent, last_activity, ip, user_id
)
VALUES (
    :session_key,
    :session_data,
    now() + make_interval(days => :age_days),
    :user_agent,
    now(),
    :ip::text::inet,
    :user_id
);

--! delete_session_by_key
DELETE FROM user_sessions_session WHERE session_key = :session_key;

--! delete_user_sessions
DELETE FROM user_sessions_session WHERE user_id = :user_id;
