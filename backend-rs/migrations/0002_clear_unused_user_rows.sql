-- Rows from Django packages we no longer use. They reference their user, which
-- stopped those users from deleting their account. Databases created by later
-- versions of Django's migrations don't have these tables.
DO $$
DECLARE name text;
BEGIN
    FOREACH name IN ARRAY ARRAY[
        'account_emailconfirmation',
        'account_emailaddress',
        'socialaccount_socialtoken',
        'socialaccount_socialaccount',
        'django_admin_log'
    ] LOOP
        IF to_regclass(name) IS NOT NULL THEN
            EXECUTE format('DELETE FROM %I', name);
        END IF;
    END LOOP;
END $$;
