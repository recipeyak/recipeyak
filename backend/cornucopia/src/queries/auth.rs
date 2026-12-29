// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct UpdatePasswordParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub new: T1,
    pub id: i32,
    pub current: T2,
}
#[derive(Debug)]
pub struct InsertResetTokenParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub token: T1,
    pub user_id: i32,
    pub email: T2,
}
#[derive(Debug)]
pub struct IsResetTokenValidParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub token: T1,
    pub user_id: i32,
    pub email: T2,
}
#[derive(Debug)]
pub struct InsertEmailChangeTokenParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
> {
    pub user_id: i32,
    pub token: T1,
    pub current_email: T2,
    pub new_email: T3,
}
#[derive(Debug)]
pub struct UpdateEmailParams<T1: crate::StringSql> {
    pub new_email: T1,
    pub id: i32,
}
#[derive(Debug)]
pub struct InsertUserParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub email: T1,
    pub password: T2,
    pub schedule_team_id: i32,
    pub pinned_calendar_id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserCredentials {
    pub id: i32,
    pub email: String,
    pub password: String,
}
pub struct UserCredentialsBorrowed<'a> {
    pub id: i32,
    pub email: &'a str,
    pub password: &'a str,
}
impl<'a> From<UserCredentialsBorrowed<'a>> for UserCredentials {
    fn from(
        UserCredentialsBorrowed {
            id,
            email,
            password,
        }: UserCredentialsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            email: email.into(),
            password: password.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ConsumeEmailChangeToken {
    pub user_id: i32,
    pub new_email: String,
}
pub struct ConsumeEmailChangeTokenBorrowed<'a> {
    pub user_id: i32,
    pub new_email: &'a str,
}
impl<'a> From<ConsumeEmailChangeTokenBorrowed<'a>> for ConsumeEmailChangeToken {
    fn from(
        ConsumeEmailChangeTokenBorrowed { user_id, new_email }: ConsumeEmailChangeTokenBorrowed<'a>,
    ) -> Self {
        Self {
            user_id,
            new_email: new_email.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct UserCredentialsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserCredentialsBorrowed, tokio_postgres::Error>,
    mapper: fn(UserCredentialsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserCredentialsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserCredentialsBorrowed) -> R,
    ) -> UserCredentialsQuery<'c, 'a, 's, C, R, N> {
        UserCredentialsQuery {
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
pub struct ConsumeEmailChangeTokenQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ConsumeEmailChangeTokenBorrowed, tokio_postgres::Error>,
    mapper: fn(ConsumeEmailChangeTokenBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ConsumeEmailChangeTokenQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ConsumeEmailChangeTokenBorrowed) -> R,
    ) -> ConsumeEmailChangeTokenQuery<'c, 'a, 's, C, R, N> {
        ConsumeEmailChangeTokenQuery {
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
pub struct CredentialsByEmailStmt(&'static str, Option<tokio_postgres::Statement>);
/// The email column is citext, so this ignores case.
pub fn credentials_by_email() -> CredentialsByEmailStmt {
    CredentialsByEmailStmt(
        "SELECT id, email::text AS email, password FROM core_myuser WHERE email = $1::text::citext",
        None,
    )
}
impl CredentialsByEmailStmt {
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
        email: &'a T1,
    ) -> UserCredentialsQuery<'c, 'a, 's, C, UserCredentials, 1> {
        UserCredentialsQuery {
            client,
            params: [email],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<UserCredentialsBorrowed, tokio_postgres::Error> {
                Ok(UserCredentialsBorrowed {
                    id: row.try_get(0)?,
                    email: row.try_get(1)?,
                    password: row.try_get(2)?,
                })
            },
            mapper: |it| UserCredentials::from(it),
        }
    }
}
pub struct CredentialsByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn credentials_by_id() -> CredentialsByIdStmt {
    CredentialsByIdStmt(
        "SELECT id, email::text AS email, password FROM core_myuser WHERE id = $1",
        None,
    )
}
impl CredentialsByIdStmt {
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
    ) -> UserCredentialsQuery<'c, 'a, 's, C, UserCredentials, 1> {
        UserCredentialsQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<UserCredentialsBorrowed, tokio_postgres::Error> {
                Ok(UserCredentialsBorrowed {
                    id: row.try_get(0)?,
                    email: row.try_get(1)?,
                    password: row.try_get(2)?,
                })
            },
            mapper: |it| UserCredentials::from(it),
        }
    }
}
pub struct UpdatePasswordStmt(&'static str, Option<tokio_postgres::Statement>);
/// Returns the id, or no row when the password was changed since `current`
/// was read.
pub fn update_password() -> UpdatePasswordStmt {
    UpdatePasswordStmt(
        "UPDATE core_myuser SET password = $1, last_updated = now() WHERE id = $2 AND password = $3 RETURNING id",
        None,
    )
}
impl UpdatePasswordStmt {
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
        new: &'a T1,
        id: &'a i32,
        current: &'a T2,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        I32Query {
            client,
            params: [new, id, current],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UpdatePasswordParams<T1, T2>,
        I32Query<'c, 'a, 's, C, i32, 3>,
        C,
    > for UpdatePasswordStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UpdatePasswordParams<T1, T2>,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        self.bind(client, &params.new, &params.id, &params.current)
    }
}
pub struct InsertResetTokenStmt(&'static str, Option<tokio_postgres::Statement>);
/// Also deletes everyone's expired tokens.
pub fn insert_reset_token() -> InsertResetTokenStmt {
    InsertResetTokenStmt(
        "WITH expired AS ( DELETE FROM password_reset_token WHERE expires <= now() ) INSERT INTO password_reset_token (token_hash, user_id, email, expires) VALUES ( sha256(convert_to($1, 'UTF8')), $2, $3::text::citext, now() + interval '3 days' )",
        None,
    )
}
impl InsertResetTokenStmt {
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
        token: &'a T1,
        user_id: &'a i32,
        email: &'a T2,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[token, user_id, email]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertResetTokenParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertResetTokenStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertResetTokenParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.token, &params.user_id, &params.email))
    }
}
pub struct IsResetTokenValidStmt(&'static str, Option<tokio_postgres::Statement>);
/// The email is the user's current one, as changing it should stop links sent
/// to the old one from working.
pub fn is_reset_token_valid() -> IsResetTokenValidStmt {
    IsResetTokenValidStmt(
        "SELECT EXISTS ( SELECT FROM password_reset_token WHERE token_hash = sha256(convert_to($1, 'UTF8')) AND user_id = $2 AND email = $3::text::citext AND expires > now() )",
        None,
    )
}
impl IsResetTokenValidStmt {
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
        token: &'a T1,
        user_id: &'a i32,
        email: &'a T2,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 3> {
        BoolQuery {
            client,
            params: [token, user_id, email],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        IsResetTokenValidParams<T1, T2>,
        BoolQuery<'c, 'a, 's, C, bool, 3>,
        C,
    > for IsResetTokenValidStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a IsResetTokenValidParams<T1, T2>,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 3> {
        self.bind(client, &params.token, &params.user_id, &params.email)
    }
}
pub struct DeleteResetTokensStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_reset_tokens() -> DeleteResetTokensStmt {
    DeleteResetTokensStmt("DELETE FROM password_reset_token WHERE user_id = $1", None)
}
impl DeleteResetTokensStmt {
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
pub struct InsertEmailChangeTokenStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_email_change_token() -> InsertEmailChangeTokenStmt {
    InsertEmailChangeTokenStmt(
        "WITH cleanup AS ( DELETE FROM email_change_token WHERE expires <= now() OR user_id = $1 ) INSERT INTO email_change_token (token_hash, user_id, current_email, new_email, expires) VALUES ( sha256(convert_to($2, 'UTF8')), $1, $3::text::citext, $4::text::citext, now() + interval '1 hour' )",
        None,
    )
}
impl InsertEmailChangeTokenStmt {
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
        user_id: &'a i32,
        token: &'a T1,
        current_email: &'a T2,
        new_email: &'a T3,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[user_id, token, current_email, new_email])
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
        InsertEmailChangeTokenParams<T1, T2, T3>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertEmailChangeTokenStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertEmailChangeTokenParams<T1, T2, T3>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.user_id,
            &params.token,
            &params.current_email,
            &params.new_email,
        ))
    }
}
pub struct ConsumeEmailChangeTokenStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn consume_email_change_token() -> ConsumeEmailChangeTokenStmt {
    ConsumeEmailChangeTokenStmt(
        "DELETE FROM email_change_token t USING core_myuser u WHERE t.token_hash = sha256(convert_to($1, 'UTF8')) AND t.user_id = u.id AND t.current_email = u.email AND t.expires > now() RETURNING t.user_id, t.new_email::text AS new_email",
        None,
    )
}
impl ConsumeEmailChangeTokenStmt {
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
        token: &'a T1,
    ) -> ConsumeEmailChangeTokenQuery<'c, 'a, 's, C, ConsumeEmailChangeToken, 1> {
        ConsumeEmailChangeTokenQuery {
            client,
            params: [token],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ConsumeEmailChangeTokenBorrowed, tokio_postgres::Error> {
                Ok(ConsumeEmailChangeTokenBorrowed {
                    user_id: row.try_get(0)?,
                    new_email: row.try_get(1)?,
                })
            },
            mapper: |it| ConsumeEmailChangeToken::from(it),
        }
    }
}
pub struct UpdateEmailStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_email() -> UpdateEmailStmt {
    UpdateEmailStmt(
        "UPDATE core_myuser SET email = $1::text::citext, last_updated = now() WHERE id = $2 AND NOT EXISTS ( SELECT 1 FROM core_myuser WHERE email = $1::text::citext AND id <> $2 ) RETURNING id",
        None,
    )
}
impl UpdateEmailStmt {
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
        new_email: &'a T1,
        id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        I32Query {
            client,
            params: [new_email, id],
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
        UpdateEmailParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for UpdateEmailStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UpdateEmailParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.new_email, &params.id)
    }
}
pub struct DeleteEmailChangeTokensStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_email_change_tokens() -> DeleteEmailChangeTokensStmt {
    DeleteEmailChangeTokensStmt("DELETE FROM email_change_token WHERE user_id = $1", None)
}
impl DeleteEmailChangeTokensStmt {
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
pub struct InsertUserStmt(&'static str, Option<tokio_postgres::Statement>);
/// Returns the id, or no row when there's already a user with the email.
pub fn insert_user() -> InsertUserStmt {
    InsertUserStmt(
        "INSERT INTO core_myuser ( email, password, theme, theme_night, theme_mode, schedule_team_id, pinned_calendar_id, created, last_updated ) VALUES ( $1::text::citext, $2, 'light', 'dark', 'single', $3, $4, now(), now() ) ON CONFLICT (email) DO NOTHING RETURNING id",
        None,
    )
}
impl InsertUserStmt {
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
        email: &'a T1,
        password: &'a T2,
        schedule_team_id: &'a i32,
        pinned_calendar_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 4> {
        I32Query {
            client,
            params: [email, password, schedule_team_id, pinned_calendar_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertUserParams<T1, T2>,
        I32Query<'c, 'a, 's, C, i32, 4>,
        C,
    > for InsertUserStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertUserParams<T1, T2>,
    ) -> I32Query<'c, 'a, 's, C, i32, 4> {
        self.bind(
            client,
            &params.email,
            &params.password,
            &params.schedule_team_id,
            &params.pinned_calendar_id,
        )
    }
}
