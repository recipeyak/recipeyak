SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

UPDATE user_sessions_session
SET session_key = encode(sha256(convert_to(session_key, 'UTF8')), 'hex')
WHERE length(session_key) <> 64;
