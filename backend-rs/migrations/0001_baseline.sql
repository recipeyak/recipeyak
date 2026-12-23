CREATE EXTENSION IF NOT EXISTS citext WITH SCHEMA public;

CREATE EXTENSION IF NOT EXISTS file_fdw WITH SCHEMA public;

CREATE EXTENSION IF NOT EXISTS pg_stat_statements WITH SCHEMA public;

CREATE FUNCTION public.inc(integer) RETURNS integer
    LANGUAGE sql IMMUTABLE
    AS $_$select $1 + 1$_$;

CREATE FUNCTION public.notify_index_updated() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    notify recipe_enqueued_for_indexing;
    RETURN NEW;
END;
$$;

CREATE FUNCTION public.update_core_ingredient_indexing() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    IF TG_OP = 'INSERT' OR TG_OP = 'UPDATE' THEN
        INSERT INTO recipe_index_queue (created, modified, recipe_id, deleted)
        VALUES (now(), now(), NEW.recipe_id, false);
    ELSEIF TG_OP = 'DELETE' THEN
        INSERT INTO recipe_index_queue (created, modified, recipe_id, deleted)
        VALUES (now(), now(), OLD.recipe_id, true);
    END IF;
    RETURN NEW;
END;
$$;

CREATE FUNCTION public.update_core_recipe_indexing() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    IF TG_OP = 'INSERT' OR TG_OP = 'UPDATE' THEN
        INSERT INTO recipe_index_queue (created, modified, recipe_id, deleted)
        VALUES (now(), now(), NEW.id, false);
    ELSEIF TG_OP = 'DELETE' THEN
        INSERT INTO recipe_index_queue (created, modified, recipe_id, deleted)
        VALUES (now(), now(), OLD.id, true);
    END IF;
    RETURN NEW;
END;
$$;

CREATE SERVER fileserver FOREIGN DATA WRAPPER file_fdw;

CREATE TABLE public.account_emailaddress (
    id integer NOT NULL,
    email character varying(254) NOT NULL,
    verified boolean NOT NULL,
    "primary" boolean NOT NULL,
    user_id integer NOT NULL
);

CREATE SEQUENCE public.account_emailaddress_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.account_emailaddress_id_seq OWNED BY public.account_emailaddress.id;

CREATE TABLE public.account_emailconfirmation (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    sent timestamp with time zone,
    key character varying(64) NOT NULL,
    email_address_id integer NOT NULL
);

CREATE SEQUENCE public.account_emailconfirmation_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.account_emailconfirmation_id_seq OWNED BY public.account_emailconfirmation.id;

CREATE TABLE public.auth_group (
    id integer NOT NULL,
    name character varying(150) NOT NULL
);

CREATE SEQUENCE public.auth_group_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.auth_group_id_seq OWNED BY public.auth_group.id;

CREATE TABLE public.auth_group_permissions (
    id integer NOT NULL,
    group_id integer NOT NULL,
    permission_id integer NOT NULL
);

CREATE SEQUENCE public.auth_group_permissions_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.auth_group_permissions_id_seq OWNED BY public.auth_group_permissions.id;

CREATE TABLE public.auth_permission (
    id integer NOT NULL,
    name character varying(255) NOT NULL,
    content_type_id integer NOT NULL,
    codename character varying(100) NOT NULL
);

CREATE SEQUENCE public.auth_permission_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.auth_permission_id_seq OWNED BY public.auth_permission.id;

CREATE TABLE public.core_calendar (
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    id integer NOT NULL,
    name text NOT NULL,
    team_id integer
);

CREATE SEQUENCE public.core_calendar_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_calendar_id_seq OWNED BY public.core_calendar.id;

CREATE TABLE public.core_ingredient (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    description character varying(255) NOT NULL,
    recipe_id integer NOT NULL,
    quantity character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    optional boolean NOT NULL,
    "position" text NOT NULL
);

CREATE SEQUENCE public.core_ingredient_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_ingredient_id_seq OWNED BY public.core_ingredient.id;

CREATE TABLE public.core_invite (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    membership_id integer NOT NULL,
    creator_id integer NOT NULL,
    status character varying(11) NOT NULL
);

CREATE SEQUENCE public.core_invite_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_invite_id_seq OWNED BY public.core_invite.id;

CREATE TABLE public.core_membership (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    level character varying(11) NOT NULL,
    team_id integer NOT NULL,
    is_active boolean NOT NULL,
    user_id integer NOT NULL,
    calendar_secret_key text NOT NULL,
    calendar_sync_enabled boolean NOT NULL
);

CREATE SEQUENCE public.core_membership_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_membership_id_seq OWNED BY public.core_membership.id;

CREATE TABLE public.core_myuser (
    id integer NOT NULL,
    password character varying(128) NOT NULL,
    last_login timestamp with time zone,
    email public.citext NOT NULL,
    created date NOT NULL,
    last_updated date NOT NULL,
    schedule_team_id integer,
    name text,
    theme text NOT NULL,
    theme_mode text NOT NULL,
    theme_night text NOT NULL,
    profile_upload_id integer,
    pinned_calendar_id integer
);

CREATE SEQUENCE public.core_myuser_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_myuser_id_seq OWNED BY public.core_myuser.id;

CREATE TABLE public.core_note (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    text text NOT NULL,
    created_by_id integer NOT NULL,
    last_modified_by_id integer,
    recipe_id integer NOT NULL
);

CREATE SEQUENCE public.core_note_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_note_id_seq OWNED BY public.core_note.id;

CREATE TABLE public.core_reaction (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    emoji text NOT NULL,
    created_by_id integer NOT NULL,
    note_id integer NOT NULL
);

CREATE SEQUENCE public.core_reaction_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_reaction_id_seq OWNED BY public.core_reaction.id;

CREATE TABLE public.core_recipe (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    name character varying(255) NOT NULL,
    author character varying(255),
    source character varying(255),
    "time" character varying(255),
    servings character varying(255),
    archived_at timestamp with time zone,
    tags text[],
    scrape_id integer,
    primary_image_id integer,
    team_id integer
);

CREATE SEQUENCE public.core_recipe_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_recipe_id_seq OWNED BY public.core_recipe.id;

CREATE TABLE public.core_recipechange (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    before text NOT NULL,
    after text NOT NULL,
    change_type character varying(255) NOT NULL,
    actor_id integer NOT NULL,
    recipe_id integer
);

