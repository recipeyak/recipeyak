// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct IsActiveMemberParams {
    pub team_id: i32,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct ActiveTeamParams {
    pub team_id: i32,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct UpdateTeamParams<T1: crate::StringSql> {
    pub name: T1,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserTeams {
    pub id: i32,
    pub name: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub members: i64,
}
pub struct UserTeamsBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created: chrono::DateTime<chrono::Utc>,
    pub members: i64,
}
impl<'a> From<UserTeamsBorrowed<'a>> for UserTeams {
    fn from(
        UserTeamsBorrowed {
            id,
            name,
            created,
            members,
        }: UserTeamsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created,
            members,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveTeam {
    pub id: i32,
    pub name: String,
}
pub struct ActiveTeamBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
}
impl<'a> From<ActiveTeamBorrowed<'a>> for ActiveTeam {
    fn from(ActiveTeamBorrowed { id, name }: ActiveTeamBorrowed<'a>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct TeamMember {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub level: String,
    pub user_id: i32,
    pub name: Option<String>,
    pub email: String,
    pub profile_key: Option<String>,
}
pub struct TeamMemberBorrowed<'a> {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub level: &'a str,
    pub user_id: i32,
    pub name: Option<&'a str>,
    pub email: &'a str,
    pub profile_key: Option<&'a str>,
}
impl<'a> From<TeamMemberBorrowed<'a>> for TeamMember {
    fn from(
        TeamMemberBorrowed {
            id,
            created,
            level,
            user_id,
            name,
            email,
            profile_key,
        }: TeamMemberBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            created,
            level: level.into(),
            user_id,
            name: name.map(|v| v.into()),
            email: email.into(),
            profile_key: profile_key.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserInvites {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub status: String,
    pub team_id: i32,
    pub team_name: String,
    pub user_id: i32,
    pub email: String,
    pub profile_key: Option<String>,
}
pub struct UserInvitesBorrowed<'a> {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub status: &'a str,
    pub team_id: i32,
    pub team_name: &'a str,
    pub user_id: i32,
    pub email: &'a str,
    pub profile_key: Option<&'a str>,
}
impl<'a> From<UserInvitesBorrowed<'a>> for UserInvites {
    fn from(
        UserInvitesBorrowed {
            id,
            created,
            status,
            team_id,
            team_name,
            user_id,
            email,
            profile_key,
        }: UserInvitesBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            created,
            status: status.into(),
            team_id,
            team_name: team_name.into(),
            user_id,
            email: email.into(),
            profile_key: profile_key.map(|v| v.into()),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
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
pub struct UserTeamsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserTeamsBorrowed, tokio_postgres::Error>,
    mapper: fn(UserTeamsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserTeamsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(UserTeamsBorrowed) -> R) -> UserTeamsQuery<'c, 'a, 's, C, R, N> {
        UserTeamsQuery {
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
pub struct ActiveTeamQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ActiveTeamBorrowed, tokio_postgres::Error>,
    mapper: fn(ActiveTeamBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ActiveTeamQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ActiveTeamBorrowed) -> R,
    ) -> ActiveTeamQuery<'c, 'a, 's, C, R, N> {
        ActiveTeamQuery {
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
pub struct TeamMemberQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TeamMemberBorrowed, tokio_postgres::Error>,
    mapper: fn(TeamMemberBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TeamMemberQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TeamMemberBorrowed) -> R,
    ) -> TeamMemberQuery<'c, 'a, 's, C, R, N> {
        TeamMemberQuery {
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
pub struct UserInvitesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UserInvitesBorrowed, tokio_postgres::Error>,
    mapper: fn(UserInvitesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UserInvitesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UserInvitesBorrowed) -> R,
    ) -> UserInvitesQuery<'c, 'a, 's, C, R, N> {
        UserInvitesQuery {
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
pub struct IsActiveMemberStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn is_active_member() -> IsActiveMemberStmt {
    IsActiveMemberStmt(
        "SELECT EXISTS ( SELECT 1 FROM core_team t JOIN core_membership m ON m.team_id = t.id WHERE t.id = $1 AND m.user_id = $2 AND m.is_active )",
        None,
    )
}
impl IsActiveMemberStmt {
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
        team_id: &'a i32,
        user_id: &'a i32,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        BoolQuery {
            client,
            params: [team_id, user_id],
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
        IsActiveMemberParams,
        BoolQuery<'c, 'a, 's, C, bool, 2>,
        C,
    > for IsActiveMemberStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a IsActiveMemberParams,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        self.bind(client, &params.team_id, &params.user_id)
    }
}
pub struct UserTeamsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Teams the user has any membership in, invites included, with how many
/// memberships each has, invites included, like Django's `team_list_view`.
/// Django has no ORDER BY; this orders by id to be stable.
pub fn user_teams() -> UserTeamsStmt {
    UserTeamsStmt(
        "SELECT t.id, t.name, t.created, count(*) AS members FROM core_membership m JOIN core_team t ON t.id = m.team_id WHERE m.team_id IN ( SELECT team_id FROM core_membership WHERE user_id = $1 ) GROUP BY t.id ORDER BY t.id",
        None,
    )
}
impl UserTeamsStmt {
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
    ) -> UserTeamsQuery<'c, 'a, 's, C, UserTeams, 1> {
        UserTeamsQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserTeamsBorrowed, tokio_postgres::Error> {
                    Ok(UserTeamsBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created: row.try_get(2)?,
                        members: row.try_get(3)?,
                    })
                },
            mapper: |it| UserTeams::from(it),
        }
    }
}
pub struct ActiveTeamStmt(&'static str, Option<tokio_postgres::Statement>);
/// `get_teams(user)`: a team the user is an active member of.
pub fn active_team() -> ActiveTeamStmt {
    ActiveTeamStmt(
        "SELECT t.id, t.name FROM core_team t JOIN core_membership m ON m.team_id = t.id WHERE t.id = $1 AND m.user_id = $2 AND m.is_active",
        None,
    )
}
impl ActiveTeamStmt {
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
        team_id: &'a i32,
        user_id: &'a i32,
    ) -> ActiveTeamQuery<'c, 'a, 's, C, ActiveTeam, 2> {
        ActiveTeamQuery {
            client,
            params: [team_id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ActiveTeamBorrowed, tokio_postgres::Error> {
                    Ok(ActiveTeamBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                    })
                },
            mapper: |it| ActiveTeam::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ActiveTeamParams,
        ActiveTeamQuery<'c, 'a, 's, C, ActiveTeam, 2>,
        C,
    > for ActiveTeamStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ActiveTeamParams,
    ) -> ActiveTeamQuery<'c, 'a, 's, C, ActiveTeam, 2> {
        self.bind(client, &params.team_id, &params.user_id)
    }
}
pub struct TeamMembersStmt(&'static str, Option<tokio_postgres::Statement>);
/// Every membership of the team, invites included. Django has no ORDER BY;
/// this orders by id to be stable.
pub fn team_members() -> TeamMembersStmt {
    TeamMembersStmt(
        "SELECT m.id, m.created, m.level, u.id AS user_id, u.name, u.email::text AS email, profile.key AS profile_key FROM core_membership m JOIN core_myuser u ON u.id = m.user_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE m.team_id = $1 ORDER BY m.id",
        None,
    )
}
impl TeamMembersStmt {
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
        team_id: &'a i32,
    ) -> TeamMemberQuery<'c, 'a, 's, C, TeamMember, 1> {
        TeamMemberQuery {
            client,
            params: [team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TeamMemberBorrowed, tokio_postgres::Error> {
                    Ok(TeamMemberBorrowed {
                        id: row.try_get(0)?,
                        created: row.try_get(1)?,
                        level: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        name: row.try_get(4)?,
                        email: row.try_get(5)?,
                        profile_key: row.try_get(6)?,
                    })
                },
            mapper: |it| TeamMember::from(it),
        }
    }
}
pub struct TeamMemberStmt(&'static str, Option<tokio_postgres::Statement>);
/// One of `team_members`, by its membership's id.
pub fn team_member() -> TeamMemberStmt {
    TeamMemberStmt(
        "SELECT m.id, m.created, m.level, u.id AS user_id, u.name, u.email::text AS email, profile.key AS profile_key FROM core_membership m JOIN core_myuser u ON u.id = m.user_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE m.id = $1",
        None,
    )
}
impl TeamMemberStmt {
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
    ) -> TeamMemberQuery<'c, 'a, 's, C, TeamMember, 1> {
        TeamMemberQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TeamMemberBorrowed, tokio_postgres::Error> {
                    Ok(TeamMemberBorrowed {
                        id: row.try_get(0)?,
                        created: row.try_get(1)?,
                        level: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        name: row.try_get(4)?,
                        email: row.try_get(5)?,
                        profile_key: row.try_get(6)?,
                    })
                },
            mapper: |it| TeamMember::from(it),
        }
    }
}
pub struct UserInvitesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The user's invites. Like Django's, the "creator" columns are the invited
/// user's, not who sent the invite. Django has no ORDER BY; this orders by id.
pub fn user_invites() -> UserInvitesStmt {
    UserInvitesStmt(
        "SELECT i.id, i.created, i.status, m.team_id, t.name AS team_name, m.user_id, u.email::text AS email, profile.key AS profile_key FROM core_invite i JOIN core_membership m ON m.id = i.membership_id JOIN core_team t ON t.id = m.team_id JOIN core_myuser u ON u.id = m.user_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE m.user_id = $1 ORDER BY i.id",
        None,
    )
}
impl UserInvitesStmt {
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
    ) -> UserInvitesQuery<'c, 'a, 's, C, UserInvites, 1> {
        UserInvitesQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UserInvitesBorrowed, tokio_postgres::Error> {
                    Ok(UserInvitesBorrowed {
                        id: row.try_get(0)?,
                        created: row.try_get(1)?,
                        status: row.try_get(2)?,
                        team_id: row.try_get(3)?,
                        team_name: row.try_get(4)?,
                        user_id: row.try_get(5)?,
                        email: row.try_get(6)?,
                        profile_key: row.try_get(7)?,
                    })
                },
            mapper: |it| UserInvites::from(it),
        }
    }
}
pub struct ActiveTeamIdsStmt(&'static str, Option<tokio_postgres::Statement>);
/// `get_teams(user)`: the teams the user is an active member of.
pub fn active_team_ids() -> ActiveTeamIdsStmt {
    ActiveTeamIdsStmt(
        "SELECT team_id FROM core_membership WHERE user_id = $1 AND is_active",
        None,
    )
}
impl ActiveTeamIdsStmt {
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
    ) -> I32Query<'c, 'a, 's, C, i32, 1> {
        I32Query {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct InsertTeamStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_team() -> InsertTeamStmt {
    InsertTeamStmt(
        "INSERT INTO core_team (name, created, modified) VALUES ($1, now(), now()) RETURNING id",
        None,
    )
}
impl InsertTeamStmt {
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
        name: &'a T1,
    ) -> I32Query<'c, 'a, 's, C, i32, 1> {
        I32Query {
            client,
            params: [name],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct UpdateTeamStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_team() -> UpdateTeamStmt {
    UpdateTeamStmt(
        "UPDATE core_team SET name = $1, modified = now() WHERE id = $2",
        None,
    )
}
impl UpdateTeamStmt {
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
        name: &'a T1,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[name, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateTeamParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateTeamStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateTeamParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.name, &params.id))
    }
}
pub struct TeamRecipeIdsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn team_recipe_ids() -> TeamRecipeIdsStmt {
    TeamRecipeIdsStmt("SELECT id FROM core_recipe WHERE team_id = $1", None)
}
impl TeamRecipeIdsStmt {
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
        team_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 1> {
        I32Query {
            client,
            params: [team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct DeleteTeamStmt(&'static str, Option<tokio_postgres::Statement>);
/// `team.delete()`, after `delete_recipes` for the team's recipes. Like that
/// query, this does what Django's collector does as the foreign keys don't
/// cascade in the database.
///
/// Django's collector refuses to delete a team with scheduled recipes, as
/// `ScheduledRecipe.calendar` is `PROTECT`, and 500s. They belong to the team
/// like its recipes do, so this deletes them.
pub fn delete_team() -> DeleteTeamStmt {
    DeleteTeamStmt(
        "WITH calendars AS ( SELECT id FROM core_calendar WHERE team_id = $1 ), memberships AS ( SELECT id FROM core_membership WHERE team_id = $1 ), schedules AS ( SELECT id FROM core_scheduledrecipe WHERE team_id = $1 ), versions AS ( SELECT id FROM recipe_historical WHERE team_id = $1 ), invites AS ( DELETE FROM core_invite WHERE membership_id IN (SELECT id FROM memberships) ), deleted_memberships AS ( DELETE FROM core_membership WHERE id IN (SELECT id FROM memberships) ), schedule_events AS ( DELETE FROM schedule_event WHERE scheduled_recipe_id IN (SELECT id FROM schedules) ), scheduled_recipes AS ( DELETE FROM core_scheduledrecipe WHERE id IN (SELECT id FROM schedules) ), ingredient_versions AS ( DELETE FROM ingredient_historical WHERE team_id = $1 OR recipe_historical_id IN (SELECT id FROM versions) ), section_versions AS ( DELETE FROM section_historical WHERE team_id = $1 OR recipe_historical_id IN (SELECT id FROM versions) ), step_versions AS ( DELETE FROM step_historical WHERE team_id = $1 OR recipe_historical_id IN (SELECT id FROM versions) ), recipe_versions AS ( DELETE FROM recipe_historical WHERE id IN (SELECT id FROM versions) ), users AS ( UPDATE core_myuser SET schedule_team_id = CASE WHEN schedule_team_id = $1 THEN NULL ELSE schedule_team_id END, pinned_calendar_id = CASE WHEN pinned_calendar_id IN (SELECT id FROM calendars) THEN NULL ELSE pinned_calendar_id END WHERE schedule_team_id = $1 OR pinned_calendar_id IN (SELECT id FROM calendars) ), deleted_calendars AS ( DELETE FROM core_calendar WHERE id IN (SELECT id FROM calendars) ) DELETE FROM core_team WHERE id = $1",
        None,
    )
}
impl DeleteTeamStmt {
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
