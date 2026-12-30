// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct SessionUserParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub session_key_hash: T1,
    pub session_key: T2,
}
#[derive(Clone, Copy, Debug)]
pub struct HasTeamConnectionParams {
    pub user_b: i32,
    pub user_a: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct UserStatsParams {
    pub viewer_id: i32,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct UserActivityParams {
    pub viewer_id: i32,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct UpdateUserParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
> {
    pub name: Option<T1>,
    pub schedule_team_id: Option<i32>,
    pub theme_day: Option<T2>,
    pub theme_night: Option<T3>,
    pub theme_mode: Option<T4>,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct SessionUser {
    pub id: i32,
    pub schedule_team_id: Option<i32>,
    pub pinned_calendar_id: Option<i32>,
    pub session_key: String,
    pub is_stale: bool,
}
pub struct SessionUserBorrowed<'a> {
    pub id: i32,
    pub schedule_team_id: Option<i32>,
    pub pinned_calendar_id: Option<i32>,
    pub session_key: &'a str,
    pub is_stale: bool,
}
impl<'a> From<SessionUserBorrowed<'a>> for SessionUser {
    fn from(
        SessionUserBorrowed {
            id,
            schedule_team_id,
            pinned_calendar_id,
            session_key,
            is_stale,
        }: SessionUserBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            schedule_team_id,
            pinned_calendar_id,
            session_key: session_key.into(),
            is_stale,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserProfile {
    pub id: i32,
    pub name: Option<String>,
    pub email: String,
    pub theme_day: String,
    pub theme_night: String,
    pub theme_mode: String,
    pub schedule_team_id: Option<i32>,
    pub pinned_calendar_id: Option<i32>,
    pub created: chrono::NaiveDate,
    pub profile_key: Option<String>,
}
pub struct UserProfileBorrowed<'a> {
    pub id: i32,
    pub name: Option<&'a str>,
    pub email: &'a str,
    pub theme_day: &'a str,
    pub theme_night: &'a str,
    pub theme_mode: &'a str,
    pub schedule_team_id: Option<i32>,
    pub pinned_calendar_id: Option<i32>,
    pub created: chrono::NaiveDate,
    pub profile_key: Option<&'a str>,
}
impl<'a> From<UserProfileBorrowed<'a>> for UserProfile {
    fn from(
        UserProfileBorrowed {
            id,
            name,
            email,
            theme_day,
            theme_night,
            theme_mode,
            schedule_team_id,
            pinned_calendar_id,
            created,
            profile_key,
        }: UserProfileBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.map(|v| v.into()),
            email: email.into(),
            theme_day: theme_day.into(),
            theme_night: theme_night.into(),
            theme_mode: theme_mode.into(),
            schedule_team_id,
            pinned_calendar_id,
            created,
            profile_key: profile_key.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct UserStats {
    pub recipes_added: i64,
    pub recipes_archived: i64,
    pub comments: i64,
    pub scheduled: i64,
    pub photos: i64,
    pub primary_photos: i64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserActivity {
    pub recipe_id: i32,
    pub name: String,
    pub created_date: chrono::NaiveDate,
    pub created: chrono::DateTime<chrono::Utc>,
    pub note_id: Option<i32>,
    pub r#type: String,
}
pub struct UserActivityBorrowed<'a> {
    pub recipe_id: i32,
    pub name: &'a str,
    pub created_date: chrono::NaiveDate,
    pub created: chrono::DateTime<chrono::Utc>,
    pub note_id: Option<i32>,
    pub r#type: &'a str,
}
impl<'a> From<UserActivityBorrowed<'a>> for UserActivity {
    fn from(
        UserActivityBorrowed {
            recipe_id,
            name,
            created_date,
            created,
            note_id,
            r#type,
        }: UserActivityBorrowed<'a>,
    ) -> Self {
        Self {
            recipe_id,
            name: name.into(),
            created_date,
            created,
            note_id,
            r#type: r#type.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct SessionUserQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SessionUserBorrowed, tokio_postgres::Error>,
    mapper: fn(SessionUserBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SessionUserQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SessionUserBorrowed) -> R,
    ) -> SessionUserQuery<'c, 'a, 's, C, R, N> {
        SessionUserQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct UserProfileQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserProfileBorrowed, tokio_postgres::Error>,
    mapper: fn(UserProfileBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserProfileQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserProfileBorrowed) -> R,
    ) -> UserProfileQuery<'c, 'a, 's, C, R, N> {
        UserProfileQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct BoolQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<bool, tokio_postgres::Error>,
    mapper: fn(bool) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> BoolQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(bool) -> R) -> BoolQuery<'c, 'a, 's, C, R, N> {
        BoolQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct UserStatsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserStats, tokio_postgres::Error>,
    mapper: fn(UserStats) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserStatsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(UserStats) -> R) -> UserStatsQuery<'c, 'a, 's, C, R, N> {
        UserStatsQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct UserActivityQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserActivityBorrowed, tokio_postgres::Error>,
    mapper: fn(UserActivityBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserActivityQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserActivityBorrowed) -> R,
    ) -> UserActivityQuery<'c, 'a, 's, C, R, N> {
        UserActivityQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct SessionUserStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn session_user() -> SessionUserStmt {
    SessionUserStmt(
        "SELECT u.id, u.schedule_team_id, u.pinned_calendar_id, s.session_key, s.last_activity < now() - interval '1 hour' AS is_stale FROM user_sessions_session s JOIN core_myuser u ON u.id = s.user_id WHERE ( s.session_key = $1 OR (length(s.session_key) <> 64 AND s.session_key = $2) ) AND s.expire_date > now() LIMIT 1",
        None,
    )
}
impl SessionUserStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        session_key_hash: &'a T1,
        session_key: &'a T2,
    ) -> SessionUserQuery<'c, 'a, 's, C, SessionUser, 2> {
        SessionUserQuery {
            client,
            params: [session_key_hash, session_key],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SessionUserBorrowed, tokio_postgres::Error> {
                    Ok(SessionUserBorrowed {
                        id: row.try_get(0)?,
                        schedule_team_id: row.try_get(1)?,
                        pinned_calendar_id: row.try_get(2)?,
                        session_key: row.try_get(3)?,
                        is_stale: row.try_get(4)?,
                    })
                },
            mapper: |it| SessionUser::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        SessionUserParams<T1, T2>,
        SessionUserQuery<'c, 'a, 's, C, SessionUser, 2>,
        C,
    > for SessionUserStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a SessionUserParams<T1, T2>,
    ) -> SessionUserQuery<'c, 'a, 's, C, SessionUser, 2> {
        self.bind(client, &params.session_key_hash, &params.session_key)
    }
}
pub struct UserProfileStmt(&'static str, Option<tokio_postgres::Statement>);
/// The user with what `serialize_user` and `get_avatar_url` need.
pub fn user_profile() -> UserProfileStmt {
    UserProfileStmt(
        "SELECT u.id, u.name, u.email::text AS email, u.theme AS theme_day, u.theme_night, u.theme_mode, u.schedule_team_id, u.pinned_calendar_id, u.created, profile.key AS profile_key FROM core_myuser u LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE u.id = $1",
        None,
    )
}
impl UserProfileStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a i32,
    ) -> UserProfileQuery<'c, 'a, 's, C, UserProfile, 1> {
        UserProfileQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserProfileBorrowed, tokio_postgres::Error> {
                    Ok(UserProfileBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        email: row.try_get(2)?,
                        theme_day: row.try_get(3)?,
                        theme_night: row.try_get(4)?,
                        theme_mode: row.try_get(5)?,
                        schedule_team_id: row.try_get(6)?,
                        pinned_calendar_id: row.try_get(7)?,
                        created: row.try_get(8)?,
                        profile_key: row.try_get(9)?,
                    })
                },
            mapper: |it| UserProfile::from(it),
        }
    }
}
pub struct HasTeamConnectionStmt(&'static str, Option<tokio_postgres::Statement>);
/// Whether two users are both active members of a team. Django's also counts
/// invites, pending or declined.
pub fn has_team_connection() -> HasTeamConnectionStmt {
    HasTeamConnectionStmt(
        "SELECT EXISTS ( SELECT 1 FROM core_membership a JOIN core_membership b ON b.user_id = $1 AND b.team_id = a.team_id AND b.is_active WHERE a.user_id = $2 AND a.is_active )",
        None,
    )
}
impl HasTeamConnectionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        user_b: &'a i32,
        user_a: &'a i32,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        BoolQuery {
            client,
            params: [user_b, user_a],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        HasTeamConnectionParams,
        BoolQuery<'c, 'a, 's, C, bool, 2>,
        C,
    > for HasTeamConnectionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a HasTeamConnectionParams,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        self.bind(client, &params.user_b, &params.user_a)
    }
}
pub struct UserStatsStmt(&'static str, Option<tokio_postgres::Statement>);
/// `user_retrieve_by_id_view`'s six counts, only for recipes in teams the
/// viewer and the user both actively belong to. Django's count every team.
pub fn user_stats() -> UserStatsStmt {
    UserStatsStmt(
        "WITH shared AS ( SELECT a.team_id FROM core_membership a JOIN core_membership b ON b.team_id = a.team_id AND b.user_id = $1 AND b.is_active WHERE a.user_id = $2 AND a.is_active ) SELECT ( SELECT count(DISTINCT recipe_id) FROM timeline_event JOIN core_recipe ON core_recipe.id = timeline_event.recipe_id WHERE action = 'created' AND created_by_id = $2 AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS recipes_added, ( WITH ranked_events AS ( SELECT recipe_id, action, ROW_NUMBER() OVER (PARTITION BY recipe_id ORDER BY created DESC) AS rn FROM timeline_event WHERE action IN ('archived', 'unarchived') AND created_by_id = $2 ) SELECT count(*) FROM ranked_events JOIN core_recipe ON core_recipe.id = ranked_events.recipe_id WHERE rn = 1 AND action = 'archived' AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS recipes_archived, ( SELECT count(*) FROM core_note JOIN core_recipe ON core_recipe.id = core_note.recipe_id WHERE core_note.created_by_id = $2 AND core_recipe.archived_at IS NULL AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS comments, ( SELECT count(*) FROM core_scheduledrecipe JOIN core_recipe ON core_recipe.id = core_scheduledrecipe.recipe_id WHERE created_by_id = $2 AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS scheduled, ( SELECT count(*) FROM core_upload JOIN core_recipe ON core_recipe.id = core_upload.recipe_id WHERE core_upload.created_by_id = $2 AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS photos, ( SELECT count(*) FROM core_recipe JOIN core_upload ON core_upload.recipe_id = core_recipe.id AND core_recipe.primary_image_id = core_upload.id WHERE core_upload.created_by_id = $2 AND core_recipe.team_id IN (SELECT team_id FROM shared) ) AS primary_photos",
        None,
    )
}
impl UserStatsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        viewer_id: &'a i32,
        user_id: &'a i32,
    ) -> UserStatsQuery<'c, 'a, 's, C, UserStats, 2> {
        UserStatsQuery {
            client,
            params: [viewer_id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<UserStats, tokio_postgres::Error> {
                Ok(UserStats {
                    recipes_added: row.try_get(0)?,
                    recipes_archived: row.try_get(1)?,
                    comments: row.try_get(2)?,
                    scheduled: row.try_get(3)?,
                    photos: row.try_get(4)?,
                    primary_photos: row.try_get(5)?,
                })
            },
            mapper: |it| UserStats::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UserStatsParams,
        UserStatsQuery<'c, 'a, 's, C, UserStats, 2>,
        C,
    > for UserStatsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UserStatsParams,
    ) -> UserStatsQuery<'c, 'a, 's, C, UserStats, 2> {
        self.bind(client, &params.viewer_id, &params.user_id)
    }
}
pub struct UserActivityStmt(&'static str, Option<tokio_postgres::Statement>);
/// `get_activity`: the user's last 3 months of activity, newest day first,
/// only on recipes in teams the viewer and the user both actively belong
/// to. Django's covers every team. Only comments and photos on notes have a
/// note id; Django uses -1 for the rest.
pub fn user_activity() -> UserActivityStmt {
    UserActivityStmt(
        "WITH shared AS ( SELECT a.team_id FROM core_membership a JOIN core_membership b ON b.team_id = a.team_id AND b.user_id = $1 AND b.is_active WHERE a.user_id = $2 AND a.is_active ) SELECT recipe_id, name, created_date, created, note_id, type FROM ( SELECT DISTINCT recipe_id, core_recipe.name, core_recipe.created::date AS created_date, core_recipe.created, NULL::int4 AS note_id, 'recipe_create' AS type, core_recipe.team_id FROM timeline_event JOIN core_recipe ON core_recipe.id = timeline_event.recipe_id WHERE action = 'created' AND created_by_id = $2 UNION SELECT DISTINCT core_note.recipe_id, core_recipe.name, core_note.created::date AS created_date, core_note.created, core_note.id, 'comment_create' AS type, core_recipe.team_id FROM timeline_event JOIN core_note ON core_note.recipe_id = timeline_event.recipe_id JOIN core_recipe ON core_recipe.id = core_note.recipe_id WHERE action = 'created' AND core_note.created_by_id = $2 UNION SELECT t.recipe_id, core_recipe.name, t.created::date AS created_date, t.created, NULL, 'recipe_archived' AS type, core_recipe.team_id FROM ( SELECT te.recipe_id, te.created, te.action, ROW_NUMBER() OVER (PARTITION BY te.recipe_id ORDER BY te.created DESC) AS rn FROM timeline_event te WHERE te.action IN ('archived', 'unarchived') AND te.created_by_id = $2 ) AS t JOIN core_recipe ON core_recipe.id = t.recipe_id WHERE t.rn = 1 AND t.action = 'archived' UNION SELECT core_scheduledrecipe.recipe_id, core_recipe.name, core_scheduledrecipe.created::date AS created_date, core_scheduledrecipe.created, NULL, 'recipe_scheduled' AS type, core_recipe.team_id FROM core_scheduledrecipe JOIN core_recipe ON core_recipe.id = core_scheduledrecipe.recipe_id WHERE created_by_id = $2 UNION SELECT core_upload.recipe_id, core_recipe.name, core_upload.created::date AS created_date, core_upload.created, core_upload.note_id, 'photo_created' AS type, core_recipe.team_id FROM core_upload JOIN core_recipe ON core_recipe.id = core_upload.recipe_id WHERE created_by_id = $2 AND recipe_id IS NOT NULL UNION SELECT core_upload.recipe_id, core_recipe.name, core_upload.created::date AS created_date, core_upload.created, NULL, 'primary_photo_created' AS type, core_recipe.team_id FROM core_recipe JOIN core_upload ON core_upload.recipe_id = core_recipe.id AND core_recipe.primary_image_id = core_upload.id WHERE core_upload.created_by_id = $2 ORDER BY 3 DESC ) AS activity WHERE created_date >= (now() - '3 months'::interval)::date AND team_id IN (SELECT team_id FROM shared)",
        None,
    )
}
impl UserActivityStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        viewer_id: &'a i32,
        user_id: &'a i32,
    ) -> UserActivityQuery<'c, 'a, 's, C, UserActivity, 2> {
        UserActivityQuery {
            client,
            params: [viewer_id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserActivityBorrowed, tokio_postgres::Error> {
                    Ok(UserActivityBorrowed {
                        recipe_id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created_date: row.try_get(2)?,
                        created: row.try_get(3)?,
                        note_id: row.try_get(4)?,
                        r#type: row.try_get(5)?,
                    })
                },
            mapper: |it| UserActivity::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UserActivityParams,
        UserActivityQuery<'c, 'a, 's, C, UserActivity, 2>,
        C,
    > for UserActivityStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UserActivityParams,
    ) -> UserActivityQuery<'c, 'a, 's, C, UserActivity, 2> {
        self.bind(client, &params.viewer_id, &params.user_id)
    }
}
pub struct UpdateUserStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_user() -> UpdateUserStmt {
    UpdateUserStmt(
        "UPDATE core_myuser SET name = COALESCE($1, name), schedule_team_id = COALESCE($2, schedule_team_id), theme = COALESCE($3, theme), theme_night = COALESCE($4, theme_night), theme_mode = COALESCE($5, theme_mode), last_updated = now() WHERE id = $6",
        None,
    )
}
impl UpdateUserStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<
        'c,
        'a,
        's,
        C: GenericClient,
        T1: crate::StringSql,
        T2: crate::StringSql,
        T3: crate::StringSql,
        T4: crate::StringSql,
    >(
        &'s self,
        client: &'c C,
        name: &'a Option<T1>,
        schedule_team_id: &'a Option<i32>,
        theme_day: &'a Option<T2>,
        theme_night: &'a Option<T3>,
        theme_mode: &'a Option<T4>,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[
                    name,
                    schedule_team_id,
                    theme_day,
                    theme_night,
                    theme_mode,
                    id,
                ],
            )
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateUserParams<T1, T2, T3, T4>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateUserStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateUserParams<T1, T2, T3, T4>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.name,
            &params.schedule_team_id,
            &params.theme_day,
            &params.theme_night,
            &params.theme_mode,
            &params.id,
        ))
    }
}
pub struct DeleteUserStmt(&'static str, Option<tokio_postgres::Statement>);
/// `user.delete()`. Like `delete_recipes`, this does what Django's collector
/// does, as the foreign keys don't cascade in the database: delete the rows
/// that cascade and null the ones that are `SET_NULL`.
pub fn delete_user() -> DeleteUserStmt {
    DeleteUserStmt(
        "WITH memberships AS ( SELECT id FROM core_membership WHERE user_id = $1 ), notes AS ( SELECT id FROM core_note WHERE created_by_id = $1 OR last_modified_by_id = $1 ), schedules AS ( SELECT id FROM core_scheduledrecipe WHERE created_by_id = $1 ), sessions AS ( DELETE FROM user_sessions_session WHERE user_id = $1 ), invites AS ( DELETE FROM core_invite WHERE creator_id = $1 OR membership_id IN (SELECT id FROM memberships) ), deleted_memberships AS ( DELETE FROM core_membership WHERE id IN (SELECT id FROM memberships) ), reactions AS ( DELETE FROM core_reaction WHERE created_by_id = $1 OR note_id IN (SELECT id FROM notes) ), note_versions AS ( DELETE FROM note_historical WHERE actor_id = $1 OR note_id IN (SELECT id FROM notes) ), deleted_notes AS ( DELETE FROM core_note WHERE id IN (SELECT id FROM notes) ), schedule_events AS ( DELETE FROM schedule_event WHERE actor_id = $1 OR scheduled_recipe_id IN (SELECT id FROM schedules) ), scheduled_recipes AS ( DELETE FROM core_scheduledrecipe WHERE id IN (SELECT id FROM schedules) ), timeline_events AS ( DELETE FROM timeline_event WHERE created_by_id = $1 ), views AS ( DELETE FROM recipe_view WHERE user_id = $1 ), changes AS ( DELETE FROM core_recipechange WHERE actor_id = $1 ), favorites AS ( UPDATE recipe_favorite SET user_id = NULL WHERE user_id = $1 ), recipe_versions AS ( UPDATE recipe_historical SET actor_id = NULL WHERE actor_id = $1 ), uploads AS ( UPDATE core_upload SET created_by_id = NULLIF(created_by_id, $1), scraped_by_id = NULLIF(scraped_by_id, $1), profile_id = NULLIF(profile_id, $1), note_id = CASE WHEN note_id IN (SELECT id FROM notes) THEN NULL ELSE note_id END WHERE created_by_id = $1 OR scraped_by_id = $1 OR profile_id = $1 OR note_id IN (SELECT id FROM notes) ) DELETE FROM core_myuser WHERE id = $1",
        None,
    )
}
impl DeleteUserStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id]).await
    }
}