CREATE SEQUENCE public.core_recipechange_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_recipechange_id_seq OWNED BY public.core_recipechange.id;

CREATE TABLE public.core_scheduledrecipe (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    "on" date NOT NULL,
    recipe_id integer NOT NULL,
    team_id integer,
    created_by_id integer,
    calendar_id integer
);

CREATE SEQUENCE public.core_scheduledrecipe_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_scheduledrecipe_id_seq OWNED BY public.core_scheduledrecipe.id;

CREATE TABLE public.core_section (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    title character varying(255) NOT NULL,
    recipe_id integer NOT NULL,
    "position" text NOT NULL
);

CREATE SEQUENCE public.core_section_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_section_id_seq OWNED BY public.core_section.id;

CREATE TABLE public.core_shoppinglist (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    ingredients jsonb NOT NULL
);

CREATE SEQUENCE public.core_shoppinglist_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_shoppinglist_id_seq OWNED BY public.core_shoppinglist.id;

CREATE TABLE public.core_step (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    text text NOT NULL,
    recipe_id integer NOT NULL,
    "position" text NOT NULL
);

CREATE SEQUENCE public.core_step_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_step_id_seq OWNED BY public.core_step.id;

CREATE TABLE public.core_team (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    name character varying(255) NOT NULL
);

CREATE SEQUENCE public.core_team_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_team_id_seq OWNED BY public.core_team.id;

CREATE TABLE public.core_upload (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    bucket text NOT NULL,
    key text NOT NULL,
    completed boolean NOT NULL,
    created_by_id integer,
    note_id integer,
    background_url text,
    recipe_id integer,
    scraped_by_id integer,
    content_type text NOT NULL,
    profile_id integer
);

CREATE SEQUENCE public.core_upload_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.core_upload_id_seq OWNED BY public.core_upload.id;

CREATE FOREIGN TABLE public.cpuinfo (
    stat text,
    value text
)
SERVER fileserver
OPTIONS (
    delimiter ':',
    filename '/proc/cpuinfo',
    format 'csv'
);

CREATE TABLE public.django_admin_log (
    id integer NOT NULL,
    action_time timestamp with time zone NOT NULL,
    object_id text,
    object_repr character varying(200) NOT NULL,
    action_flag smallint NOT NULL,
    change_message text NOT NULL,
    content_type_id integer,
    user_id integer NOT NULL,
    CONSTRAINT django_admin_log_action_flag_check CHECK ((action_flag >= 0))
);

CREATE SEQUENCE public.django_admin_log_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.django_admin_log_id_seq OWNED BY public.django_admin_log.id;

CREATE TABLE public.django_content_type (
    id integer NOT NULL,
    app_label character varying(100) NOT NULL,
    model character varying(100) NOT NULL
);

CREATE SEQUENCE public.django_content_type_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.django_content_type_id_seq OWNED BY public.django_content_type.id;

CREATE TABLE public.django_migrations (
    id integer NOT NULL,
    app character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    applied timestamp with time zone NOT NULL
);

CREATE SEQUENCE public.django_migrations_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.django_migrations_id_seq OWNED BY public.django_migrations.id;

CREATE TABLE public.django_session (
    session_key character varying(40) NOT NULL,
    session_data text NOT NULL,
    expire_date timestamp with time zone NOT NULL
);

CREATE TABLE public.django_site (
    id integer NOT NULL,
    domain character varying(100) NOT NULL,
    name character varying(50) NOT NULL
);

CREATE SEQUENCE public.django_site_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.django_site_id_seq OWNED BY public.django_site.id;

CREATE TABLE public.ingredient_historical (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    ingredient_id integer NOT NULL,
    quantity character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    description character varying(255) NOT NULL,
    "position" text NOT NULL,
    optional boolean NOT NULL,
    recipe_historical_id integer NOT NULL,
    team_id integer
);

CREATE SEQUENCE public.ingredient_historical_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.ingredient_historical_id_seq OWNED BY public.ingredient_historical.id;

CREATE FOREIGN TABLE public.meminfo (
    stat text,
    value text
)
SERVER fileserver
OPTIONS (
    delimiter ':',
    filename '/proc/meminfo',
    format 'csv'
);

CREATE TABLE public.note_historical (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    text text NOT NULL,
    upload_ids integer[] NOT NULL,
    actor_id integer,
    note_id integer NOT NULL
);

CREATE SEQUENCE public.note_historical_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.note_historical_id_seq OWNED BY public.note_historical.id;

CREATE TABLE public.recipe_cook_checklist_check (
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    id integer NOT NULL,
    checked boolean NOT NULL,
    ingredient_id integer NOT NULL,
    recipe_id integer NOT NULL
);

CREATE SEQUENCE public.recipe_cook_checklist_check_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.recipe_cook_checklist_check_id_seq OWNED BY public.recipe_cook_checklist_check.id;

CREATE TABLE public.recipe_favorite (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    recipe_id integer,
    user_id integer
);

CREATE SEQUENCE public.recipe_favorite_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.recipe_favorite_id_seq OWNED BY public.recipe_favorite.id;

CREATE TABLE public.recipe_historical (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    name character varying(255) NOT NULL,
    author character varying(255),
    source character varying(255),
    "time" character varying(255),
    servings character varying(255),
    archived_at timestamp with time zone,
    tags text[],
    actor_id integer,
    primary_image_id integer,
    recipe_id integer NOT NULL,
    team_id integer
);

CREATE SEQUENCE public.recipe_historical_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.recipe_historical_id_seq OWNED BY public.recipe_historical.id;

CREATE TABLE public.recipe_index_queue (
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    id integer NOT NULL,
    deleted boolean NOT NULL,
    recipe_id integer NOT NULL
);

CREATE SEQUENCE public.recipe_index_queue_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.recipe_index_queue_id_seq OWNED BY public.recipe_index_queue.id;

CREATE TABLE public.recipe_view (
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    id integer NOT NULL,
    last_visited_at timestamp with time zone NOT NULL,
    count integer NOT NULL,
    recipe_id integer NOT NULL,
    user_id integer NOT NULL
);

CREATE SEQUENCE public.recipe_view_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.recipe_view_id_seq OWNED BY public.recipe_view.id;

CREATE TABLE public.schedule_event (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    before_on date NOT NULL,
    after_on date NOT NULL,
    actor_id integer NOT NULL,
    scheduled_recipe_id integer NOT NULL
);

CREATE SEQUENCE public.schedule_event_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.schedule_event_id_seq OWNED BY public.schedule_event.id;

