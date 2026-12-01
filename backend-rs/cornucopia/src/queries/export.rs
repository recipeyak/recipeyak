// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct ExportRecipesParams {
    pub team_id: i32,
    pub recipe_id: Option<i32>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExportRecipes {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub time: Option<String>,
    pub source: Option<String>,
    pub tags: Option<Vec<String>>,
}
pub struct ExportRecipesBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub time: Option<&'a str>,
    pub source: Option<&'a str>,
    pub tags: Option<crate::ArrayIterator<'a, &'a str>>,
}
impl<'a> From<ExportRecipesBorrowed<'a>> for ExportRecipes {
    fn from(
        ExportRecipesBorrowed {
            id,
            name,
            author,
            time,
            source,
            tags,
        }: ExportRecipesBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            time: time.map(|v| v.into()),
            source: source.map(|v| v.into()),
            tags: tags.map(|v| v.map(|v| v.into()).collect()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExportIngredients {
    pub recipe_id: i32,
    pub quantity: String,
    pub name: String,
    pub description: String,
    pub optional: bool,
    pub position: String,
}
pub struct ExportIngredientsBorrowed<'a> {
    pub recipe_id: i32,
    pub quantity: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub optional: bool,
    pub position: &'a str,
}
impl<'a> From<ExportIngredientsBorrowed<'a>> for ExportIngredients {
    fn from(
        ExportIngredientsBorrowed {
            recipe_id,
            quantity,
            name,
            description,
            optional,
            position,
        }: ExportIngredientsBorrowed<'a>,
    ) -> Self {
        Self {
            recipe_id,
            quantity: quantity.into(),
            name: name.into(),
            description: description.into(),
            optional,
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExportSections {
    pub recipe_id: i32,
    pub title: String,
    pub position: String,
}
pub struct ExportSectionsBorrowed<'a> {
    pub recipe_id: i32,
    pub title: &'a str,
    pub position: &'a str,
}
impl<'a> From<ExportSectionsBorrowed<'a>> for ExportSections {
    fn from(
        ExportSectionsBorrowed {
            recipe_id,
            title,
            position,
        }: ExportSectionsBorrowed<'a>,
    ) -> Self {
        Self {
            recipe_id,
            title: title.into(),
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExportSteps {
    pub recipe_id: i32,
    pub text: String,
    pub position: String,
}
pub struct ExportStepsBorrowed<'a> {
    pub recipe_id: i32,
    pub text: &'a str,
    pub position: &'a str,
}
impl<'a> From<ExportStepsBorrowed<'a>> for ExportSteps {
    fn from(
        ExportStepsBorrowed {
            recipe_id,
            text,
            position,
        }: ExportStepsBorrowed<'a>,
    ) -> Self {
        Self {
            recipe_id,
            text: text.into(),
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct BotRecipe {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub image_key: Option<String>,
}
pub struct BotRecipeBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub image_key: Option<&'a str>,
}
impl<'a> From<BotRecipeBorrowed<'a>> for BotRecipe {
    fn from(
        BotRecipeBorrowed {
            id,
            name,
            author,
            image_key,
        }: BotRecipeBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            image_key: image_key.map(|v| v.into()),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct ExportRecipesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ExportRecipesBorrowed, tokio_postgres::Error>,
    mapper: fn(ExportRecipesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ExportRecipesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ExportRecipesBorrowed) -> R,
    ) -> ExportRecipesQuery<'c, 'a, 's, C, R, N> {
        ExportRecipesQuery {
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
pub struct ExportIngredientsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ExportIngredientsBorrowed, tokio_postgres::Error>,
    mapper: fn(ExportIngredientsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ExportIngredientsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ExportIngredientsBorrowed) -> R,
    ) -> ExportIngredientsQuery<'c, 'a, 's, C, R, N> {
        ExportIngredientsQuery {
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
pub struct ExportSectionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ExportSectionsBorrowed, tokio_postgres::Error>,
    mapper: fn(ExportSectionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ExportSectionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ExportSectionsBorrowed) -> R,
    ) -> ExportSectionsQuery<'c, 'a, 's, C, R, N> {
        ExportSectionsQuery {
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
pub struct ExportStepsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ExportStepsBorrowed, tokio_postgres::Error>,
    mapper: fn(ExportStepsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ExportStepsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ExportStepsBorrowed) -> R,
    ) -> ExportStepsQuery<'c, 'a, 's, C, R, N> {
        ExportStepsQuery {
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
pub struct BotRecipeQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<BotRecipeBorrowed, tokio_postgres::Error>,
    mapper: fn(BotRecipeBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> BotRecipeQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(BotRecipeBorrowed) -> R) -> BotRecipeQuery<'c, 'a, 's, C, R, N> {
        BotRecipeQuery {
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
pub struct ExportRecipesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The team's recipes, or one of them. Django has no order; this orders by
/// id.
pub fn export_recipes() -> ExportRecipesStmt {
    ExportRecipesStmt(
        "SELECT id, name, author, \"time\", source, tags FROM core_recipe WHERE team_id = $1 AND ($2::int4 IS NULL OR id = $2) ORDER BY id",
        None,
    )
}
impl ExportRecipesStmt {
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
        recipe_id: &'a Option<i32>,
    ) -> ExportRecipesQuery<'c, 'a, 's, C, ExportRecipes, 2> {
        ExportRecipesQuery {
            client,
            params: [team_id, recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ExportRecipesBorrowed, tokio_postgres::Error> {
                    Ok(ExportRecipesBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        author: row.try_get(2)?,
                        time: row.try_get(3)?,
                        source: row.try_get(4)?,
                        tags: row.try_get(5)?,
                    })
                },
            mapper: |it| ExportRecipes::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ExportRecipesParams,
        ExportRecipesQuery<'c, 'a, 's, C, ExportRecipes, 2>,
        C,
    > for ExportRecipesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ExportRecipesParams,
    ) -> ExportRecipesQuery<'c, 'a, 's, C, ExportRecipes, 2> {
        self.bind(client, &params.team_id, &params.recipe_id)
    }
}
pub struct ExportIngredientsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn export_ingredients() -> ExportIngredientsStmt {
    ExportIngredientsStmt(
        "SELECT recipe_id, quantity, name, description, optional, \"position\" FROM core_ingredient WHERE recipe_id = ANY($1) ORDER BY recipe_id, \"position\"",
        None,
    )
}
impl ExportIngredientsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>(
        &'s self,
        client: &'c C,
        recipe_ids: &'a T1,
    ) -> ExportIngredientsQuery<'c, 'a, 's, C, ExportIngredients, 1> {
        ExportIngredientsQuery {
            client,
            params: [recipe_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ExportIngredientsBorrowed, tokio_postgres::Error> {
                Ok(ExportIngredientsBorrowed {
                    recipe_id: row.try_get(0)?,
                    quantity: row.try_get(1)?,
                    name: row.try_get(2)?,
                    description: row.try_get(3)?,
                    optional: row.try_get(4)?,
                    position: row.try_get(5)?,
                })
            },
            mapper: |it| ExportIngredients::from(it),
        }
    }
}
pub struct ExportSectionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn export_sections() -> ExportSectionsStmt {
    ExportSectionsStmt(
        "SELECT recipe_id, title, \"position\" FROM core_section WHERE recipe_id = ANY($1) ORDER BY recipe_id, \"position\"",
        None,
    )
}
impl ExportSectionsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>(
        &'s self,
        client: &'c C,
        recipe_ids: &'a T1,
    ) -> ExportSectionsQuery<'c, 'a, 's, C, ExportSections, 1> {
        ExportSectionsQuery {
            client,
            params: [recipe_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ExportSectionsBorrowed, tokio_postgres::Error> {
                Ok(ExportSectionsBorrowed {
                    recipe_id: row.try_get(0)?,
                    title: row.try_get(1)?,
                    position: row.try_get(2)?,
                })
            },
            mapper: |it| ExportSections::from(it),
        }
    }
}
pub struct ExportStepsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn export_steps() -> ExportStepsStmt {
    ExportStepsStmt(
        "SELECT recipe_id, text, \"position\" FROM core_step WHERE recipe_id = ANY($1) ORDER BY recipe_id, \"position\"",
        None,
    )
}
impl ExportStepsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>(
        &'s self,
        client: &'c C,
        recipe_ids: &'a T1,
    ) -> ExportStepsQuery<'c, 'a, 's, C, ExportSteps, 1> {
        ExportStepsQuery {
            client,
            params: [recipe_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ExportStepsBorrowed, tokio_postgres::Error> {
                    Ok(ExportStepsBorrowed {
                        recipe_id: row.try_get(0)?,
                        text: row.try_get(1)?,
                        position: row.try_get(2)?,
                    })
                },
            mapper: |it| ExportSteps::from(it),
        }
    }
}
pub struct BotRecipeStmt(&'static str, Option<tokio_postgres::Statement>);
/// Any recipe, for link previews, which have no session.
pub fn bot_recipe() -> BotRecipeStmt {
    BotRecipeStmt(
        "SELECT r.id, r.name, r.author, image.key AS image_key FROM core_recipe r LEFT JOIN core_upload image ON image.id = r.primary_image_id WHERE r.id = $1",
        None,
    )
}
impl BotRecipeStmt {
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
    ) -> BotRecipeQuery<'c, 'a, 's, C, BotRecipe, 1> {
        BotRecipeQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<BotRecipeBorrowed, tokio_postgres::Error> {
                    Ok(BotRecipeBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        author: row.try_get(2)?,
                        image_key: row.try_get(3)?,
                    })
                },
            mapper: |it| BotRecipe::from(it),
        }
    }
}
