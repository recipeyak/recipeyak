--! ical_user_calendar : (pinned_calendar_id?)
--- The pinned calendar of the first user with this team's secret key, like
--- `User.objects.filter(...).first()`. Like Django's, the membership needn't
--- be active.
SELECT u.pinned_calendar_id
FROM core_myuser u
JOIN core_membership m ON m.user_id = u.id
WHERE m.team_id = :team_id AND m.calendar_secret_key = :secret_key
ORDER BY u.id
LIMIT 1;

--! ical_team_name
--- The team's name, if its calendar sync is on for this secret key.
SELECT t.name
FROM core_membership m
JOIN core_team t ON t.id = m.team_id
WHERE m.calendar_sync_enabled
  AND m.team_id = :team_id
  AND m.calendar_secret_key = :secret_key
LIMIT 1;

--! ical_events (calendar_id?) : (recipe_time?)
--- The calendar's recipes scheduled in the last 2 years, by day, then by id
--- where Django's order is arbitrary.
SELECT s.id, s."on", s.created, r.id AS recipe_id, r."time" AS recipe_time, r.name AS recipe_name
FROM core_scheduledrecipe s
JOIN core_recipe r ON r.id = s.recipe_id
WHERE s.created > now() - '2 years'::interval
  AND s.team_id = :team_id
  AND s.calendar_id = :calendar_id
ORDER BY s."on", s.id;
