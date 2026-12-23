--! delete_old_cook_checklists
--- Checklists nobody has touched for a day, 10 recipes at a time.
DELETE FROM recipe_cook_checklist_check
WHERE recipe_id IN (
    SELECT recipe_id
    FROM recipe_cook_checklist_check
    GROUP BY recipe_id
    HAVING max(modified) < now() - '24 hours'::interval
    LIMIT 10
);

--! recipe_index_queue
--- Recipes that changed since they were last sent to Algolia. Triggers add them.
SELECT id, recipe_id, deleted FROM recipe_index_queue;

--! delete_from_recipe_index_queue
DELETE FROM recipe_index_queue WHERE id = ANY(:ids);

--! recipes_to_index
--- Algolia's copy of the recipes, as JSON.
SELECT
json_object(
    'objectID': id,
    'id': id,
    'name': name,
    'author': author,
    'source': source,
    'time': time,
    'servings': servings,
    'archived': archived_at is distinct from null,
    'archived_at': archived_at,
    'tags': tags,
    'team_id': team_id,
    'primary_image': (
        select json_object(
            'url': 'https://images-cdn.recipeyak.com/' || "key" ,
            'background_url': "background_url",
            'created_by_id': "created_by_id"
        )
        from core_upload
        where core_upload.id = core_recipe.primary_image_id
    ),
    'archived_by_id': (
        select
            created_by_id
        from (
            select distinct on (recipe_id)
                recipe_id,
                action,
                created_by_id
            from
                timeline_event
            where
                action in ('archived', 'unarchived')
            order by
                recipe_id,
                created desc
        ) sub
        where
            action = 'archived'
            and created_by_id is not null
            and recipe_id = core_recipe.id
    ),
    'favorite_by_user_id': (
        select json_agg(distinct user_id)
        from recipe_favorite
        where recipe_id = core_recipe.id
    ),
    'created_by_id': (
        select
            created_by_id
        from
            timeline_event
        where recipe_id = core_recipe.id
            and action = 'created'
        limit 1
    ),
    'scheduled_by_id': (
        select json_agg(distinct created_by_id)
        from core_scheduledrecipe
        where recipe_id = core_recipe.id
            and created_by_id is not null
    ),
    'scheduled_count': (
        SELECT
            count(*)
        FROM
            core_scheduledrecipe
        WHERE
            core_scheduledrecipe.recipe_id = core_recipe.id
            and core_scheduledrecipe.on > (now() - '1.5 years'::interval)
            and core_scheduledrecipe.on < now()
    ),
    'scheduled_count_all_time': (
        SELECT
            count(*)
        FROM
            core_scheduledrecipe
        WHERE
            core_scheduledrecipe.recipe_id = core_recipe.id
    ),
    'ingredients': (
        SELECT
            json_agg(ingredient)
        FROM (
            SELECT
                json_object(
                    'id': id,
                    'description': "description",
                    'quantity_name': "quantity" || ' ' || "name",
                    'quantity_name_description': "quantity" || ' ' || "name" || ', ' || "description",
                    'recipe_id': "recipe_id",
                    'quantity': "quantity",
                    'name': "name",
                    'optional': "optional"
                ) AS ingredient
            FROM
                core_ingredient
            WHERE
                recipe_id = core_recipe.id
            ORDER BY
                position ASC
        ) sub
    )
)::text AS recipe
FROM
core_recipe
WHERE
team_id IS NOT NULL
and (core_recipe.id = ANY(:recipe_ids) or :all);

--! uploads_without_placeholder
--- Newest first, so ones that keep failing can't hold up the rest.
SELECT id, key
FROM core_upload
WHERE completed
    AND background_url IS NULL
    AND (note_id IS NOT NULL OR recipe_id IS NOT NULL)
    AND content_type LIKE 'image/%'
ORDER BY id DESC
LIMIT 50;

--! set_upload_placeholder
UPDATE core_upload SET background_url = :background_url
WHERE id = :id AND background_url IS NULL;
