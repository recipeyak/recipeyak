SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

CREATE TABLE passkey (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- squawk-ignore prefer-bigint-over-int
    user_id integer NOT NULL REFERENCES core_myuser (id) ON DELETE CASCADE,
    user_handle uuid NOT NULL,
    credential_id bytea NOT NULL UNIQUE,
    credential jsonb NOT NULL,
    user_agent text,
    created timestamp with time zone NOT NULL,
    last_used timestamp with time zone
);

CREATE INDEX passkey_user_id ON passkey (user_id);

CREATE TABLE passkey_ceremony (
    id text PRIMARY KEY,
    state jsonb NOT NULL,
    expires timestamp with time zone NOT NULL
);

CREATE INDEX passkey_ceremony_expires ON passkey_ceremony (expires);