CREATE TABLE public.scrape (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    html text NOT NULL,
    url text NOT NULL,
    duration_sec integer NOT NULL,
    parsed jsonb NOT NULL
);

CREATE SEQUENCE public.scrape_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.scrape_id_seq OWNED BY public.scrape.id;

CREATE TABLE public.section_historical (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    section_id integer NOT NULL,
    title character varying(255) NOT NULL,
    "position" text NOT NULL,
    recipe_historical_id integer NOT NULL,
    team_id integer
);

CREATE SEQUENCE public.section_historical_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.section_historical_id_seq OWNED BY public.section_historical.id;

CREATE TABLE public.socialaccount_socialaccount (
    id integer NOT NULL,
    provider character varying(30) NOT NULL,
    uid character varying(191) NOT NULL,
    last_login timestamp with time zone NOT NULL,
    date_joined timestamp with time zone NOT NULL,
    extra_data text NOT NULL,
    user_id integer NOT NULL
);

CREATE SEQUENCE public.socialaccount_socialaccount_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.socialaccount_socialaccount_id_seq OWNED BY public.socialaccount_socialaccount.id;

CREATE TABLE public.socialaccount_socialapp (
    id integer NOT NULL,
    provider character varying(30) NOT NULL,
    name character varying(40) NOT NULL,
    client_id character varying(191) NOT NULL,
    secret character varying(191) NOT NULL,
    key character varying(191) NOT NULL
);

CREATE SEQUENCE public.socialaccount_socialapp_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.socialaccount_socialapp_id_seq OWNED BY public.socialaccount_socialapp.id;

CREATE TABLE public.socialaccount_socialapp_sites (
    id integer NOT NULL,
    socialapp_id integer NOT NULL,
    site_id integer NOT NULL
);

CREATE SEQUENCE public.socialaccount_socialapp_sites_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.socialaccount_socialapp_sites_id_seq OWNED BY public.socialaccount_socialapp_sites.id;

CREATE TABLE public.socialaccount_socialtoken (
    id integer NOT NULL,
    token text NOT NULL,
    token_secret text NOT NULL,
    expires_at timestamp with time zone,
    account_id integer NOT NULL,
    app_id integer NOT NULL
);

CREATE SEQUENCE public.socialaccount_socialtoken_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.socialaccount_socialtoken_id_seq OWNED BY public.socialaccount_socialtoken.id;

CREATE TABLE public.softdelete_changeset (
    id integer NOT NULL,
    created_date timestamp with time zone NOT NULL,
    object_id character varying(100) NOT NULL,
    content_type_id integer NOT NULL
);

CREATE SEQUENCE public.softdelete_changeset_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.softdelete_changeset_id_seq OWNED BY public.softdelete_changeset.id;

CREATE TABLE public.softdelete_softdeleterecord (
    id integer NOT NULL,
    created_date timestamp with time zone NOT NULL,
    object_id character varying(100) NOT NULL,
    changeset_id integer NOT NULL,
    content_type_id integer NOT NULL
);

CREATE SEQUENCE public.softdelete_softdeleterecord_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.softdelete_softdeleterecord_id_seq OWNED BY public.softdelete_softdeleterecord.id;

CREATE TABLE public.step_historical (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    step_id integer NOT NULL,
    text text NOT NULL,
    "position" text NOT NULL,
    recipe_historical_id integer NOT NULL,
    team_id integer
);

CREATE SEQUENCE public.step_historical_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.step_historical_id_seq OWNED BY public.step_historical.id;

CREATE TABLE public.timeline_event (
    id integer NOT NULL,
    created timestamp with time zone NOT NULL,
    modified timestamp with time zone NOT NULL,
    action character varying(255) NOT NULL,
    created_by_id integer,
    recipe_id integer NOT NULL,
    upload_id integer
);

CREATE SEQUENCE public.timeline_event_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.timeline_event_id_seq OWNED BY public.timeline_event.id;

CREATE TABLE public.user_sessions_session (
    session_key character varying(40) NOT NULL,
    session_data text NOT NULL,
    expire_date timestamp with time zone NOT NULL,
    user_agent character varying(200),
    last_activity timestamp with time zone NOT NULL,
    ip inet,
    user_id integer
);

ALTER TABLE ONLY public.account_emailaddress ALTER COLUMN id SET DEFAULT nextval('public.account_emailaddress_id_seq'::regclass);

ALTER TABLE ONLY public.account_emailconfirmation ALTER COLUMN id SET DEFAULT nextval('public.account_emailconfirmation_id_seq'::regclass);

ALTER TABLE ONLY public.auth_group ALTER COLUMN id SET DEFAULT nextval('public.auth_group_id_seq'::regclass);

ALTER TABLE ONLY public.auth_group_permissions ALTER COLUMN id SET DEFAULT nextval('public.auth_group_permissions_id_seq'::regclass);

ALTER TABLE ONLY public.auth_permission ALTER COLUMN id SET DEFAULT nextval('public.auth_permission_id_seq'::regclass);

ALTER TABLE ONLY public.core_calendar ALTER COLUMN id SET DEFAULT nextval('public.core_calendar_id_seq'::regclass);

ALTER TABLE ONLY public.core_ingredient ALTER COLUMN id SET DEFAULT nextval('public.core_ingredient_id_seq'::regclass);

ALTER TABLE ONLY public.core_invite ALTER COLUMN id SET DEFAULT nextval('public.core_invite_id_seq'::regclass);

ALTER TABLE ONLY public.core_membership ALTER COLUMN id SET DEFAULT nextval('public.core_membership_id_seq'::regclass);

ALTER TABLE ONLY public.core_myuser ALTER COLUMN id SET DEFAULT nextval('public.core_myuser_id_seq'::regclass);

ALTER TABLE ONLY public.core_note ALTER COLUMN id SET DEFAULT nextval('public.core_note_id_seq'::regclass);

ALTER TABLE ONLY public.core_reaction ALTER COLUMN id SET DEFAULT nextval('public.core_reaction_id_seq'::regclass);

ALTER TABLE ONLY public.core_recipe ALTER COLUMN id SET DEFAULT nextval('public.core_recipe_id_seq'::regclass);

ALTER TABLE ONLY public.core_recipechange ALTER COLUMN id SET DEFAULT nextval('public.core_recipechange_id_seq'::regclass);

ALTER TABLE ONLY public.core_scheduledrecipe ALTER COLUMN id SET DEFAULT nextval('public.core_scheduledrecipe_id_seq'::regclass);

