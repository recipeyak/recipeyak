// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertCeremonyParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub id: T1,
    pub state: T2,
}
#[derive(Debug)]
pub struct InsertPasskeyParams<
    T1: crate::StringSql,
    T2: crate::BytesSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
> {
    pub user_id: i32,
    pub user_handle: T1,
    pub credential_id: T2,
    pub credential: T3,
    pub user_agent: Option<T4>,
}
#[derive(Debug)]
pub struct UpdatePasskeyUsedParams<T1: crate::StringSql> {
    pub credential: T1,
    pub id: i64,
}
#[derive(Clone, Copy, Debug)]
pub struct DeletePasskeyParams {
    pub id: i64,
    pub user_id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct PasskeyByCredentialId {
    pub id: i64,
    pub user_id: i32,
    pub user_handle: String,
    pub credential: String,
}
pub struct PasskeyByCredentialIdBorrowed<'a> {
    pub id: i64,
    pub user_id: i32,
    pub user_handle: &'a str,
    pub credential: &'a str,
}
impl<'a> From<PasskeyByCredentialIdBorrowed<'a>> for PasskeyByCredentialId {
    fn from(
        PasskeyByCredentialIdBorrowed {
            id,
            user_id,
            user_handle,
            credential,
        }: PasskeyByCredentialIdBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            user_handle: user_handle.into(),
            credential: credential.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserPasskeys {
    pub id: i64,
    pub user_handle: String,
    pub credential_id: Vec<u8>,
    pub user_agent: Option<String>,
    pub created: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}
pub struct UserPasskeysBorrowed<'a> {
    pub id: i64,
    pub user_handle: &'a str,
    pub credential_id: &'a [u8],
    pub user_agent: Option<&'a str>,
    pub created: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}
impl<'a> From<UserPasskeysBorrowed<'a>> for UserPasskeys {
    fn from(
        UserPasskeysBorrowed {
            id,
            user_handle,
            credential_id,
            user_agent,
            created,
            last_used,
        }: UserPasskeysBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_handle: user_handle.into(),
            credential_id: credential_id.into(),
            user_agent: user_agent.map(|v| v.into()),
            created,
            last_used,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct StringQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<&str, tokio_postgres::Error>,
    mapper: fn(&str) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> StringQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(&str) -> R) -> StringQuery<'c, 'a, 's, C, R, N> {
        StringQuery {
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
pub struct I64Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<i64, tokio_postgres::Error>,
    mapper: fn(i64) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> I64Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(i64) -> R) -> I64Query<'c, 'a, 's, C, R, N> {
        I64Query {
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
pub struct PasskeyByCredentialIdQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<PasskeyByCredentialIdBorrowed, tokio_postgres::Error>,
    mapper: fn(PasskeyByCredentialIdBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> PasskeyByCredentialIdQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(PasskeyByCredentialIdBorrowed) -> R,
    ) -> PasskeyByCredentialIdQuery<'c, 'a, 's, C, R, N> {
        PasskeyByCredentialIdQuery {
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
pub struct UserPasskeysQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserPasskeysBorrowed, tokio_postgres::Error>,
    mapper: fn(UserPasskeysBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserPasskeysQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserPasskeysBorrowed) -> R,
    ) -> UserPasskeysQuery<'c, 'a, 's, C, R, N> {
        UserPasskeysQuery {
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
pub struct InsertCeremonyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_ceremony() -> InsertCeremonyStmt {
    InsertCeremonyStmt(
        "WITH expired AS ( DELETE FROM passkey_ceremony WHERE expires <= now() ) INSERT INTO passkey_ceremony (id, state, expires) VALUES ($1, $2::text::jsonb, now() + interval '1 hour')",
        None,
    )
}
impl InsertCeremonyStmt {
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
        id: &'a T1,
        state: &'a T2,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id, state]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertCeremonyParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertCeremonyStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertCeremonyParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.id, &params.state))
    }
}
pub struct TakeCeremonyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn take_ceremony() -> TakeCeremonyStmt {
    TakeCeremonyStmt(
        "DELETE FROM passkey_ceremony WHERE id = $1 AND expires > now() RETURNING state::text AS state",
        None,
    )
}
impl TakeCeremonyStmt {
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
    ) -> StringQuery<'c, 'a, 's, C, String, 1> {
        StringQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.into(),
        }
    }
}
pub struct InsertPasskeyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_passkey() -> InsertPasskeyStmt {
    InsertPasskeyStmt(
        "INSERT INTO passkey (user_id, user_handle, credential_id, credential, user_agent, created) VALUES ( $1, $2::text::uuid, $3, $4::text::jsonb, $5, now() ) ON CONFLICT (credential_id) DO NOTHING RETURNING id",
        None,
    )
}
impl InsertPasskeyStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<
        'c,
        'a,
        's,
        C: GenericClient,
        T1: crate::StringSql,
        T2: crate::BytesSql,
        T3: crate::StringSql,
        T4: crate::StringSql,
    >(
        &'s self,
        client: &'c C,
        user_id: &'a i32,
        user_handle: &'a T1,
        credential_id: &'a T2,
        credential: &'a T3,
        user_agent: &'a Option<T4>,
    ) -> I64Query<'c, 'a, 's, C, i64, 5> {
        I64Query {
            client,
            params: [user_id, user_handle, credential_id, credential, user_agent],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<
    'c,
    'a,
    's,
    C: GenericClient,
    T1: crate::StringSql,
    T2: crate::BytesSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertPasskeyParams<T1, T2, T3, T4>,
        I64Query<'c, 'a, 's, C, i64, 5>,
        C,
    > for InsertPasskeyStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertPasskeyParams<T1, T2, T3, T4>,
    ) -> I64Query<'c, 'a, 's, C, i64, 5> {
        self.bind(
            client,
            &params.user_id,
            &params.user_handle,
            &params.credential_id,
            &params.credential,
            &params.user_agent,
        )
    }
}
pub struct PasskeyByCredentialIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn passkey_by_credential_id() -> PasskeyByCredentialIdStmt {
    PasskeyByCredentialIdStmt(
        "SELECT id, user_id, user_handle::text AS user_handle, credential::text AS credential FROM passkey WHERE credential_id = $1 FOR UPDATE",
        None,
    )
}
impl PasskeyByCredentialIdStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::BytesSql>(
        &'s self,
        client: &'c C,
        credential_id: &'a T1,
    ) -> PasskeyByCredentialIdQuery<'c, 'a, 's, C, PasskeyByCredentialId, 1> {
        PasskeyByCredentialIdQuery {
            client,
            params: [credential_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<PasskeyByCredentialIdBorrowed, tokio_postgres::Error> {
                Ok(PasskeyByCredentialIdBorrowed {
                    id: row.try_get(0)?,
                    user_id: row.try_get(1)?,
                    user_handle: row.try_get(2)?,
                    credential: row.try_get(3)?,
                })
            },
            mapper: |it| PasskeyByCredentialId::from(it),
        }
    }
}
pub struct UpdatePasskeyUsedStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_passkey_used() -> UpdatePasskeyUsedStmt {
    UpdatePasskeyUsedStmt(
        "UPDATE passkey SET credential = $1::text::jsonb, last_used = now() WHERE id = $2",
        None,
    )
}
impl UpdatePasskeyUsedStmt {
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
        credential: &'a T1,
        id: &'a i64,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[credential, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdatePasskeyUsedParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdatePasskeyUsedStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdatePasskeyUsedParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.credential, &params.id))
    }
}
pub struct UserPasskeysStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn user_passkeys() -> UserPasskeysStmt {
    UserPasskeysStmt(
        "SELECT id, user_handle::text AS user_handle, credential_id, user_agent, created, last_used FROM passkey WHERE user_id = $1 ORDER BY created DESC, id DESC",
        None,
    )
}
impl UserPasskeysStmt {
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
    ) -> UserPasskeysQuery<'c, 'a, 's, C, UserPasskeys, 1> {
        UserPasskeysQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserPasskeysBorrowed, tokio_postgres::Error> {
                    Ok(UserPasskeysBorrowed {
                        id: row.try_get(0)?,
                        user_handle: row.try_get(1)?,
                        credential_id: row.try_get(2)?,
                        user_agent: row.try_get(3)?,
                        created: row.try_get(4)?,
                        last_used: row.try_get(5)?,
                    })
                },
            mapper: |it| UserPasskeys::from(it),
        }
    }
}
pub struct DeletePasskeyStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_passkey() -> DeletePasskeyStmt {
    DeletePasskeyStmt(
        "DELETE FROM passkey WHERE id = $1 AND user_id = $2 RETURNING id",
        None,
    )
}
impl DeletePasskeyStmt {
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
        id: &'a i64,
        user_id: &'a i32,
    ) -> I64Query<'c, 'a, 's, C, i64, 2> {
        I64Query {
            client,
            params: [id, user_id],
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
        DeletePasskeyParams,
        I64Query<'c, 'a, 's, C, i64, 2>,
        C,
    > for DeletePasskeyStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeletePasskeyParams,
    ) -> I64Query<'c, 'a, 's, C, i64, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct DeleteUserPasskeysStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_user_passkeys() -> DeleteUserPasskeysStmt {
    DeleteUserPasskeysStmt("DELETE FROM passkey WHERE user_id = $1", None)
}
impl DeleteUserPasskeysStmt {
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
