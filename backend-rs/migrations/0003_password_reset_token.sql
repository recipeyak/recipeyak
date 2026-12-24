SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

CREATE TABLE password_reset_token (
    token_hash bytea PRIMARY KEY,
    -- squawk-ignore prefer-bigint-over-int
    user_id integer NOT NULL REFERENCES core_myuser (id) ON DELETE CASCADE,
    -- where the link was sent
    email citext NOT NULL,
    expires timestamp with time zone NOT NULL
);

CREATE INDEX password_reset_token_user_id ON password_reset_token (user_id);