ALTER TABLE ONLY public.core_section ALTER COLUMN id SET DEFAULT nextval('public.core_section_id_seq'::regclass);

ALTER TABLE ONLY public.core_shoppinglist ALTER COLUMN id SET DEFAULT nextval('public.core_shoppinglist_id_seq'::regclass);

ALTER TABLE ONLY public.core_step ALTER COLUMN id SET DEFAULT nextval('public.core_step_id_seq'::regclass);

ALTER TABLE ONLY public.core_team ALTER COLUMN id SET DEFAULT nextval('public.core_team_id_seq'::regclass);

ALTER TABLE ONLY public.core_upload ALTER COLUMN id SET DEFAULT nextval('public.core_upload_id_seq'::regclass);

ALTER TABLE ONLY public.django_admin_log ALTER COLUMN id SET DEFAULT nextval('public.django_admin_log_id_seq'::regclass);

ALTER TABLE ONLY public.django_content_type ALTER COLUMN id SET DEFAULT nextval('public.django_content_type_id_seq'::regclass);

ALTER TABLE ONLY public.django_migrations ALTER COLUMN id SET DEFAULT nextval('public.django_migrations_id_seq'::regclass);

ALTER TABLE ONLY public.django_site ALTER COLUMN id SET DEFAULT nextval('public.django_site_id_seq'::regclass);

ALTER TABLE ONLY public.ingredient_historical ALTER COLUMN id SET DEFAULT nextval('public.ingredient_historical_id_seq'::regclass);

ALTER TABLE ONLY public.note_historical ALTER COLUMN id SET DEFAULT nextval('public.note_historical_id_seq'::regclass);

ALTER TABLE ONLY public.recipe_cook_checklist_check ALTER COLUMN id SET DEFAULT nextval('public.recipe_cook_checklist_check_id_seq'::regclass);

ALTER TABLE ONLY public.recipe_favorite ALTER COLUMN id SET DEFAULT nextval('public.recipe_favorite_id_seq'::regclass);

ALTER TABLE ONLY public.recipe_historical ALTER COLUMN id SET DEFAULT nextval('public.recipe_historical_id_seq'::regclass);

ALTER TABLE ONLY public.recipe_index_queue ALTER COLUMN id SET DEFAULT nextval('public.recipe_index_queue_id_seq'::regclass);

ALTER TABLE ONLY public.recipe_view ALTER COLUMN id SET DEFAULT nextval('public.recipe_view_id_seq'::regclass);

ALTER TABLE ONLY public.schedule_event ALTER COLUMN id SET DEFAULT nextval('public.schedule_event_id_seq'::regclass);

ALTER TABLE ONLY public.scrape ALTER COLUMN id SET DEFAULT nextval('public.scrape_id_seq'::regclass);

ALTER TABLE ONLY public.section_historical ALTER COLUMN id SET DEFAULT nextval('public.section_historical_id_seq'::regclass);

ALTER TABLE ONLY public.socialaccount_socialaccount ALTER COLUMN id SET DEFAULT nextval('public.socialaccount_socialaccount_id_seq'::regclass);

ALTER TABLE ONLY public.socialaccount_socialapp ALTER COLUMN id SET DEFAULT nextval('public.socialaccount_socialapp_id_seq'::regclass);

ALTER TABLE ONLY public.socialaccount_socialapp_sites ALTER COLUMN id SET DEFAULT nextval('public.socialaccount_socialapp_sites_id_seq'::regclass);

ALTER TABLE ONLY public.socialaccount_socialtoken ALTER COLUMN id SET DEFAULT nextval('public.socialaccount_socialtoken_id_seq'::regclass);

ALTER TABLE ONLY public.softdelete_changeset ALTER COLUMN id SET DEFAULT nextval('public.softdelete_changeset_id_seq'::regclass);

ALTER TABLE ONLY public.softdelete_softdeleterecord ALTER COLUMN id SET DEFAULT nextval('public.softdelete_softdeleterecord_id_seq'::regclass);

ALTER TABLE ONLY public.step_historical ALTER COLUMN id SET DEFAULT nextval('public.step_historical_id_seq'::regclass);

ALTER TABLE ONLY public.timeline_event ALTER COLUMN id SET DEFAULT nextval('public.timeline_event_id_seq'::regclass);

ALTER TABLE ONLY public.account_emailaddress
    ADD CONSTRAINT account_emailaddress_email_key UNIQUE (email);

ALTER TABLE ONLY public.account_emailaddress
    ADD CONSTRAINT account_emailaddress_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.account_emailconfirmation
    ADD CONSTRAINT account_emailconfirmation_key_key UNIQUE (key);

ALTER TABLE ONLY public.account_emailconfirmation
    ADD CONSTRAINT account_emailconfirmation_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.auth_group
    ADD CONSTRAINT auth_group_name_key UNIQUE (name);

ALTER TABLE ONLY public.auth_group_permissions
    ADD CONSTRAINT auth_group_permissions_group_id_permission_id_0cd325b0_uniq UNIQUE (group_id, permission_id);

ALTER TABLE ONLY public.auth_group_permissions
    ADD CONSTRAINT auth_group_permissions_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.auth_group
    ADD CONSTRAINT auth_group_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.auth_permission
    ADD CONSTRAINT auth_permission_content_type_id_codename_01ab375a_uniq UNIQUE (content_type_id, codename);

ALTER TABLE ONLY public.auth_permission
    ADD CONSTRAINT auth_permission_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_calendar
    ADD CONSTRAINT core_calendar_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_ingredient
    ADD CONSTRAINT core_ingredient_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_invite
    ADD CONSTRAINT core_invite_membership_id_key UNIQUE (membership_id);

ALTER TABLE ONLY public.core_invite
    ADD CONSTRAINT core_invite_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_membership
    ADD CONSTRAINT core_membership_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_membership
    ADD CONSTRAINT core_membership_user_id_team_id_abc1308b_uniq UNIQUE (user_id, team_id);

ALTER TABLE ONLY public.core_myuser
    ADD CONSTRAINT core_myuser_email_key UNIQUE (email);

