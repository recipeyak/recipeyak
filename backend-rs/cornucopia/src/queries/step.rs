// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertStepParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub recipe_id: i32,
    pub text: T1,
    pub position: T2,
}
#[derive(Clone, Copy, Debug)]
pub struct TeamStepParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Debug)]
pub struct UpdateStepParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub text: T1,
    pub position: T2,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: i32,
    pub recipe_id: i32,
    pub text: String,
    pub position: String,
}
pub struct StepBorrowed<'a> {
    pub id: i32,
    pub recipe_id: i32,
    pub text: &'a str,
    pub position: &'a str,
}
impl<'a> From<StepBorrowed<'a>> for Step {
    fn from(
        StepBorrowed {
            id,
            recipe_id,
            text,
            position,
        }: StepBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            recipe_id,
            text: text.into(),
            position: position.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct StepQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<StepBorrowed, tokio_postgres::Error>,
    mapper: fn(StepBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> StepQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(StepBorrowed) -> R) -> StepQuery<'c, 'a, 's, C, R, N> {
        StepQuery {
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
pub struct InsertStepStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_step() -> InsertStepStmt {
    InsertStepStmt(
        "INSERT INTO core_step (recipe_id, text, \"position\", created, modified) VALUES ($1, $2, $3, now(), now()) RETURNING id, recipe_id, text, \"position\"",
        None,
    )
}
impl InsertStepStmt {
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
        recipe_id: &'a i32,
        text: &'a T1,
        position: &'a T2,
    ) -> StepQuery<'c, 'a, 's, C, Step, 3> {
        StepQuery {
            client,
            params: [recipe_id, text, position],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<StepBorrowed, tokio_postgres::Error> {
                Ok(StepBorrowed {
                    id: row.try_get(0)?,
                    recipe_id: row.try_get(1)?,
                    text: row.try_get(2)?,
                    position: row.try_get(3)?,
                })
            },
            mapper: |it| Step::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertStepParams<T1, T2>,
        StepQuery<'c, 'a, 's, C, Step, 3>,
        C,
    > for InsertStepStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertStepParams<T1, T2>,
    ) -> StepQuery<'c, 'a, 's, C, Step, 3> {
        self.bind(client, &params.recipe_id, &params.text, &params.position)
    }
}
pub struct TeamStepStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_steps(team=team).get(pk=...)`, locked for the update.
pub fn team_step() -> TeamStepStmt {
    TeamStepStmt(
        "SELECT s.id, s.recipe_id, s.text, s.\"position\" FROM core_step s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.id = $1 AND r.team_id = $2 FOR UPDATE OF s",
        None,
    )
}
impl TeamStepStmt {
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
        team_id: &'a i32,
    ) -> StepQuery<'c, 'a, 's, C, Step, 2> {
        StepQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<StepBorrowed, tokio_postgres::Error> {
                Ok(StepBorrowed {
                    id: row.try_get(0)?,
                    recipe_id: row.try_get(1)?,
                    text: row.try_get(2)?,
                    position: row.try_get(3)?,
                })
            },
            mapper: |it| Step::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, TeamStepParams, StepQuery<'c, 'a, 's, C, Step, 2>, C>
    for TeamStepStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a TeamStepParams,
    ) -> StepQuery<'c, 'a, 's, C, Step, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct UpdateStepStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_step() -> UpdateStepStmt {
    UpdateStepStmt(
        "UPDATE core_step SET text = $1, \"position\" = $2, modified = now() WHERE id = $3",
        None,
    )
}
impl UpdateStepStmt {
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
        text: &'a T1,
        position: &'a T2,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[text, position, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateStepParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateStepStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateStepParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.text, &params.position, &params.id))
    }
}
pub struct DeleteStepStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_step() -> DeleteStepStmt {
    DeleteStepStmt("DELETE FROM core_step WHERE id = $1", None)
}
impl DeleteStepStmt {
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
