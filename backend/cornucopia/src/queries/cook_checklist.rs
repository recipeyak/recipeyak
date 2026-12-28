// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct CookChecklistParams {
    pub recipe_id: i32,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct UpsertCookChecklistCheckParams {
    pub recipe_id: i32,
    pub ingredient_id: i32,
    pub checked: bool,
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct CookChecklist {
    pub ingredient_id: i32,
    pub checked: bool,
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct CookChecklistQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CookChecklist, tokio_postgres::Error>,
    mapper: fn(CookChecklist) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CookChecklistQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(CookChecklist) -> R) -> CookChecklistQuery<'c, 'a, 's, C, R, N> {
        CookChecklistQuery {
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
pub struct CookChecklistStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_cook_checklist(team=team).filter(recipe_id=...)`
pub fn cook_checklist() -> CookChecklistStmt {
    CookChecklistStmt(
        "SELECT c.ingredient_id, c.checked FROM recipe_cook_checklist_check c JOIN core_recipe r ON r.id = c.recipe_id WHERE c.recipe_id = $1 AND r.team_id = $2",
        None,
    )
}
impl CookChecklistStmt {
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
        recipe_id: &'a i32,
        team_id: &'a i32,
    ) -> CookChecklistQuery<'c, 'a, 's, C, CookChecklist, 2> {
        CookChecklistQuery {
            client,
            params: [recipe_id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<CookChecklist, tokio_postgres::Error> {
                Ok(CookChecklist {
                    ingredient_id: row.try_get(0)?,
                    checked: row.try_get(1)?,
                })
            },
            mapper: |it| CookChecklist::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CookChecklistParams,
        CookChecklistQuery<'c, 'a, 's, C, CookChecklist, 2>,
        C,
    > for CookChecklistStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CookChecklistParams,
    ) -> CookChecklistQuery<'c, 'a, 's, C, CookChecklist, 2> {
        self.bind(client, &params.recipe_id, &params.team_id)
    }
}
pub struct UpsertCookChecklistCheckStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn upsert_cook_checklist_check() -> UpsertCookChecklistCheckStmt {
    UpsertCookChecklistCheckStmt(
        "INSERT INTO recipe_cook_checklist_check (recipe_id, ingredient_id, checked, created, modified) VALUES ($1, $2, $3, now(), now()) ON CONFLICT ON CONSTRAINT recipe_ingredient_uniq DO UPDATE SET checked = EXCLUDED.checked, modified = now()",
        None,
    )
}
impl UpsertCookChecklistCheckStmt {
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
        recipe_id: &'a i32,
        ingredient_id: &'a i32,
        checked: &'a bool,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[recipe_id, ingredient_id, checked])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpsertCookChecklistCheckParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpsertCookChecklistCheckStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpsertCookChecklistCheckParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.recipe_id,
            &params.ingredient_id,
            &params.checked,
        ))
    }
}