ALTER TABLE ONLY public.core_myuser
    ADD CONSTRAINT core_myuser_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_note
    ADD CONSTRAINT core_note_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_reaction
    ADD CONSTRAINT core_reaction_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_recipe
    ADD CONSTRAINT core_recipe_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_recipechange
    ADD CONSTRAINT core_recipechange_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_scheduledrecipe
    ADD CONSTRAINT core_scheduledrecipe_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_section
    ADD CONSTRAINT core_section_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_shoppinglist
    ADD CONSTRAINT core_shoppinglist_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_step
    ADD CONSTRAINT core_step_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_team
    ADD CONSTRAINT core_team_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.django_admin_log
    ADD CONSTRAINT django_admin_log_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.django_content_type
    ADD CONSTRAINT django_content_type_app_label_model_76bd3d3b_uniq UNIQUE (app_label, model);

ALTER TABLE ONLY public.django_content_type
    ADD CONSTRAINT django_content_type_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.django_migrations
    ADD CONSTRAINT django_migrations_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.django_session
    ADD CONSTRAINT django_session_pkey PRIMARY KEY (session_key);

ALTER TABLE ONLY public.django_site
    ADD CONSTRAINT django_site_domain_a2e37b91_uniq UNIQUE (domain);

ALTER TABLE ONLY public.django_site
    ADD CONSTRAINT django_site_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.ingredient_historical
    ADD CONSTRAINT ingredient_historical_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_ingredient
    ADD CONSTRAINT ingredient_recipe_position_uniq UNIQUE (recipe_id, "position");

ALTER TABLE ONLY public.note_historical
    ADD CONSTRAINT note_historical_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_reaction
    ADD CONSTRAINT one_reaction_per_user UNIQUE (emoji, created_by_id, note_id);

ALTER TABLE ONLY public.recipe_view
    ADD CONSTRAINT one_user_view_row_per_recipe UNIQUE (recipe_id, user_id);

ALTER TABLE ONLY public.recipe_cook_checklist_check
    ADD CONSTRAINT recipe_cook_checklist_check_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.recipe_favorite
    ADD CONSTRAINT recipe_favorite_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.recipe_historical
    ADD CONSTRAINT recipe_historical_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.recipe_index_queue
    ADD CONSTRAINT recipe_index_queue_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.recipe_cook_checklist_check
    ADD CONSTRAINT recipe_ingredient_uniq UNIQUE (recipe_id, ingredient_id);

ALTER TABLE ONLY public.recipe_favorite
    ADD CONSTRAINT recipe_user_uniq UNIQUE (recipe_id, user_id);

ALTER TABLE ONLY public.recipe_view
    ADD CONSTRAINT recipe_view_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.schedule_event
    ADD CONSTRAINT schedule_event_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.scrape
    ADD CONSTRAINT scrape_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.section_historical
    ADD CONSTRAINT section_historical_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_section
    ADD CONSTRAINT section_recipe_position_uniq UNIQUE (recipe_id, "position");

ALTER TABLE ONLY public.socialaccount_socialaccount
    ADD CONSTRAINT socialaccount_socialaccount_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.socialaccount_socialaccount
    ADD CONSTRAINT socialaccount_socialaccount_provider_uid_fc810c6e_uniq UNIQUE (provider, uid);

ALTER TABLE ONLY public.socialaccount_socialapp_sites
    ADD CONSTRAINT socialaccount_socialapp__socialapp_id_site_id_71a9a768_uniq UNIQUE (socialapp_id, site_id);

ALTER TABLE ONLY public.socialaccount_socialapp
    ADD CONSTRAINT socialaccount_socialapp_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.socialaccount_socialapp_sites
    ADD CONSTRAINT socialaccount_socialapp_sites_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.socialaccount_socialtoken
    ADD CONSTRAINT socialaccount_socialtoken_app_id_account_id_fca4e0ac_uniq UNIQUE (app_id, account_id);

ALTER TABLE ONLY public.socialaccount_socialtoken
    ADD CONSTRAINT socialaccount_socialtoken_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.softdelete_changeset
    ADD CONSTRAINT softdelete_changeset_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.softdelete_softdeleterecord
    ADD CONSTRAINT softdelete_softdeleterec_changeset_id_content_typ_3c233c43_uniq UNIQUE (changeset_id, content_type_id, object_id);

ALTER TABLE ONLY public.softdelete_softdeleterecord
    ADD CONSTRAINT softdelete_softdeleterecord_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.step_historical
    ADD CONSTRAINT step_historical_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.core_step
    ADD CONSTRAINT step_recipe_position_uniq UNIQUE (recipe_id, "position");

ALTER TABLE ONLY public.timeline_event
    ADD CONSTRAINT timeline_event_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.user_sessions_session
    ADD CONSTRAINT user_sessions_session_pkey PRIMARY KEY (session_key);

CREATE INDEX account_emailaddress_email_03be32b2_like ON public.account_emailaddress USING btree (email varchar_pattern_ops);

CREATE INDEX account_emailaddress_user_id_2c513194 ON public.account_emailaddress USING btree (user_id);

CREATE INDEX account_emailconfirmation_email_address_id_5b7f8c58 ON public.account_emailconfirmation USING btree (email_address_id);

CREATE INDEX account_emailconfirmation_key_f43612bd_like ON public.account_emailconfirmation USING btree (key varchar_pattern_ops);

CREATE INDEX auth_group_name_a6ea08ec_like ON public.auth_group USING btree (name varchar_pattern_ops);

CREATE INDEX auth_group_permissions_group_id_b120cbf9 ON public.auth_group_permissions USING btree (group_id);

CREATE INDEX auth_group_permissions_permission_id_84c5c92e ON public.auth_group_permissions USING btree (permission_id);

CREATE INDEX auth_permission_content_type_id_2f476e4b ON public.auth_permission USING btree (content_type_id);

CREATE INDEX core_calendar_team_id_18ae506e ON public.core_calendar USING btree (team_id);

CREATE INDEX core_ingredient_recipe_id_99190d75 ON public.core_ingredient USING btree (recipe_id);

CREATE INDEX core_invite_creator_id_e053f02c ON public.core_invite USING btree (creator_id);

CREATE INDEX core_membership_team_id_1b38eaf5 ON public.core_membership USING btree (team_id);

CREATE INDEX core_membership_user_id_f9b5780b ON public.core_membership USING btree (user_id);

CREATE INDEX core_myuser_pinned_calendar_id_a5c24da6 ON public.core_myuser USING btree (pinned_calendar_id);

CREATE INDEX core_myuser_profile_upload_id_7709a088 ON public.core_myuser USING btree (profile_upload_id);

CREATE INDEX core_myuser_schedule_team_id_444bba58 ON public.core_myuser USING btree (schedule_team_id);

