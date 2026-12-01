// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct InsertRecipeVersionParams {
    pub actor_id: Option<i32>,
    pub created: Option<chrono::DateTime<chrono::Utc>>,
    pub recipe_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct InsertIngredientVersionsParams {
    pub recipe_historical_id: i32,
    pub recipe_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct InsertSectionVersionsParams {
    pub recipe_historical_id: i32,
    pub recipe_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct InsertStepVersionsParams {
    pub recipe_historical_id: i32,
    pub recipe_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct InsertNoteVersionParams {
    pub actor_id: i32,
    pub note_id: i32,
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
pub struct InsertRecipeVersionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `save_recipe_version`'s RecipeHistorical, a copy of the recipe's fields.
pub fn insert_recipe_version() -> InsertRecipeVersionStmt {
    InsertRecipeVersionStmt(
        "INSERT INTO recipe_historical ( team_id, recipe_id, actor_id, name, author, source, \"time\", servings, archived_at, tags, primary_image_id, created, modified ) SELECT team_id, id, $1, name, author, source, \"time\", servings, archived_at, tags, primary_image_id, coalesce($2, now()), now() FROM core_recipe WHERE id = $3 RETURNING id",
        None,
    )
}
impl InsertRecipeVersionStmt {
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
        actor_id: &'a Option<i32>,
        created: &'a Option<chrono::DateTime<chrono::Utc>>,
        recipe_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        I32Query {
            client,
            params: [actor_id, created, recipe_id],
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
        InsertRecipeVersionParams,
        I32Query<'c, 'a, 's, C, i32, 3>,
        C,
    > for InsertRecipeVersionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertRecipeVersionParams,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        self.bind(client, &params.actor_id, &params.created, &params.recipe_id)
    }
}
pub struct InsertIngredientVersionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Ordered like `recipe.ingredient_set.all()`, so ids follow position.
pub fn insert_ingredient_versions() -> InsertIngredientVersionsStmt {
    InsertIngredientVersionsStmt(
        "INSERT INTO ingredient_historical ( ingredient_id, team_id, recipe_historical_id, quantity, name, description, \"position\", optional, created, modified ) SELECT i.id, r.team_id, $1, i.quantity, i.name, i.description, i.\"position\", i.optional, now(), now() FROM core_ingredient i JOIN core_recipe r ON r.id = i.recipe_id WHERE i.recipe_id = $2 ORDER BY i.\"position\"",
        None,
    )
}
impl InsertIngredientVersionsStmt {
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
        recipe_historical_id: &'a i32,
        recipe_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[recipe_historical_id, recipe_id])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertIngredientVersionsParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertIngredientVersionsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertIngredientVersionsParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_historical_id, &params.recipe_id))
    }
}
pub struct InsertSectionVersionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_section_versions() -> InsertSectionVersionsStmt {
    InsertSectionVersionsStmt(
        "INSERT INTO section_historical ( section_id, team_id, recipe_historical_id, title, \"position\", created, modified ) SELECT s.id, r.team_id, $1, s.title, s.\"position\", now(), now() FROM core_section s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.recipe_id = $2 ORDER BY s.\"position\"",
        None,
    )
}
impl InsertSectionVersionsStmt {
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
        recipe_historical_id: &'a i32,
        recipe_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[recipe_historical_id, recipe_id])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertSectionVersionsParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertSectionVersionsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertSectionVersionsParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_historical_id, &params.recipe_id))
    }
}
pub struct InsertStepVersionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_step_versions() -> InsertStepVersionsStmt {
    InsertStepVersionsStmt(
        "INSERT INTO step_historical ( step_id, team_id, recipe_historical_id, text, \"position\", created, modified ) SELECT s.id, r.team_id, $1, s.text, s.\"position\", now(), now() FROM core_step s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.recipe_id = $2 ORDER BY s.\"position\"",
        None,
    )
}
impl InsertStepVersionsStmt {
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
        recipe_historical_id: &'a i32,
        recipe_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[recipe_historical_id, recipe_id])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertStepVersionsParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertStepVersionsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertStepVersionsParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_historical_id, &params.recipe_id))
    }
}
pub struct InsertNoteVersionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `save_note_version`, with the ids of the note's current uploads.
pub fn insert_note_version() -> InsertNoteVersionStmt {
    InsertNoteVersionStmt(
        "INSERT INTO note_historical (note_id, actor_id, text, upload_ids, created, modified) SELECT n.id, $1, n.text, ARRAY(SELECT id FROM core_upload WHERE note_id = n.id ORDER BY id), now(), now() FROM core_note n WHERE n.id = $2 RETURNING id",
        None,
    )
}
impl InsertNoteVersionStmt {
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
        actor_id: &'a i32,
        note_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        I32Query {
            client,
            params: [actor_id, note_id],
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
        InsertNoteVersionParams,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for InsertNoteVersionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertNoteVersionParams,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.actor_id, &params.note_id)
    }
}
