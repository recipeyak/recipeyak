--! user_sessions : (user_agent?, ip?)
--- The user's unexpired sessions, most recently active first. `host()` gives
--- the address without the /32 a text cast adds, as Django gets it.
SELECT session_key, user_agent, last_activity, host(ip) AS ip
FROM user_sessions_session
WHERE user_id = :user_id AND expire_date > now()
ORDER BY last_activity DESC;
