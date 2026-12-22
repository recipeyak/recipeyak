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
