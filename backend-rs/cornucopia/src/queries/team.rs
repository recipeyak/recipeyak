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
pub struct TeamMembers {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub level: String,
    pub user_id: i32,
    pub name: Option<String>,
    pub email: String,
    pub profile_key: Option<String>,
}
pub struct TeamMembersBorrowed<'a> {
    pub id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub level: &'a str,
    pub user_id: i32,
    pub name: Option<&'a str>,
    pub email: &'a str,
    pub profile_key: Option<&'a str>,
}
impl<'a> From<TeamMembersBorrowed<'a>> for TeamMembers {
    fn from(
        TeamMembersBorrowed {
            id,
            created,
            level,
            user_id,
            name,
            email,
            profile_key,
        }: TeamMembersBorrowed<'a>,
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
pub struct TeamMembersQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TeamMembersBorrowed, tokio_postgres::Error>,
    mapper: fn(TeamMembersBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TeamMembersQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TeamMembersBorrowed) -> R,
    ) -> TeamMembersQuery<'c, 'a, 's, C, R, N> {
        TeamMembersQuery {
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
    ) -> TeamMembersQuery<'c, 'a, 's, C, TeamMembers, 1> {
        TeamMembersQuery {
            client,
            params: [team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TeamMembersBorrowed, tokio_postgres::Error> {
                    Ok(TeamMembersBorrowed {
                        id: row.try_get(0)?,
                        created: row.try_get(1)?,
                        level: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        name: row.try_get(4)?,
                        email: row.try_get(5)?,
                        profile_key: row.try_get(6)?,
                    })
                },
            mapper: |it| TeamMembers::from(it),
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