CREATE INDEX core_note_created_by_id_09e230fd ON public.core_note USING btree (created_by_id);

CREATE INDEX core_note_last_modified_by_id_9f16c5ea ON public.core_note USING btree (last_modified_by_id);

CREATE INDEX core_note_recipe_id_11f4fc7e ON public.core_note USING btree (recipe_id);

CREATE INDEX core_reaction_created_by_id_77f09e2d ON public.core_reaction USING btree (created_by_id);

CREATE INDEX core_reaction_note_id_52ca6e4b ON public.core_reaction USING btree (note_id);

CREATE INDEX core_recipe_primary_image_id_eeb32f4f ON public.core_recipe USING btree (primary_image_id);

CREATE INDEX core_recipe_scrape_id_20825ca9 ON public.core_recipe USING btree (scrape_id);

CREATE INDEX core_recipe_team_id_a2aeb7c5 ON public.core_recipe USING btree (team_id);

CREATE INDEX core_recipechange_actor_id_d1833dab ON public.core_recipechange USING btree (actor_id);

CREATE INDEX core_recipechange_recipe_id_7165eabb ON public.core_recipechange USING btree (recipe_id);

CREATE INDEX core_scheduledrecipe_calendar_id_7cf377b0 ON public.core_scheduledrecipe USING btree (calendar_id);

CREATE INDEX core_scheduledrecipe_created_by_id_6ba7433e ON public.core_scheduledrecipe USING btree (created_by_id);

CREATE INDEX core_scheduledrecipe_recipe_id_d8fe11da ON public.core_scheduledrecipe USING btree (recipe_id);

CREATE INDEX core_scheduledrecipe_team_id_f1581445 ON public.core_scheduledrecipe USING btree (team_id);

CREATE INDEX core_section_recipe_id_3a9b4d44 ON public.core_section USING btree (recipe_id);

CREATE INDEX core_step_recipe_id_175aa1d8 ON public.core_step USING btree (recipe_id);

CREATE INDEX core_upload_created_by_id_4d228b9e ON public.core_upload USING btree (created_by_id);

CREATE INDEX core_upload_note_id_e0c01e6b ON public.core_upload USING btree (note_id);

CREATE INDEX core_upload_profile_id_9fba6be2 ON public.core_upload USING btree (profile_id);

CREATE INDEX core_upload_recipe_id_7ea8dfca ON public.core_upload USING btree (recipe_id);

CREATE INDEX core_upload_scraped_by_id_94017b07 ON public.core_upload USING btree (scraped_by_id);

CREATE INDEX django_admin_log_content_type_id_c4bce8eb ON public.django_admin_log USING btree (content_type_id);

CREATE INDEX django_admin_log_user_id_c564eba6 ON public.django_admin_log USING btree (user_id);

CREATE INDEX django_session_expire_date_a5c62663 ON public.django_session USING btree (expire_date);

CREATE INDEX django_session_session_key_c0390e0f_like ON public.django_session USING btree (session_key varchar_pattern_ops);

CREATE INDEX django_site_domain_a2e37b91_like ON public.django_site USING btree (domain varchar_pattern_ops);

CREATE INDEX ingredient_historical_recipe_historical_id_e0e0ee84 ON public.ingredient_historical USING btree (recipe_historical_id);

CREATE INDEX ingredient_historical_team_id_c6d251c2 ON public.ingredient_historical USING btree (team_id);

CREATE INDEX note_historical_actor_id_e3c9aad9 ON public.note_historical USING btree (actor_id);

CREATE INDEX note_historical_note_id_ef9e7278 ON public.note_historical USING btree (note_id);

CREATE INDEX recipe_cook_checklist_check_ingredient_id_34366863 ON public.recipe_cook_checklist_check USING btree (ingredient_id);

CREATE INDEX recipe_cook_checklist_check_recipe_id_9fcfea61 ON public.recipe_cook_checklist_check USING btree (recipe_id);

CREATE INDEX recipe_favorite_recipe_id_0cffd325 ON public.recipe_favorite USING btree (recipe_id);

CREATE INDEX recipe_favorite_user_id_0051422f ON public.recipe_favorite USING btree (user_id);

CREATE INDEX recipe_historical_actor_id_337e57ae ON public.recipe_historical USING btree (actor_id);

CREATE INDEX recipe_historical_primary_image_id_933bd3df ON public.recipe_historical USING btree (primary_image_id);

CREATE INDEX recipe_historical_recipe_id_917d3539 ON public.recipe_historical USING btree (recipe_id);

CREATE INDEX recipe_historical_team_id_1421c15f ON public.recipe_historical USING btree (team_id);

CREATE INDEX recipe_team_created ON public.core_recipe USING btree (team_id, created DESC);

CREATE INDEX recipe_view_recipe_id_6e9ba3c2 ON public.recipe_view USING btree (recipe_id);

CREATE INDEX recipe_view_user_id_7b1643f9 ON public.recipe_view USING btree (user_id);

CREATE INDEX recipe_view_user_last_visited ON public.recipe_view USING btree (user_id, last_visited_at DESC);

CREATE INDEX schedule_event_actor_id_4c0a3b61 ON public.schedule_event USING btree (actor_id);

CREATE INDEX schedule_event_scheduled_recipe_id_7d941b22 ON public.schedule_event USING btree (scheduled_recipe_id);

CREATE INDEX scheduled_recipe_calendar_on ON public.core_scheduledrecipe USING btree (calendar_id, "on");

CREATE INDEX section_historical_recipe_historical_id_30fc1c68 ON public.section_historical USING btree (recipe_historical_id);

CREATE INDEX section_historical_team_id_b7d16f68 ON public.section_historical USING btree (team_id);

CREATE INDEX socialaccount_socialaccount_user_id_8146e70c ON public.socialaccount_socialaccount USING btree (user_id);

CREATE INDEX socialaccount_socialapp_sites_site_id_2579dee5 ON public.socialaccount_socialapp_sites USING btree (site_id);

CREATE INDEX socialaccount_socialapp_sites_socialapp_id_97fb6e7d ON public.socialaccount_socialapp_sites USING btree (socialapp_id);

CREATE INDEX socialaccount_socialtoken_account_id_951f210e ON public.socialaccount_socialtoken USING btree (account_id);

CREATE INDEX socialaccount_socialtoken_app_id_636a42d7 ON public.socialaccount_socialtoken USING btree (app_id);

