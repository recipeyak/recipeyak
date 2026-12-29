// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct UserSessionsParams<T1: crate::StringSql> {
    pub current_key: T1,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct DeleteOtherSessionsParams<T1: crate::StringSql> {
    pub user_id: i32,
    pub current_key: T1,
}
#[derive(Debug)]
pub struct DeleteSessionParams<T1: crate::StringSql> {
    pub id: T1,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct InsertSessionParams<T1: crate::StringSql, T2: crate::StringSql, T3: crate::StringSql> {
    pub session_key: T1,
    pub age_days: i32,
    pub user_agent: Option<T2>,
    pub ip: Option<T3>,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct UpgradeSessionKeyParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub session_key_hash: T1,
    pub session_key: T2,
}
#[derive(Debug)]
pub struct DeleteSessionByKeyParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub session_key_hash: T1,
    pub session_key: T2,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserSessions {
    pub id: String,
    pub current: bool,
    pub user_agent: Option<String>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub ip: Option<String>,
}
pub struct UserSessionsBorrowed<'a> {
    pub id: &'a str,
    pub current: bool,
    pub user_agent: Option<&'a str>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub ip: Option<&'a str>,
}
impl<'a> From<UserSessionsBorrowed<'a>> for UserSessions {
    fn from(
        UserSessionsBorrowed {
            id,
            current,
            user_agent,
            last_activity,
            ip,
        }: UserSessionsBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            current,
            user_agent: user_agent.map(|v| v.into()),
            last_activity,
            ip: ip.map(|v| v.into()),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct UserSessionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserSessionsBorrowed, tokio_postgres::Error>,
    mapper: fn(UserSessionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserSessionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserSessionsBorrowed) -> R,
    ) -> UserSessionsQuery<'c, 'a, 's, C, R, N> {
        UserSessionsQuery {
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
pub struct I32Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<i32, tokio_postgres::Error>,
    mapper: fn(i32) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> I32Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(i32) -> R) -> I32Query<'c, 'a, 's, C, R, N> {
        I32Query {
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
pub struct UserSessionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn user_sessions() -> UserSessionsStmt {
    UserSessionsStmt(
        "SELECT encode( sha256( convert_to( 'session-id:' || CASE WHEN length(session_key) = 64 THEN session_key ELSE encode(sha256(convert_to(session_key, 'UTF8')), 'hex') END, 'UTF8' ) ), 'hex' ) AS id, session_key = $1 AS current, user_agent, last_activity, host(ip) AS ip FROM user_sessions_session WHERE user_id = $2 AND expire_date > now() ORDER BY last_activity DESC",
        None,
    )
}
impl UserSessionsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        current_key: &'a T1,
        user_id: &'a i32,
    ) -> UserSessionsQuery<'c, 'a, 's, C, UserSessions, 2> {
        UserSessionsQuery {
            client,
            params: [current_key, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserSessionsBorrowed, tokio_postgres::Error> {
                    Ok(UserSessionsBorrowed {
                        id: row.try_get(0)?,
                        current: row.try_get(1)?,
                        user_agent: row.try_get(2)?,
                        last_activity: row.try_get(3)?,
                        ip: row.try_get(4)?,
                    })
                },
            mapper: |it| UserSessions::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UserSessionsParams<T1>,
        UserSessionsQuery<'c, 'a, 's, C, UserSessions, 2>,
        C,
    > for UserSessionsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UserSessionsParams<T1>,
    ) -> UserSessionsQuery<'c, 'a, 's, C, UserSessions, 2> {
        self.bind(client, &params.current_key, &params.user_id)
    }
}
pub struct DeleteOtherSessionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_other_sessions() -> DeleteOtherSessionsStmt {
    DeleteOtherSessionsStmt(
        "DELETE FROM user_sessions_session WHERE user_id = $1 AND session_key <> $2",
        None,
    )
}
impl DeleteOtherSessionsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a i32,
        current_key: &'a T1,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[user_id, current_key]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        DeleteOtherSessionsParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for DeleteOtherSessionsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a DeleteOtherSessionsParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.user_id, &params.current_key))
    }
}
pub struct DeleteSessionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_session() -> DeleteSessionStmt {
    DeleteSessionStmt(
        "DELETE FROM user_sessions_session WHERE encode( sha256( convert_to( 'session-id:' || CASE WHEN length(session_key) = 64 THEN session_key ELSE encode(sha256(convert_to(session_key, 'UTF8')), 'hex') END, 'UTF8' ) ), 'hex' ) = $1 AND user_id = $2 RETURNING user_id",
        None,
    )
}
impl DeleteSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        id: &'a T1,
        user_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        I32Query {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        DeleteSessionParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for DeleteSessionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeleteSessionParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct InsertSessionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `session_data` is unused, but not nullable.
pub fn insert_session() -> InsertSessionStmt {
    InsertSessionStmt(
        "INSERT INTO user_sessions_session ( session_key, session_data, expire_date, user_agent, last_activity, ip, user_id ) VALUES ( $1, '', now() + make_interval(days => $2), $3, now(), $4::text::inet, $5 )",
        None,
    )
}
impl InsertSessionStmt {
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
    >(
        &'s self,
        client: &'c C,
        session_key: &'a T1,
        age_days: &'a i32,
        user_agent: &'a Option<T2>,
        ip: &'a Option<T3>,
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[session_key, age_days, user_agent, ip, user_id])
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertSessionParams<T1, T2, T3>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertSessionStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertSessionParams<T1, T2, T3>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.session_key,
            &params.age_days,
            &params.user_agent,
            &params.ip,
            &params.user_id,
        ))
    }
}
pub struct UpgradeSessionKeyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn upgrade_session_key() -> UpgradeSessionKeyStmt {
    UpgradeSessionKeyStmt(
        "UPDATE user_sessions_session SET session_key = $1 WHERE length(session_key) <> 64 AND session_key = $2",
        None,
    )
}
impl UpgradeSessionKeyStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        session_key_hash: &'a T1,
        session_key: &'a T2,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[session_key_hash, session_key])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpgradeSessionKeyParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpgradeSessionKeyStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpgradeSessionKeyParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.session_key_hash, &params.session_key))
    }
}
pub struct TouchSessionStmt(&'static str, Option<tokio_postgres::Statement>);
/// Checks the time again so that only one of a page's requests writes.
pub fn touch_session() -> TouchSessionStmt {
    TouchSessionStmt(
        "UPDATE user_sessions_session SET last_activity = now() WHERE session_key = $1 AND last_activity < now() - interval '1 hour'",
        None,
    )
}
impl TouchSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        session_key: &'a T1,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[session_key]).await
    }
}
pub struct DeleteSessionByKeyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_session_by_key() -> DeleteSessionByKeyStmt {
    DeleteSessionByKeyStmt(
        "DELETE FROM user_sessions_session WHERE session_key = $1 OR (length(session_key) <> 64 AND session_key = $2)",
        None,
    )
}
impl DeleteSessionByKeyStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        session_key_hash: &'a T1,
        session_key: &'a T2,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[session_key_hash, session_key])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        DeleteSessionByKeyParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for DeleteSessionByKeyStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a DeleteSessionByKeyParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.session_key_hash, &params.session_key))
    }
}
pub struct DeleteUserSessionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_user_sessions() -> DeleteUserSessionsStmt {
    DeleteUserSessionsStmt("DELETE FROM user_sessions_session WHERE user_id = $1", None)
}
impl DeleteUserSessionsStmt {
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
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[user_id]).await
    }
}
