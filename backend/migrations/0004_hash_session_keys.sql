SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

-- squawk-ignore changing-column-type
ALTER TABLE user_sessions_session ALTER COLUMN session_key TYPE text;
