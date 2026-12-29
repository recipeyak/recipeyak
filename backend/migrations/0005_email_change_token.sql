SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

CREATE TABLE email_change_token (
    token_hash bytea PRIMARY KEY,
    -- squawk-ignore prefer-bigint-over-int
    user_id integer NOT NULL REFERENCES core_myuser (id) ON DELETE CASCADE,
    current_email citext NOT NULL,
    new_email citext NOT NULL,
    expires timestamp with time zone NOT NULL
);

CREATE INDEX email_change_token_user_id ON email_change_token (user_id);
