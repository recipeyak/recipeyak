// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct RecipeExistsParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecipeDetailParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecipeRecentSchedulesParams {
    pub recipe_id: i32,
    pub calendar_id: i32,
    pub start: chrono::NaiveDate,
    pub end: chrono::NaiveDate,
}
#[derive(Clone, Copy, Debug)]
pub struct RecipeIsFavoriteParams {
    pub recipe_id: i32,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecipeForUpdateParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct TeamRecipeParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Debug)]
pub struct UpdateRecipeParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
    T5: crate::StringSql,
    T6: crate::StringSql,
    T7: crate::ArraySql<Item = T6>,
> {
    pub name: T1,
    pub author: Option<T2>,
    pub source: Option<T3>,
    pub time: Option<T4>,
    pub servings: Option<T5>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<T7>,
    pub primary_image_id: Option<i32>,
    pub id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecipeUploadExistsParams {
    pub id: i32,
    pub recipe_id: i32,
}
#[derive(Debug)]
pub struct InsertRecipeChangesParams<
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
    T5: crate::StringSql,
    T6: crate::ArraySql<Item = T5>,
> {
    pub recipe_id: i32,
    pub actor_id: i32,
    pub befores: T2,
    pub afters: T4,
    pub change_types: T6,
}
#[derive(Debug)]
pub struct InsertTimelineEventParams<T1: crate::StringSql> {
    pub action: T1,
    pub created_by_id: i32,
    pub recipe_id: i32,
    pub upload_id: Option<i32>,
}
#[derive(Clone, Copy, Debug)]
pub struct AddFavoriteParams {
    pub recipe_id: i32,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RemoveFavoriteParams {
    pub recipe_id: i32,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct DeleteRecipesParams<T1: crate::ArraySql<Item = i32>> {
    pub ids: T1,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecordRecipeViewParams {
    pub recipe_id: i32,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct RecipeIdBySourceParams<T1: crate::StringSql> {
    pub team_id: i32,
    pub source: T1,
}
#[derive(Debug)]
pub struct InsertRecipeParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
    T5: crate::StringSql,
> {
    pub team_id: i32,
    pub name: T1,
    pub author: Option<T2>,
    pub source: Option<T3>,
    pub time: Option<T4>,
    pub servings: Option<T5>,
    pub scrape_id: Option<i32>,
}
#[derive(Debug)]
pub struct InsertScrapeParams<T1: crate::StringSql, T2: crate::StringSql, T3: crate::StringSql> {
    pub html: T1,
    pub url: T2,
    pub duration_sec: i32,
    pub parsed: T3,
}
#[derive(Debug)]
pub struct InsertPrimaryImageParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
> {
    pub scraped_by_id: i32,
    pub bucket: T1,
    pub key: T2,
    pub recipe_id: i32,
    pub content_type: T3,
}
#[derive(Debug)]
pub struct InsertIngredientsParams<
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
    T5: crate::StringSql,
    T6: crate::ArraySql<Item = T5>,
    T7: crate::StringSql,
    T8: crate::ArraySql<Item = T7>,
    T9: crate::ArraySql<Item = bool>,
> {
    pub recipe_id: i32,
    pub quantities: T2,
    pub names: T4,
    pub descriptions: T6,
    pub positions: T8,
    pub optionals: T9,
}
#[derive(Debug)]
pub struct InsertSectionsParams<
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
> {
    pub recipe_id: i32,
    pub titles: T2,
    pub positions: T4,
}
#[derive(Debug)]
pub struct InsertStepsParams<
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
> {
    pub recipe_id: i32,
    pub texts: T2,
    pub positions: T4,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeDetail {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub source: Option<String>,
    pub time: Option<String>,
    pub servings: Option<String>,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<Vec<String>>,
    pub scrape_id: Option<i32>,
    pub image_id: Option<i32>,
    pub image_key: Option<String>,
    pub image_background_url: Option<String>,
    pub image_content_type: Option<String>,
    pub image_created_by_id: Option<i32>,
    pub image_created_by_name: Option<String>,
    pub image_recipe_source: Option<String>,
}
pub struct RecipeDetailBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub source: Option<&'a str>,
    pub time: Option<&'a str>,
    pub servings: Option<&'a str>,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<crate::ArrayIterator<'a, &'a str>>,
    pub scrape_id: Option<i32>,
    pub image_id: Option<i32>,
    pub image_key: Option<&'a str>,
    pub image_background_url: Option<&'a str>,
    pub image_content_type: Option<&'a str>,
    pub image_created_by_id: Option<i32>,
    pub image_created_by_name: Option<&'a str>,
    pub image_recipe_source: Option<&'a str>,
}
impl<'a> From<RecipeDetailBorrowed<'a>> for RecipeDetail {
    fn from(
        RecipeDetailBorrowed {
            id,
            name,
            author,
            source,
            time,
            servings,
            created,
            modified,
            archived_at,
            tags,
            scrape_id,
            image_id,
            image_key,
            image_background_url,
            image_content_type,
            image_created_by_id,
            image_created_by_name,
            image_recipe_source,
        }: RecipeDetailBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            source: source.map(|v| v.into()),
            time: time.map(|v| v.into()),
            servings: servings.map(|v| v.into()),
            created,
            modified,
            archived_at,
            tags: tags.map(|v| v.map(|v| v.into()).collect()),
            scrape_id,
            image_id,
            image_key: image_key.map(|v| v.into()),
            image_background_url: image_background_url.map(|v| v.into()),
            image_content_type: image_content_type.map(|v| v.into()),
            image_created_by_id,
            image_created_by_name: image_created_by_name.map(|v| v.into()),
            image_recipe_source: image_recipe_source.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeIngredients {
    pub id: i32,
    pub quantity: String,
    pub name: String,
    pub description: String,
    pub position: String,
    pub optional: bool,
}
pub struct RecipeIngredientsBorrowed<'a> {
    pub id: i32,
    pub quantity: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub position: &'a str,
    pub optional: bool,
}
impl<'a> From<RecipeIngredientsBorrowed<'a>> for RecipeIngredients {
    fn from(
        RecipeIngredientsBorrowed {
            id,
            quantity,
            name,
            description,
            position,
            optional,
        }: RecipeIngredientsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            quantity: quantity.into(),
            name: name.into(),
            description: description.into(),
            position: position.into(),
            optional,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeSteps {
    pub id: i32,
    pub text: String,
    pub position: String,
}
pub struct RecipeStepsBorrowed<'a> {
    pub id: i32,
    pub text: &'a str,
    pub position: &'a str,
}
impl<'a> From<RecipeStepsBorrowed<'a>> for RecipeSteps {
    fn from(RecipeStepsBorrowed { id, text, position }: RecipeStepsBorrowed<'a>) -> Self {
        Self {
            id,
            text: text.into(),
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeSections {
    pub id: i32,
    pub title: String,
    pub position: String,
}
pub struct RecipeSectionsBorrowed<'a> {
    pub id: i32,
    pub title: &'a str,
    pub position: &'a str,
}
impl<'a> From<RecipeSectionsBorrowed<'a>> for RecipeSections {
    fn from(
        RecipeSectionsBorrowed {
            id,
            title,
            position,
        }: RecipeSectionsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeTimelineEvent {
    pub id: i32,
    pub action: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<String>,
    pub created_by_email: Option<String>,
    pub created_by_profile_key: Option<String>,
}
pub struct RecipeTimelineEventBorrowed<'a> {
    pub id: i32,
    pub action: &'a str,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: Option<&'a str>,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<RecipeTimelineEventBorrowed<'a>> for RecipeTimelineEvent {
    fn from(
        RecipeTimelineEventBorrowed {
            id,
            action,
            created,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: RecipeTimelineEventBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            action: action.into(),
            created,
            created_by_id,
            created_by_name: created_by_name.map(|v| v.into()),
            created_by_email: created_by_email.map(|v| v.into()),
            created_by_profile_key: created_by_profile_key.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct RecipeRecentSchedules {
    pub id: i32,
    pub on: chrono::NaiveDate,
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct RecipeSchedules {
    pub id: i32,
    pub on: chrono::NaiveDate,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeForUpdate {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub source: Option<String>,
    pub time: Option<String>,
    pub servings: Option<String>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<Vec<String>>,
    pub primary_image_id: Option<i32>,
}
pub struct RecipeForUpdateBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub source: Option<&'a str>,
    pub time: Option<&'a str>,
    pub servings: Option<&'a str>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<crate::ArrayIterator<'a, &'a str>>,
    pub primary_image_id: Option<i32>,
}
impl<'a> From<RecipeForUpdateBorrowed<'a>> for RecipeForUpdate {
    fn from(
        RecipeForUpdateBorrowed {
            id,
            name,
            author,
            source,
            time,
            servings,
            archived_at,
            tags,
            primary_image_id,
        }: RecipeForUpdateBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            source: source.map(|v| v.into()),
            time: time.map(|v| v.into()),
            servings: servings.map(|v| v.into()),
            archived_at,
            tags: tags.map(|v| v.map(|v| v.into()).collect()),
            primary_image_id,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct TeamRecipe {
    pub id: i32,
    pub primary_image_id: Option<i32>,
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
pub struct RecipeDetailQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeDetailBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeDetailBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeDetailQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeDetailBorrowed) -> R,
    ) -> RecipeDetailQuery<'c, 'a, 's, C, R, N> {
        RecipeDetailQuery {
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
pub struct RecipeIngredientsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeIngredientsBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeIngredientsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeIngredientsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeIngredientsBorrowed) -> R,
    ) -> RecipeIngredientsQuery<'c, 'a, 's, C, R, N> {
        RecipeIngredientsQuery {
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
pub struct RecipeStepsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeStepsBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeStepsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeStepsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeStepsBorrowed) -> R,
    ) -> RecipeStepsQuery<'c, 'a, 's, C, R, N> {
        RecipeStepsQuery {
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
pub struct RecipeSectionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeSectionsBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeSectionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeSectionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeSectionsBorrowed) -> R,
    ) -> RecipeSectionsQuery<'c, 'a, 's, C, R, N> {
        RecipeSectionsQuery {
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
pub struct RecipeTimelineEventQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<RecipeTimelineEventBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeTimelineEventBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeTimelineEventQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeTimelineEventBorrowed) -> R,
    ) -> RecipeTimelineEventQuery<'c, 'a, 's, C, R, N> {
        RecipeTimelineEventQuery {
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
pub struct RecipeRecentSchedulesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeRecentSchedules, tokio_postgres::Error>,
    mapper: fn(RecipeRecentSchedules) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeRecentSchedulesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeRecentSchedules) -> R,
    ) -> RecipeRecentSchedulesQuery<'c, 'a, 's, C, R, N> {
        RecipeRecentSchedulesQuery {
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
pub struct RecipeSchedulesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeSchedules, tokio_postgres::Error>,
    mapper: fn(RecipeSchedules) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeSchedulesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeSchedules) -> R,
    ) -> RecipeSchedulesQuery<'c, 'a, 's, C, R, N> {
        RecipeSchedulesQuery {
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
pub struct RecipeForUpdateQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeForUpdateBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeForUpdateBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeForUpdateQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeForUpdateBorrowed) -> R,
    ) -> RecipeForUpdateQuery<'c, 'a, 's, C, R, N> {
        RecipeForUpdateQuery {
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
pub struct TeamRecipeQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TeamRecipe, tokio_postgres::Error>,
    mapper: fn(TeamRecipe) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TeamRecipeQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(TeamRecipe) -> R) -> TeamRecipeQuery<'c, 'a, 's, C, R, N> {
        TeamRecipeQuery {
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
pub struct RecipeExistsStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_recipes(team=team).filter(id=...)`
pub fn recipe_exists() -> RecipeExistsStmt {
    RecipeExistsStmt(
        "SELECT EXISTS (SELECT 1 FROM core_recipe WHERE id = $1 AND team_id = $2)",
        None,
    )
}
impl RecipeExistsStmt {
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
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        BoolQuery {
            client,
            params: [id, team_id],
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
        RecipeExistsParams,
        BoolQuery<'c, 'a, 's, C, bool, 2>,
        C,
    > for RecipeExistsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeExistsParams,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct RecipeDetailStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_recipe_or_404`, with the primary image `serialize_upload` needs.
pub fn recipe_detail() -> RecipeDetailStmt {
    RecipeDetailStmt(
        "SELECT r.id, r.name, r.author, r.source, r.\"time\", r.servings, r.created, r.modified, r.archived_at, r.tags, r.scrape_id, image.id AS image_id, image.key AS image_key, image.background_url AS image_background_url, image.content_type AS image_content_type, image.created_by_id AS image_created_by_id, image_creator.name AS image_created_by_name, image_recipe.source AS image_recipe_source FROM core_recipe r LEFT JOIN core_upload image ON image.id = r.primary_image_id LEFT JOIN core_myuser image_creator ON image_creator.id = image.created_by_id LEFT JOIN core_recipe image_recipe ON image_recipe.id = image.recipe_id WHERE r.id = $1 AND r.team_id = $2",
        None,
    )
}
impl RecipeDetailStmt {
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
    ) -> RecipeDetailQuery<'c, 'a, 's, C, RecipeDetail, 2> {
        RecipeDetailQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeDetailBorrowed, tokio_postgres::Error> {
                    Ok(RecipeDetailBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        author: row.try_get(2)?,
                        source: row.try_get(3)?,
                        time: row.try_get(4)?,
                        servings: row.try_get(5)?,
                        created: row.try_get(6)?,
                        modified: row.try_get(7)?,
                        archived_at: row.try_get(8)?,
                        tags: row.try_get(9)?,
                        scrape_id: row.try_get(10)?,
                        image_id: row.try_get(11)?,
                        image_key: row.try_get(12)?,
                        image_background_url: row.try_get(13)?,
                        image_content_type: row.try_get(14)?,
                        image_created_by_id: row.try_get(15)?,
                        image_created_by_name: row.try_get(16)?,
                        image_recipe_source: row.try_get(17)?,
                    })
                },
            mapper: |it| RecipeDetail::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        RecipeDetailParams,
        RecipeDetailQuery<'c, 'a, 's, C, RecipeDetail, 2>,
        C,
    > for RecipeDetailStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeDetailParams,
    ) -> RecipeDetailQuery<'c, 'a, 's, C, RecipeDetail, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct RecipeIngredientsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["position"]`.
pub fn recipe_ingredients() -> RecipeIngredientsStmt {
    RecipeIngredientsStmt(
        "SELECT id, quantity, name, description, \"position\", optional FROM core_ingredient WHERE recipe_id = $1 ORDER BY \"position\"",
        None,
    )
}
impl RecipeIngredientsStmt {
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
    ) -> RecipeIngredientsQuery<'c, 'a, 's, C, RecipeIngredients, 1> {
        RecipeIngredientsQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeIngredientsBorrowed, tokio_postgres::Error> {
                Ok(RecipeIngredientsBorrowed {
                    id: row.try_get(0)?,
                    quantity: row.try_get(1)?,
                    name: row.try_get(2)?,
                    description: row.try_get(3)?,
                    position: row.try_get(4)?,
                    optional: row.try_get(5)?,
                })
            },
            mapper: |it| RecipeIngredients::from(it),
        }
    }
}
pub struct RecipeStepsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["position"]`.
pub fn recipe_steps() -> RecipeStepsStmt {
    RecipeStepsStmt(
        "SELECT id, text, \"position\" FROM core_step WHERE recipe_id = $1 ORDER BY \"position\"",
        None,
    )
}
impl RecipeStepsStmt {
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
    ) -> RecipeStepsQuery<'c, 'a, 's, C, RecipeSteps, 1> {
        RecipeStepsQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeStepsBorrowed, tokio_postgres::Error> {
                    Ok(RecipeStepsBorrowed {
                        id: row.try_get(0)?,
                        text: row.try_get(1)?,
                        position: row.try_get(2)?,
                    })
                },
            mapper: |it| RecipeSteps::from(it),
        }
    }
}
pub struct RecipeSectionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["position"]`.
pub fn recipe_sections() -> RecipeSectionsStmt {
    RecipeSectionsStmt(
        "SELECT id, title, \"position\" FROM core_section WHERE recipe_id = $1 ORDER BY \"position\"",
        None,
    )
}
impl RecipeSectionsStmt {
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
    ) -> RecipeSectionsQuery<'c, 'a, 's, C, RecipeSections, 1> {
        RecipeSectionsQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeSectionsBorrowed, tokio_postgres::Error> {
                Ok(RecipeSectionsBorrowed {
                    id: row.try_get(0)?,
                    title: row.try_get(1)?,
                    position: row.try_get(2)?,
                })
            },
            mapper: |it| RecipeSections::from(it),
        }
    }
}
pub struct RecipeTimelineEventsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["-created"]`. `IGNORED_TIMELINE_EVENTS` are
/// filtered out in Rust, like the serializer does.
pub fn recipe_timeline_events() -> RecipeTimelineEventsStmt {
    RecipeTimelineEventsStmt(
        "SELECT e.id, e.action, e.created, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM timeline_event e LEFT JOIN core_myuser u ON u.id = e.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE e.recipe_id = $1 ORDER BY e.created DESC",
        None,
    )
}
impl RecipeTimelineEventsStmt {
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
    ) -> RecipeTimelineEventQuery<'c, 'a, 's, C, RecipeTimelineEvent, 1> {
        RecipeTimelineEventQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeTimelineEventBorrowed, tokio_postgres::Error> {
                Ok(RecipeTimelineEventBorrowed {
                    id: row.try_get(0)?,
                    action: row.try_get(1)?,
                    created: row.try_get(2)?,
                    created_by_id: row.try_get(3)?,
                    created_by_name: row.try_get(4)?,
                    created_by_email: row.try_get(5)?,
                    created_by_profile_key: row.try_get(6)?,
                })
            },
            mapper: |it| RecipeTimelineEvent::from(it),
        }
    }
}
pub struct RecipeRecentSchedulesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["-on"]`.
pub fn recipe_recent_schedules() -> RecipeRecentSchedulesStmt {
    RecipeRecentSchedulesStmt(
        "SELECT id, \"on\" FROM core_scheduledrecipe WHERE recipe_id = $1 AND calendar_id = $2 AND \"on\" >= $3 AND \"on\" <= $4 ORDER BY \"on\" DESC",
        None,
    )
}
impl RecipeRecentSchedulesStmt {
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
        calendar_id: &'a i32,
        start: &'a chrono::NaiveDate,
        end: &'a chrono::NaiveDate,
    ) -> RecipeRecentSchedulesQuery<'c, 'a, 's, C, RecipeRecentSchedules, 4> {
        RecipeRecentSchedulesQuery {
            client,
            params: [recipe_id, calendar_id, start, end],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeRecentSchedules, tokio_postgres::Error> {
                    Ok(RecipeRecentSchedules {
                        id: row.try_get(0)?,
                        on: row.try_get(1)?,
                    })
                },
            mapper: |it| RecipeRecentSchedules::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        RecipeRecentSchedulesParams,
        RecipeRecentSchedulesQuery<'c, 'a, 's, C, RecipeRecentSchedules, 4>,
        C,
    > for RecipeRecentSchedulesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeRecentSchedulesParams,
    ) -> RecipeRecentSchedulesQuery<'c, 'a, 's, C, RecipeRecentSchedules, 4> {
        self.bind(
            client,
            &params.recipe_id,
            &params.calendar_id,
            &params.start,
            &params.end,
        )
    }
}
pub struct RecipeSchedulesStmt(&'static str, Option<tokio_postgres::Statement>);
/// Every ScheduledRecipe of the recipe in its team, on any calendar. The
/// model's `ordering = ["-on"]`.
pub fn recipe_schedules() -> RecipeSchedulesStmt {
    RecipeSchedulesStmt(
        "SELECT s.id, s.\"on\" FROM core_scheduledrecipe s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.recipe_id = $1 AND s.team_id = r.team_id ORDER BY s.\"on\" DESC",
        None,
    )
}
impl RecipeSchedulesStmt {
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
    ) -> RecipeSchedulesQuery<'c, 'a, 's, C, RecipeSchedules, 1> {
        RecipeSchedulesQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeSchedules, tokio_postgres::Error> {
                    Ok(RecipeSchedules {
                        id: row.try_get(0)?,
                        on: row.try_get(1)?,
                    })
                },
            mapper: |it| RecipeSchedules::from(it),
        }
    }
}
pub struct RecipeIsFavoriteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn recipe_is_favorite() -> RecipeIsFavoriteStmt {
    RecipeIsFavoriteStmt(
        "SELECT EXISTS ( SELECT 1 FROM recipe_favorite WHERE recipe_id = $1 AND user_id = $2 )",
        None,
    )
}
impl RecipeIsFavoriteStmt {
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
        user_id: &'a i32,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        BoolQuery {
            client,
            params: [recipe_id, user_id],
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
        RecipeIsFavoriteParams,
        BoolQuery<'c, 'a, 's, C, bool, 2>,
        C,
    > for RecipeIsFavoriteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeIsFavoriteParams,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        self.bind(client, &params.recipe_id, &params.user_id)
    }
}
pub struct RecipeForUpdateStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_recipe_or_404`, locked so concurrent updates don't lose changes.
pub fn recipe_for_update() -> RecipeForUpdateStmt {
    RecipeForUpdateStmt(
        "SELECT id, name, author, source, \"time\", servings, archived_at, tags, primary_image_id FROM core_recipe WHERE id = $1 AND team_id = $2 FOR UPDATE",
        None,
    )
}
impl RecipeForUpdateStmt {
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
    ) -> RecipeForUpdateQuery<'c, 'a, 's, C, RecipeForUpdate, 2> {
        RecipeForUpdateQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeForUpdateBorrowed, tokio_postgres::Error> {
                Ok(RecipeForUpdateBorrowed {
                    id: row.try_get(0)?,
                    name: row.try_get(1)?,
                    author: row.try_get(2)?,
                    source: row.try_get(3)?,
                    time: row.try_get(4)?,
                    servings: row.try_get(5)?,
                    archived_at: row.try_get(6)?,
                    tags: row.try_get(7)?,
                    primary_image_id: row.try_get(8)?,
                })
            },
            mapper: |it| RecipeForUpdate::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        RecipeForUpdateParams,
        RecipeForUpdateQuery<'c, 'a, 's, C, RecipeForUpdate, 2>,
        C,
    > for RecipeForUpdateStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeForUpdateParams,
    ) -> RecipeForUpdateQuery<'c, 'a, 's, C, RecipeForUpdate, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct TeamRecipeStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_recipe_or_404`, with what notes need to mark their primary image.
