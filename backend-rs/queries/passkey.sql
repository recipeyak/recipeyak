--! insert_ceremony
WITH expired AS (
    DELETE FROM passkey_ceremony WHERE expires <= now()
)
INSERT INTO passkey_ceremony (id, state, expires)
VALUES (:id, :state::text::jsonb, now() + interval '1 hour');

--! take_ceremony
DELETE FROM passkey_ceremony
WHERE id = :id AND expires > now()
RETURNING state::text AS state;

--! insert_passkey (user_agent?)
INSERT INTO passkey (user_id, user_handle, credential_id, credential, user_agent, created)
VALUES (
    :user_id,
    :user_handle::text::uuid,
    :credential_id,
    :credential::text::jsonb,
    :user_agent,
    now()
)
ON CONFLICT (credential_id) DO NOTHING
RETURNING id;

--! passkey_by_credential_id
SELECT id, user_id, user_handle::text AS user_handle, credential::text AS credential
FROM passkey
WHERE credential_id = :credential_id
FOR UPDATE;

--! update_passkey_used
UPDATE passkey
SET credential = :credential::text::jsonb, last_used = now()
WHERE id = :id;

--! user_passkeys : (user_agent?, last_used?)
SELECT
    id,
    user_handle::text AS user_handle,
    credential_id,
    user_agent,
    created,
    last_used
FROM passkey
WHERE user_id = :user_id
ORDER BY created DESC, id DESC;

--! delete_passkey
DELETE FROM passkey
WHERE id = :id AND user_id = :user_id
RETURNING id;

--! delete_user_passkeys
DELETE FROM passkey WHERE user_id = :user_id;