CREATE INDEX softdelete_changeset_content_type_id_121bb923 ON public.softdelete_changeset USING btree (content_type_id);

CREATE INDEX softdelete_changeset_content_type_id_object_id_9cc85984_idx ON public.softdelete_changeset USING btree (content_type_id, object_id);

CREATE INDEX softdelete_softdeleterec_content_type_id_object_i_4de3f07d_idx ON public.softdelete_softdeleterecord USING btree (content_type_id, object_id);

CREATE INDEX softdelete_softdeleterecord_changeset_id_077905cb ON public.softdelete_softdeleterecord USING btree (changeset_id);

CREATE INDEX softdelete_softdeleterecord_content_type_id_58770c81 ON public.softdelete_softdeleterecord USING btree (content_type_id);

CREATE INDEX step_historical_recipe_historical_id_8fa7479d ON public.step_historical USING btree (recipe_historical_id);

CREATE INDEX step_historical_team_id_d7a5d6fb ON public.step_historical USING btree (team_id);

CREATE INDEX timeline_event_created_by_id_f6e6f8c6 ON public.timeline_event USING btree (created_by_id);

CREATE INDEX timeline_event_recipe_id_c50c2b19 ON public.timeline_event USING btree (recipe_id);

CREATE INDEX timeline_event_upload_id_36bdd54e ON public.timeline_event USING btree (upload_id);

CREATE INDEX user_sessions_session_expire_date_48810852 ON public.user_sessions_session USING btree (expire_date);

CREATE INDEX user_sessions_session_session_key_d9ce4cca_like ON public.user_sessions_session USING btree (session_key varchar_pattern_ops);

CREATE INDEX user_sessions_session_user_id_c6dc9ffa ON public.user_sessions_session USING btree (user_id);

CREATE TRIGGER ingredient_modified_trigger AFTER INSERT OR DELETE OR UPDATE ON public.core_ingredient FOR EACH ROW EXECUTE FUNCTION public.update_core_ingredient_indexing();

CREATE TRIGGER notify_index_updated_trigger AFTER INSERT OR UPDATE ON public.recipe_index_queue FOR EACH STATEMENT EXECUTE FUNCTION public.notify_index_updated();

CREATE TRIGGER recipe_modified_trigger AFTER INSERT OR DELETE OR UPDATE ON public.core_recipe FOR EACH ROW EXECUTE FUNCTION public.update_core_recipe_indexing();

