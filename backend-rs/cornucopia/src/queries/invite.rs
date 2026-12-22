// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertInvitedUserParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub email: T1,
    pub password: T2,
}
#[derive(Debug)]
pub struct InsertInviteParams<T1: crate::StringSql, T2: crate::StringSql, T3: crate::StringSql> {
    pub team_id: i32,
    pub level: T1,
    pub calendar_secret_key: T2,
    pub email: T3,
    pub creator_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct AcceptInviteParams {
    pub id: i32,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct DeclineInviteParams {
    pub id: i32,
    pub user_id: i32,
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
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
pub struct InsertInvitedUserStmt(&'static str, Option<tokio_postgres::Statement>);
/// `create_user(email)`, unless there's already a user with the email.
pub fn insert_invited_user() -> InsertInvitedUserStmt {
    InsertInvitedUserStmt(
        "INSERT INTO core_myuser ( email, password, theme, theme_night, theme_mode, created, last_updated ) VALUES ($1::text::citext, $2, 'light', 'dark', 'single', now(), now()) ON CONFLICT (email) DO NOTHING",
        None,
    )
}
impl InsertInvitedUserStmt {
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
        email: &'a T1,
        password: &'a T2,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[email, password]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertInvitedUserParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertInvitedUserStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertInvitedUserParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.email, &params.password))
    }
}
pub struct InsertInviteStmt(&'static str, Option<tokio_postgres::Statement>);
/// An inactive membership and its invite. No row when the user already has a
/// membership of the team, active or not.
pub fn insert_invite() -> InsertInviteStmt {
    InsertInviteStmt(
        "WITH membership AS ( INSERT INTO core_membership ( team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified ) SELECT $1, u.id, $2, false, false, $3, now(), now() FROM core_myuser u WHERE u.email = $4::text::citext ON CONFLICT (user_id, team_id) DO NOTHING RETURNING id ) INSERT INTO core_invite (membership_id, creator_id, status, created, modified) SELECT id, $5, 'open', now(), now() FROM membership RETURNING id",
        None,
    )
}
impl InsertInviteStmt {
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
        T2: crate::StringSql,
        T3: crate::StringSql,
    >(
        &'s self,
        client: &'c C,
        team_id: &'a i32,
        level: &'a T1,
        calendar_secret_key: &'a T2,
        email: &'a T3,
        creator_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 5> {
        I32Query {
            client,
            params: [team_id, level, calendar_secret_key, email, creator_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql, T3: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertInviteParams<T1, T2, T3>,
        I32Query<'c, 'a, 's, C, i32, 5>,
        C,
    > for InsertInviteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertInviteParams<T1, T2, T3>,
    ) -> I32Query<'c, 'a, 's, C, i32, 5> {
        self.bind(
            client,
            &params.team_id,
            &params.level,
            &params.calendar_secret_key,
            &params.email,
            &params.creator_id,
        )
    }
}
pub struct AcceptInviteStmt(&'static str, Option<tokio_postgres::Statement>);
/// Returns the id, or no row when the invite isn't the user's.
pub fn accept_invite() -> AcceptInviteStmt {
    AcceptInviteStmt(
        "WITH invite AS ( UPDATE core_invite i SET status = 'accepted', modified = now() FROM core_membership m WHERE i.id = $1 AND m.id = i.membership_id AND m.user_id = $2 RETURNING i.membership_id ) UPDATE core_membership SET is_active = true, modified = now() WHERE id IN (SELECT membership_id FROM invite) RETURNING id",
        None,
    )
}
impl AcceptInviteStmt {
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
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        AcceptInviteParams,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for AcceptInviteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a AcceptInviteParams,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct DeclineInviteStmt(&'static str, Option<tokio_postgres::Statement>);
/// Returns the id, or no row when the invite isn't the user's.
pub fn decline_invite() -> DeclineInviteStmt {
    DeclineInviteStmt(
        "UPDATE core_invite i SET status = 'declined', modified = now() FROM core_membership m WHERE i.id = $1 AND m.id = i.membership_id AND m.user_id = $2 RETURNING i.id",
        None,
    )
}
impl DeclineInviteStmt {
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
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        DeclineInviteParams,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for DeclineInviteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeclineInviteParams,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