pub fn team_recipe() -> TeamRecipeStmt {
    TeamRecipeStmt(
        "SELECT id, primary_image_id FROM core_recipe WHERE id = $1 AND team_id = $2",
        None,
    )
}
impl TeamRecipeStmt {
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
    ) -> TeamRecipeQuery<'c, 'a, 's, C, TeamRecipe, 2> {
        TeamRecipeQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<TeamRecipe, tokio_postgres::Error> {
                Ok(TeamRecipe {
                    id: row.try_get(0)?,
                    primary_image_id: row.try_get(1)?,
                })
            },
            mapper: |it| TeamRecipe::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        TeamRecipeParams,
        TeamRecipeQuery<'c, 'a, 's, C, TeamRecipe, 2>,
        C,
    > for TeamRecipeStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a TeamRecipeParams,
    ) -> TeamRecipeQuery<'c, 'a, 's, C, TeamRecipe, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct UpdateRecipeStmt(&'static str, Option<tokio_postgres::Statement>);
/// `recipe.save()`, which writes every field.
pub fn update_recipe() -> UpdateRecipeStmt {
    UpdateRecipeStmt(
        "UPDATE core_recipe SET name = $1, author = $2, source = $3, \"time\" = $4, servings = $5, archived_at = $6, tags = $7, primary_image_id = $8, modified = now() WHERE id = $9",
        None,
    )
}
impl UpdateRecipeStmt {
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
        T4: crate::StringSql,
        T5: crate::StringSql,
        T6: crate::StringSql,
        T7: crate::ArraySql<Item = T6>,
    >(
        &'s self,
        client: &'c C,
        name: &'a T1,
        author: &'a Option<T2>,
        source: &'a Option<T3>,
        time: &'a Option<T4>,
        servings: &'a Option<T5>,
        archived_at: &'a Option<chrono::DateTime<chrono::Utc>>,
        tags: &'a Option<T7>,
        primary_image_id: &'a Option<i32>,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[
                    name,
                    author,
                    source,
                    time,
                    servings,
                    archived_at,
                    tags,
                    primary_image_id,
                    id,
                ],
            )
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
    T5: crate::StringSql,
    T6: crate::StringSql,
    T7: crate::ArraySql<Item = T6>,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateRecipeParams<T1, T2, T3, T4, T5, T6, T7>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateRecipeStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateRecipeParams<T1, T2, T3, T4, T5, T6, T7>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.name,
            &params.author,
            &params.source,
            &params.time,
            &params.servings,
            &params.archived_at,
            &params.tags,
            &params.primary_image_id,
            &params.id,
        ))
    }
}
pub struct RecipeUploadExistsStmt(&'static str, Option<tokio_postgres::Statement>);
/// `Upload.objects.filter(recipe=recipe, id=...)`
pub fn recipe_upload_exists() -> RecipeUploadExistsStmt {
    RecipeUploadExistsStmt(
        "SELECT EXISTS (SELECT 1 FROM core_upload WHERE id = $1 AND recipe_id = $2)",
        None,
    )
}
impl RecipeUploadExistsStmt {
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
        recipe_id: &'a i32,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        BoolQuery {
            client,
            params: [id, recipe_id],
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
        RecipeUploadExistsParams,
        BoolQuery<'c, 'a, 's, C, bool, 2>,
        C,
    > for RecipeUploadExistsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeUploadExistsParams,
    ) -> BoolQuery<'c, 'a, 's, C, bool, 2> {
        self.bind(client, &params.id, &params.recipe_id)
    }
}
pub struct InsertRecipeChangesStmt(&'static str, Option<tokio_postgres::Statement>);
/// `RecipeChange`s, one per element of the arrays.
pub fn insert_recipe_changes() -> InsertRecipeChangesStmt {
    InsertRecipeChangesStmt(
        "INSERT INTO core_recipechange (recipe_id, actor_id, before, after, change_type, created, modified) SELECT $1, $2, change.before, change.after, change.change_type, now(), now() FROM unnest($3::text[], $4::text[], $5::text[]) AS change(before, after, change_type)",
        None,
    )
}
impl InsertRecipeChangesStmt {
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
        T2: crate::ArraySql<Item = T1>,
        T3: crate::StringSql,
        T4: crate::ArraySql<Item = T3>,
        T5: crate::StringSql,
        T6: crate::ArraySql<Item = T5>,
    >(
        &'s self,
        client: &'c C,
        recipe_id: &'a i32,
        actor_id: &'a i32,
        befores: &'a T2,
        afters: &'a T4,
        change_types: &'a T6,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[recipe_id, actor_id, befores, afters, change_types],
            )
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
    T5: crate::StringSql,
    T6: crate::ArraySql<Item = T5>,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertRecipeChangesParams<T1, T2, T3, T4, T5, T6>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertRecipeChangesStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertRecipeChangesParams<T1, T2, T3, T4, T5, T6>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.recipe_id,
            &params.actor_id,
            &params.befores,
            &params.afters,
            &params.change_types,
        ))
    }
}
pub struct InsertTimelineEventStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_timeline_event() -> InsertTimelineEventStmt {
    InsertTimelineEventStmt(
        "INSERT INTO timeline_event (action, created_by_id, recipe_id, upload_id, created, modified) VALUES ($1, $2, $3, $4, now(), now())",
        None,
    )
}
impl InsertTimelineEventStmt {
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
        action: &'a T1,
        created_by_id: &'a i32,
        recipe_id: &'a i32,
        upload_id: &'a Option<i32>,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[action, created_by_id, recipe_id, upload_id])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertTimelineEventParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertTimelineEventStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertTimelineEventParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.action,
            &params.created_by_id,
            &params.recipe_id,
            &params.upload_id,
        ))
    }
}
pub struct AddFavoriteStmt(&'static str, Option<tokio_postgres::Statement>);
/// `RecipeFavorite.objects.get_or_create`
pub fn add_favorite() -> AddFavoriteStmt {
    AddFavoriteStmt(
        "INSERT INTO recipe_favorite (recipe_id, user_id, created, modified) VALUES ($1, $2, now(), now()) ON CONFLICT ON CONSTRAINT recipe_user_uniq DO NOTHING",
        None,
    )
}
impl AddFavoriteStmt {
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
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[recipe_id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        AddFavoriteParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for AddFavoriteStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a AddFavoriteParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_id, &params.user_id))
    }
}
pub struct RemoveFavoriteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn remove_favorite() -> RemoveFavoriteStmt {
    RemoveFavoriteStmt(
        "DELETE FROM recipe_favorite WHERE recipe_id = $1 AND user_id = $2",
        None,
    )
}
impl RemoveFavoriteStmt {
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
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[recipe_id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        RemoveFavoriteParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for RemoveFavoriteStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a RemoveFavoriteParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_id, &params.user_id))
    }
}
pub struct DeleteRecipesStmt(&'static str, Option<tokio_postgres::Statement>);
/// `recipe.delete()` for each of the team's recipes in `ids`. The foreign keys don't cascade in the database, so
/// this does what Django's collector does: delete the rows that cascade and
/// null the ones that are `SET_NULL`. They're deferred, so order doesn't
/// matter. Returns the ids deleted, leaving out recipes not on the team.
pub fn delete_recipes() -> DeleteRecipesStmt {
    DeleteRecipesStmt(
        "WITH recipe AS ( SELECT id FROM core_recipe WHERE id = ANY($1) AND team_id = $2 ), notes AS ( SELECT n.id FROM core_note n JOIN recipe ON recipe.id = n.recipe_id ), versions AS ( SELECT h.id FROM recipe_historical h JOIN recipe ON recipe.id = h.recipe_id ), schedules AS ( SELECT s.id FROM core_scheduledrecipe s JOIN recipe ON recipe.id = s.recipe_id ), checks AS ( DELETE FROM recipe_cook_checklist_check c WHERE c.recipe_id IN (SELECT id FROM recipe) OR c.ingredient_id IN ( SELECT i.id FROM core_ingredient i JOIN recipe ON recipe.id = i.recipe_id ) ), ingredients AS ( DELETE FROM core_ingredient WHERE recipe_id IN (SELECT id FROM recipe) ), steps AS ( DELETE FROM core_step WHERE recipe_id IN (SELECT id FROM recipe) ), sections AS ( DELETE FROM core_section WHERE recipe_id IN (SELECT id FROM recipe) ), reactions AS ( DELETE FROM core_reaction WHERE note_id IN (SELECT id FROM notes) ), note_versions AS ( DELETE FROM note_historical WHERE note_id IN (SELECT id FROM notes) ), deleted_notes AS ( DELETE FROM core_note WHERE id IN (SELECT id FROM notes) ), ingredient_versions AS ( DELETE FROM ingredient_historical WHERE recipe_historical_id IN (SELECT id FROM versions) ), section_versions AS ( DELETE FROM section_historical WHERE recipe_historical_id IN (SELECT id FROM versions) ), step_versions AS ( DELETE FROM step_historical WHERE recipe_historical_id IN (SELECT id FROM versions) ), recipe_versions AS ( DELETE FROM recipe_historical WHERE id IN (SELECT id FROM versions) ), schedule_events AS ( DELETE FROM schedule_event WHERE scheduled_recipe_id IN (SELECT id FROM schedules) ), scheduled_recipes AS ( DELETE FROM core_scheduledrecipe WHERE id IN (SELECT id FROM schedules) ), timeline_events AS ( DELETE FROM timeline_event WHERE recipe_id IN (SELECT id FROM recipe) ), views AS ( DELETE FROM recipe_view WHERE recipe_id IN (SELECT id FROM recipe) ), changes AS ( UPDATE core_recipechange SET recipe_id = NULL WHERE recipe_id IN (SELECT id FROM recipe) ), favorites AS ( UPDATE recipe_favorite SET recipe_id = NULL WHERE recipe_id IN (SELECT id FROM recipe) ), uploads AS ( UPDATE core_upload SET recipe_id = CASE WHEN recipe_id IN (SELECT id FROM recipe) THEN NULL ELSE recipe_id END, note_id = CASE WHEN note_id IN (SELECT id FROM notes) THEN NULL ELSE note_id END WHERE recipe_id IN (SELECT id FROM recipe) OR note_id IN (SELECT id FROM notes) ) DELETE FROM core_recipe WHERE id IN (SELECT id FROM recipe) RETURNING id",
        None,
    )
}
impl DeleteRecipesStmt {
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
        ids: &'a T1,
        team_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        I32Query {
            client,
            params: [ids, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        DeleteRecipesParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for DeleteRecipesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeleteRecipesParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.ids, &params.team_id)
    }
}
pub struct RecordRecipeViewStmt(&'static str, Option<tokio_postgres::Statement>);
/// Counts a view at most once an hour.
pub fn record_recipe_view() -> RecordRecipeViewStmt {
    RecordRecipeViewStmt(
        "INSERT INTO recipe_view (recipe_id, user_id, last_visited_at, count, created, modified) VALUES ($1, $2, now(), 1, now(), now()) ON CONFLICT ON CONSTRAINT one_user_view_row_per_recipe DO UPDATE SET last_visited_at = CASE WHEN recipe_view.last_visited_at < now() - '1 hour'::interval THEN now() ELSE recipe_view.last_visited_at END, count = CASE WHEN recipe_view.last_visited_at < now() - '1 hour'::interval THEN recipe_view.count + 1 ELSE recipe_view.count END",
        None,
    )
}
impl RecordRecipeViewStmt {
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
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[recipe_id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        RecordRecipeViewParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for RecordRecipeViewStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a RecordRecipeViewParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_id, &params.user_id))
    }
}
pub struct RecipeIdBySourceStmt(&'static str, Option<tokio_postgres::Statement>);
/// The recipe that was already imported from this URL.
pub fn recipe_id_by_source() -> RecipeIdBySourceStmt {
    RecipeIdBySourceStmt(
        "SELECT id FROM core_recipe WHERE team_id = $1 AND source = $2 ORDER BY id LIMIT 1",
        None,
    )
}
impl RecipeIdBySourceStmt {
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
        source: &'a T1,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        I32Query {
            client,
            params: [team_id, source],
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
        RecipeIdBySourceParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 2>,
        C,
    > for RecipeIdBySourceStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeIdBySourceParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 2> {
        self.bind(client, &params.team_id, &params.source)
    }
}
pub struct InsertRecipeStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_recipe() -> InsertRecipeStmt {
    InsertRecipeStmt(
        "INSERT INTO core_recipe (team_id, name, author, source, \"time\", servings, scrape_id, created, modified) VALUES ($1, $2, $3, $4, $5, $6, $7, now(), now()) RETURNING id",
        None,
    )
}
impl InsertRecipeStmt {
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
        T4: crate::StringSql,
        T5: crate::StringSql,
    >(
        &'s self,
        client: &'c C,
        team_id: &'a i32,
        name: &'a T1,
        author: &'a Option<T2>,
        source: &'a Option<T3>,
        time: &'a Option<T4>,
        servings: &'a Option<T5>,
        scrape_id: &'a Option<i32>,
    ) -> I32Query<'c, 'a, 's, C, i32, 7> {
        I32Query {
            client,
            params: [team_id, name, author, source, time, servings, scrape_id],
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
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
    T5: crate::StringSql,
>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertRecipeParams<T1, T2, T3, T4, T5>,
        I32Query<'c, 'a, 's, C, i32, 7>,
        C,
    > for InsertRecipeStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertRecipeParams<T1, T2, T3, T4, T5>,
    ) -> I32Query<'c, 'a, 's, C, i32, 7> {
        self.bind(
            client,
            &params.team_id,
            &params.name,
            &params.author,
            &params.source,
            &params.time,
            &params.servings,
            &params.scrape_id,
        )
    }
}
pub struct InsertScrapeStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_scrape() -> InsertScrapeStmt {
    InsertScrapeStmt(
        "INSERT INTO scrape (html, url, duration_sec, parsed, created, modified) VALUES ($1, $2, $3, $4::text::jsonb, now(), now()) RETURNING id",
        None,
    )
}
impl InsertScrapeStmt {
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
        html: &'a T1,
        url: &'a T2,
        duration_sec: &'a i32,
        parsed: &'a T3,
    ) -> I32Query<'c, 'a, 's, C, i32, 4> {
        I32Query {
            client,
            params: [html, url, duration_sec, parsed],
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
        InsertScrapeParams<T1, T2, T3>,
        I32Query<'c, 'a, 's, C, i32, 4>,
        C,
    > for InsertScrapeStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertScrapeParams<T1, T2, T3>,
    ) -> I32Query<'c, 'a, 's, C, i32, 4> {
        self.bind(
            client,
            &params.html,
            &params.url,
            &params.duration_sec,
            &params.parsed,
        )
    }
}
pub struct InsertPrimaryImageStmt(&'static str, Option<tokio_postgres::Statement>);
/// An image that's already been uploaded, as the recipe's primary image.
pub fn insert_primary_image() -> InsertPrimaryImageStmt {
    InsertPrimaryImageStmt(
        "WITH upload AS ( INSERT INTO core_upload (scraped_by_id, bucket, key, recipe_id, content_type, completed, created, modified) VALUES ($1, $2, $3, $4, $5, true, now(), now()) RETURNING id ) UPDATE core_recipe SET primary_image_id = upload.id FROM upload WHERE core_recipe.id = $4",
        None,
    )
}
impl InsertPrimaryImageStmt {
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
        scraped_by_id: &'a i32,
        bucket: &'a T1,
        key: &'a T2,
        recipe_id: &'a i32,
        content_type: &'a T3,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[scraped_by_id, bucket, key, recipe_id, content_type],
            )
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
        InsertPrimaryImageParams<T1, T2, T3>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertPrimaryImageStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertPrimaryImageParams<T1, T2, T3>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.scraped_by_id,
            &params.bucket,
            &params.key,
            &params.recipe_id,
            &params.content_type,
        ))
    }
}
pub struct InsertIngredientsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_ingredients() -> InsertIngredientsStmt {
    InsertIngredientsStmt(
        "INSERT INTO core_ingredient (recipe_id, quantity, name, description, \"position\", optional, created, modified) SELECT $1, quantity, name, description, \"position\", optional, now(), now() FROM unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::bool[]) AS ingredient(quantity, name, description, \"position\", optional)",
        None,
    )
}
impl InsertIngredientsStmt {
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
        T2: crate::ArraySql<Item = T1>,
        T3: crate::StringSql,
        T4: crate::ArraySql<Item = T3>,
        T5: crate::StringSql,
        T6: crate::ArraySql<Item = T5>,
        T7: crate::StringSql,
        T8: crate::ArraySql<Item = T7>,
        T9: crate::ArraySql<Item = bool>,
    >(
        &'s self,
        client: &'c C,
        recipe_id: &'a i32,
        quantities: &'a T2,
        names: &'a T4,
        descriptions: &'a T6,
        positions: &'a T8,
        optionals: &'a T9,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[
                    recipe_id,
                    quantities,
                    names,
                    descriptions,
                    positions,
                    optionals,
                ],
            )
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
    T5: crate::StringSql,
    T6: crate::ArraySql<Item = T5>,
    T7: crate::StringSql,
    T8: crate::ArraySql<Item = T7>,
    T9: crate::ArraySql<Item = bool>,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertIngredientsParams<T1, T2, T3, T4, T5, T6, T7, T8, T9>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertIngredientsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertIngredientsParams<T1, T2, T3, T4, T5, T6, T7, T8, T9>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.recipe_id,
            &params.quantities,
            &params.names,
            &params.descriptions,
            &params.positions,
            &params.optionals,
        ))
    }
}
pub struct InsertSectionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_sections() -> InsertSectionsStmt {
    InsertSectionsStmt(
        "INSERT INTO core_section (recipe_id, title, \"position\", created, modified) SELECT $1, title, \"position\", now(), now() FROM unnest($2::text[], $3::text[]) AS section(title, \"position\")",
        None,
    )
}
impl InsertSectionsStmt {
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
        T2: crate::ArraySql<Item = T1>,
        T3: crate::StringSql,
        T4: crate::ArraySql<Item = T3>,
    >(
        &'s self,
        client: &'c C,
        recipe_id: &'a i32,
        titles: &'a T2,
        positions: &'a T4,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[recipe_id, titles, positions])
            .await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertSectionsParams<T1, T2, T3, T4>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertSectionsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertSectionsParams<T1, T2, T3, T4>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_id, &params.titles, &params.positions))
    }
}
pub struct InsertStepsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_steps() -> InsertStepsStmt {
    InsertStepsStmt(
        "INSERT INTO core_step (recipe_id, text, \"position\", created, modified) SELECT $1, text, \"position\", now(), now() FROM unnest($2::text[], $3::text[]) AS step(text, \"position\")",
        None,
    )
}
impl InsertStepsStmt {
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
        T2: crate::ArraySql<Item = T1>,
        T3: crate::StringSql,
        T4: crate::ArraySql<Item = T3>,
    >(
        &'s self,
        client: &'c C,
        recipe_id: &'a i32,
        texts: &'a T2,
        positions: &'a T4,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[recipe_id, texts, positions]).await
    }
}
impl<
    'a,
    C: GenericClient + Send + Sync,
    T1: crate::StringSql,
    T2: crate::ArraySql<Item = T1>,
    T3: crate::StringSql,
    T4: crate::ArraySql<Item = T3>,
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        InsertStepsParams<T1, T2, T3, T4>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for InsertStepsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a InsertStepsParams<T1, T2, T3, T4>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.recipe_id, &params.texts, &params.positions))
    }
}
