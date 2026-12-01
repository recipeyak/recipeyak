// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct IcalUserCalendarParams<T1: crate::StringSql> {
    pub team_id: i32,
    pub secret_key: T1,
}
#[derive(Debug)]
pub struct IcalTeamNameParams<T1: crate::StringSql> {
    pub team_id: i32,
    pub secret_key: T1,
}
#[derive(Clone, Copy, Debug)]
pub struct IcalEventsParams {
    pub team_id: i32,
    pub calendar_id: Option<i32>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct IcalEvents {
    pub id: i32,
    pub on: chrono::NaiveDate,
    pub created: chrono::DateTime<chrono::Utc>,
    pub recipe_id: i32,
    pub recipe_time: Option<String>,
    pub recipe_name: String,
}
pub struct IcalEventsBorrowed<'a> {
    pub id: i32,
    pub on: chrono::NaiveDate,
    pub created: chrono::DateTime<chrono::Utc>,
    pub recipe_id: i32,
    pub recipe_time: Option<&'a str>,
    pub recipe_name: &'a str,
}
impl<'a> From<IcalEventsBorrowed<'a>> for IcalEvents {
    fn from(
        IcalEventsBorrowed {
            id,
            on,
            created,
            recipe_id,
            recipe_time,
            recipe_name,
        }: IcalEventsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            on,
            created,
            recipe_id,
            recipe_time: recipe_time.map(|v| v.into()),
            recipe_name: recipe_name.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct Optioni32Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<Option<i32>, tokio_postgres::Error>,
    mapper: fn(Option<i32>) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> Optioni32Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(Option<i32>) -> R) -> Optioni32Query<'c, 'a, 's, C, R, N> {
        Optioni32Query {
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
pub struct IcalEventsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<IcalEventsBorrowed, tokio_postgres::Error>,
    mapper: fn(IcalEventsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IcalEventsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(IcalEventsBorrowed) -> R,
    ) -> IcalEventsQuery<'c, 'a, 's, C, R, N> {
        IcalEventsQuery {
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
pub struct IcalUserCalendarStmt(&'static str, Option<tokio_postgres::Statement>);
/// The pinned calendar of the first user with this team's secret key, like
/// `User.objects.filter(...).first()`. Like Django's, the membership needn't
/// be active.
pub fn ical_user_calendar() -> IcalUserCalendarStmt {
    IcalUserCalendarStmt(
        "SELECT u.pinned_calendar_id FROM core_myuser u JOIN core_membership m ON m.user_id = u.id WHERE m.team_id = $1 AND m.calendar_secret_key = $2 ORDER BY u.id LIMIT 1",
        None,
    )
}
impl IcalUserCalendarStmt {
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
        team_id: &'a i32,
        secret_key: &'a T1,
    ) -> Optioni32Query<'c, 'a, 's, C, Option<i32>, 2> {
        Optioni32Query {
            client,
            params: [team_id, secret_key],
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
        IcalUserCalendarParams<T1>,
        Optioni32Query<'c, 'a, 's, C, Option<i32>, 2>,
        C,
    > for IcalUserCalendarStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a IcalUserCalendarParams<T1>,
    ) -> Optioni32Query<'c, 'a, 's, C, Option<i32>, 2> {
        self.bind(client, &params.team_id, &params.secret_key)
    }
}
pub struct IcalTeamNameStmt(&'static str, Option<tokio_postgres::Statement>);
/// The team's name, if its calendar sync is on for this secret key.
pub fn ical_team_name() -> IcalTeamNameStmt {
    IcalTeamNameStmt(
        "SELECT t.name FROM core_membership m JOIN core_team t ON t.id = m.team_id WHERE m.calendar_sync_enabled AND m.team_id = $1 AND m.calendar_secret_key = $2 LIMIT 1",
        None,
    )
}
impl IcalTeamNameStmt {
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
        team_id: &'a i32,
        secret_key: &'a T1,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        StringQuery {
            client,
            params: [team_id, secret_key],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.into(),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        IcalTeamNameParams<T1>,
        StringQuery<'c, 'a, 's, C, String, 2>,
        C,
    > for IcalTeamNameStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a IcalTeamNameParams<T1>,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        self.bind(client, &params.team_id, &params.secret_key)
    }
}
pub struct IcalEventsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The calendar's recipes scheduled in the last 2 years, by day, then by id
/// where Django's order is arbitrary.
pub fn ical_events() -> IcalEventsStmt {
    IcalEventsStmt(
        "SELECT s.id, s.\"on\", s.created, r.id AS recipe_id, r.\"time\" AS recipe_time, r.name AS recipe_name FROM core_scheduledrecipe s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.created > now() - '2 years'::interval AND s.team_id = $1 AND s.calendar_id = $2 ORDER BY s.\"on\", s.id",
        None,
    )
}
impl IcalEventsStmt {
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
        calendar_id: &'a Option<i32>,
    ) -> IcalEventsQuery<'c, 'a, 's, C, IcalEvents, 2> {
        IcalEventsQuery {
            client,
            params: [team_id, calendar_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<IcalEventsBorrowed, tokio_postgres::Error> {
                    Ok(IcalEventsBorrowed {
                        id: row.try_get(0)?,
                        on: row.try_get(1)?,
                        created: row.try_get(2)?,
                        recipe_id: row.try_get(3)?,
                        recipe_time: row.try_get(4)?,
                        recipe_name: row.try_get(5)?,
                    })
                },
            mapper: |it| IcalEvents::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        IcalEventsParams,
        IcalEventsQuery<'c, 'a, 's, C, IcalEvents, 2>,
        C,
    > for IcalEventsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a IcalEventsParams,
    ) -> IcalEventsQuery<'c, 'a, 's, C, IcalEvents, 2> {
        self.bind(client, &params.team_id, &params.calendar_id)
    }
}