ALTER TABLE ONLY public.account_emailaddress
    ADD CONSTRAINT account_emailaddress_user_id_2c513194_fk FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.account_emailconfirmation
    ADD CONSTRAINT account_emailconfirmation_email_address_id_5b7f8c58_fk FOREIGN KEY (email_address_id) REFERENCES public.account_emailaddress(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.auth_group_permissions
    ADD CONSTRAINT auth_group_permissio_permission_id_84c5c92e_fk_auth_perm FOREIGN KEY (permission_id) REFERENCES public.auth_permission(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.auth_group_permissions
    ADD CONSTRAINT auth_group_permissions_group_id_b120cbf9_fk_auth_group_id FOREIGN KEY (group_id) REFERENCES public.auth_group(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.auth_permission
    ADD CONSTRAINT auth_permission_content_type_id_2f476e4b_fk_django_co FOREIGN KEY (content_type_id) REFERENCES public.django_content_type(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_calendar
    ADD CONSTRAINT core_calendar_team_id_18ae506e_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_ingredient
    ADD CONSTRAINT core_ingredient_recipe_id_99190d75_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_invite
    ADD CONSTRAINT core_invite_creator_id_e053f02c_fk FOREIGN KEY (creator_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_invite
    ADD CONSTRAINT core_invite_membership_id_2af28742_fk_core_membership_id FOREIGN KEY (membership_id) REFERENCES public.core_membership(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_membership
    ADD CONSTRAINT core_membership_team_id_1b38eaf5_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_membership
    ADD CONSTRAINT core_membership_user_id_f9b5780b_fk FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_myuser
    ADD CONSTRAINT core_myuser_pinned_calendar_id_a5c24da6_fk_core_calendar_id FOREIGN KEY (pinned_calendar_id) REFERENCES public.core_calendar(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_myuser
    ADD CONSTRAINT core_myuser_profile_upload_id_7709a088_fk_core_upload_id FOREIGN KEY (profile_upload_id) REFERENCES public.core_upload(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_myuser
    ADD CONSTRAINT core_myuser_schedule_team_id_444bba58_fk_core_team_id FOREIGN KEY (schedule_team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_note
    ADD CONSTRAINT core_note_created_by_id_09e230fd_fk_core_myuser_id FOREIGN KEY (created_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_note
    ADD CONSTRAINT core_note_last_modified_by_id_9f16c5ea_fk_core_myuser_id FOREIGN KEY (last_modified_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_note
    ADD CONSTRAINT core_note_recipe_id_11f4fc7e_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_reaction
    ADD CONSTRAINT core_reaction_created_by_id_77f09e2d_fk_core_myuser_id FOREIGN KEY (created_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_reaction
    ADD CONSTRAINT core_reaction_note_id_52ca6e4b_fk_core_note_id FOREIGN KEY (note_id) REFERENCES public.core_note(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_recipe
    ADD CONSTRAINT core_recipe_primary_image_id_eeb32f4f_fk_core_upload_id FOREIGN KEY (primary_image_id) REFERENCES public.core_upload(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_recipe
    ADD CONSTRAINT core_recipe_scrape_id_20825ca9_fk_scrape_id FOREIGN KEY (scrape_id) REFERENCES public.scrape(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_recipe
    ADD CONSTRAINT core_recipe_team_id_a2aeb7c5_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_recipechange
    ADD CONSTRAINT core_recipechange_actor_id_d1833dab_fk_core_myuser_id FOREIGN KEY (actor_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_recipechange
    ADD CONSTRAINT core_recipechange_recipe_id_7165eabb_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_scheduledrecipe
    ADD CONSTRAINT core_scheduledrecipe_calendar_id_7cf377b0_fk_core_calendar_id FOREIGN KEY (calendar_id) REFERENCES public.core_calendar(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_scheduledrecipe
    ADD CONSTRAINT core_scheduledrecipe_created_by_id_6ba7433e_fk_core_myuser_id FOREIGN KEY (created_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_scheduledrecipe
    ADD CONSTRAINT core_scheduledrecipe_recipe_id_d8fe11da_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_scheduledrecipe
    ADD CONSTRAINT core_scheduledrecipe_team_id_f1581445_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_section
    ADD CONSTRAINT core_section_recipe_id_3a9b4d44_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_step
    ADD CONSTRAINT core_step_recipe_id_175aa1d8_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_created_by_id_4d228b9e_fk_core_myuser_id FOREIGN KEY (created_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_note_id_e0c01e6b_fk_core_note_id FOREIGN KEY (note_id) REFERENCES public.core_note(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_profile_id_9fba6be2_fk_core_myuser_id FOREIGN KEY (profile_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_recipe_id_7ea8dfca_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.core_upload
    ADD CONSTRAINT core_upload_scraped_by_id_94017b07_fk_core_myuser_id FOREIGN KEY (scraped_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.django_admin_log
    ADD CONSTRAINT django_admin_log_content_type_id_c4bce8eb_fk_django_co FOREIGN KEY (content_type_id) REFERENCES public.django_content_type(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.django_admin_log
    ADD CONSTRAINT django_admin_log_user_id_c564eba6_fk FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.ingredient_historical
    ADD CONSTRAINT ingredient_historica_recipe_historical_id_e0e0ee84_fk_recipe_hi FOREIGN KEY (recipe_historical_id) REFERENCES public.recipe_historical(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.ingredient_historical
    ADD CONSTRAINT ingredient_historical_team_id_c6d251c2_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.note_historical
    ADD CONSTRAINT note_historical_actor_id_e3c9aad9_fk_core_myuser_id FOREIGN KEY (actor_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.note_historical
    ADD CONSTRAINT note_historical_note_id_ef9e7278_fk_core_note_id FOREIGN KEY (note_id) REFERENCES public.core_note(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_cook_checklist_check
    ADD CONSTRAINT recipe_cook_checklis_ingredient_id_34366863_fk_core_ingr FOREIGN KEY (ingredient_id) REFERENCES public.core_ingredient(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_cook_checklist_check
    ADD CONSTRAINT recipe_cook_checklis_recipe_id_9fcfea61_fk_core_reci FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_favorite
    ADD CONSTRAINT recipe_favorite_recipe_id_0cffd325_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_favorite
    ADD CONSTRAINT recipe_favorite_user_id_0051422f_fk_core_myuser_id FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_historical
    ADD CONSTRAINT recipe_historical_actor_id_337e57ae_fk_core_myuser_id FOREIGN KEY (actor_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_historical
    ADD CONSTRAINT recipe_historical_primary_image_id_933bd3df_fk_core_upload_id FOREIGN KEY (primary_image_id) REFERENCES public.core_upload(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_historical
    ADD CONSTRAINT recipe_historical_recipe_id_917d3539_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_historical
    ADD CONSTRAINT recipe_historical_team_id_1421c15f_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_view
    ADD CONSTRAINT recipe_view_recipe_id_6e9ba3c2_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.recipe_view
    ADD CONSTRAINT recipe_view_user_id_7b1643f9_fk_core_myuser_id FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.schedule_event
    ADD CONSTRAINT schedule_event_actor_id_4c0a3b61_fk_core_myuser_id FOREIGN KEY (actor_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.schedule_event
    ADD CONSTRAINT schedule_event_scheduled_recipe_id_7d941b22_fk_core_sche FOREIGN KEY (scheduled_recipe_id) REFERENCES public.core_scheduledrecipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.section_historical
    ADD CONSTRAINT section_historical_recipe_historical_id_30fc1c68_fk_recipe_hi FOREIGN KEY (recipe_historical_id) REFERENCES public.recipe_historical(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.section_historical
    ADD CONSTRAINT section_historical_team_id_b7d16f68_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.socialaccount_socialtoken
    ADD CONSTRAINT socialaccount_social_account_id_951f210e_fk_socialacc FOREIGN KEY (account_id) REFERENCES public.socialaccount_socialaccount(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.socialaccount_socialtoken
    ADD CONSTRAINT socialaccount_social_app_id_636a42d7_fk_socialacc FOREIGN KEY (app_id) REFERENCES public.socialaccount_socialapp(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.socialaccount_socialapp_sites
    ADD CONSTRAINT socialaccount_social_site_id_2579dee5_fk_django_si FOREIGN KEY (site_id) REFERENCES public.django_site(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.socialaccount_socialapp_sites
    ADD CONSTRAINT socialaccount_social_socialapp_id_97fb6e7d_fk_socialacc FOREIGN KEY (socialapp_id) REFERENCES public.socialaccount_socialapp(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.socialaccount_socialaccount
    ADD CONSTRAINT socialaccount_socialaccount_user_id_8146e70c_fk FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.softdelete_changeset
    ADD CONSTRAINT softdelete_changeset_content_type_id_121bb923_fk_django_co FOREIGN KEY (content_type_id) REFERENCES public.django_content_type(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.softdelete_softdeleterecord
    ADD CONSTRAINT softdelete_softdelet_changeset_id_077905cb_fk_softdelet FOREIGN KEY (changeset_id) REFERENCES public.softdelete_changeset(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.softdelete_softdeleterecord
    ADD CONSTRAINT softdelete_softdelet_content_type_id_58770c81_fk_django_co FOREIGN KEY (content_type_id) REFERENCES public.django_content_type(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.step_historical
    ADD CONSTRAINT step_historical_recipe_historical_id_8fa7479d_fk_recipe_hi FOREIGN KEY (recipe_historical_id) REFERENCES public.recipe_historical(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.step_historical
    ADD CONSTRAINT step_historical_team_id_d7a5d6fb_fk_core_team_id FOREIGN KEY (team_id) REFERENCES public.core_team(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.timeline_event
    ADD CONSTRAINT timeline_event_created_by_id_f6e6f8c6_fk_core_myuser_id FOREIGN KEY (created_by_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.timeline_event
    ADD CONSTRAINT timeline_event_recipe_id_c50c2b19_fk_core_recipe_id FOREIGN KEY (recipe_id) REFERENCES public.core_recipe(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.timeline_event
    ADD CONSTRAINT timeline_event_upload_id_36bdd54e_fk_core_upload_id FOREIGN KEY (upload_id) REFERENCES public.core_upload(id) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.user_sessions_session
    ADD CONSTRAINT user_sessions_session_user_id_c6dc9ffa_fk_core_myuser_id FOREIGN KEY (user_id) REFERENCES public.core_myuser(id) DEFERRABLE INITIALLY DEFERRED;

