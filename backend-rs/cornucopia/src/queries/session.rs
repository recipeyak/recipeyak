// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug, Clone, PartialEq)]
pub struct UserSessions {
    pub session_key: String,
    pub user_agent: Option<String>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub ip: Option<String>,
}
pub struct UserSessionsBorrowed<'a> {
    pub session_key: &'a str,
    pub user_agent: Option<&'a str>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub ip: Option<&'a str>,
}
impl<'a> From<UserSessionsBorrowed<'a>> for UserSessions {
    fn from(
        UserSessionsBorrowed {
            session_key,
            user_agent,
            last_activity,
            ip,
        }: UserSessionsBorrowed<'a>,
    ) -> Self {
        Self {
            session_key: session_key.into(),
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
pub struct UserSessionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The user's unexpired sessions, most recently active first. `host()` gives
/// the address without the /32 a text cast adds, as Django gets it.
pub fn user_sessions() -> UserSessionsStmt {
    UserSessionsStmt(
        "SELECT session_key, user_agent, last_activity, host(ip) AS ip FROM user_sessions_session WHERE user_id = $1 AND expire_date > now() ORDER BY last_activity DESC",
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
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        user_id: &'a i32,
    ) -> UserSessionsQuery<'c, 'a, 's, C, UserSessions, 1> {
        UserSessionsQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserSessionsBorrowed, tokio_postgres::Error> {
                    Ok(UserSessionsBorrowed {
                        session_key: row.try_get(0)?,
                        user_agent: row.try_get(1)?,
                        last_activity: row.try_get(2)?,
                        ip: row.try_get(3)?,
                    })
                },
            mapper: |it| UserSessions::from(it),
        }
    }
}
