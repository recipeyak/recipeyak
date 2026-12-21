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
#[derive(Debug)]
pub struct RecipeVersionsParams<T1: crate::StringSql> {
    pub storage_url: T1,
    pub recipe_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct RecentlyViewedRecipesParams {
    pub user_id: i32,
    pub team_id: i32,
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
pub struct RecipeNote {
    pub id: i32,
    pub text: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<String>,
    pub created_by_email: String,
    pub created_by_profile_key: Option<String>,
}
pub struct RecipeNoteBorrowed<'a> {
    pub id: i32,
    pub text: &'a str,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: &'a str,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<RecipeNoteBorrowed<'a>> for RecipeNote {
    fn from(
        RecipeNoteBorrowed {
            id,
            text,
            created,
            modified,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: RecipeNoteBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            text: text.into(),
            created,
            modified,
            created_by_id,
            created_by_name: created_by_name.map(|v| v.into()),
            created_by_email: created_by_email.into(),
            created_by_profile_key: created_by_profile_key.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeNoteUpload {
    pub id: i32,
    pub note_id: i32,
    pub key: String,
    pub background_url: Option<String>,
    pub content_type: String,
}
pub struct RecipeNoteUploadBorrowed<'a> {
    pub id: i32,
    pub note_id: i32,
    pub key: &'a str,
    pub background_url: Option<&'a str>,
    pub content_type: &'a str,
}
impl<'a> From<RecipeNoteUploadBorrowed<'a>> for RecipeNoteUpload {
    fn from(
        RecipeNoteUploadBorrowed {
            id,
            note_id,
            key,
            background_url,
            content_type,
        }: RecipeNoteUploadBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            note_id,
            key: key.into(),
            background_url: background_url.map(|v| v.into()),
            content_type: content_type.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeNoteReaction {
    pub id: i32,
    pub emoji: String,
    pub note_id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<String>,
    pub created_by_email: String,
    pub created_by_profile_key: Option<String>,
}
pub struct RecipeNoteReactionBorrowed<'a> {
    pub id: i32,
    pub emoji: &'a str,
    pub note_id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: &'a str,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<RecipeNoteReactionBorrowed<'a>> for RecipeNoteReaction {
    fn from(
        RecipeNoteReactionBorrowed {
            id,
            emoji,
            note_id,
            created,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: RecipeNoteReactionBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            emoji: emoji.into(),
            note_id,
            created,
            created_by_id,
            created_by_name: created_by_name.map(|v| v.into()),
            created_by_email: created_by_email.into(),
            created_by_profile_key: created_by_profile_key.map(|v| v.into()),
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
pub struct RecentlyViewedRecipe {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<String>,
    pub image_background_url: Option<String>,
}
pub struct RecentlyViewedRecipeBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<&'a str>,
    pub image_background_url: Option<&'a str>,
}
impl<'a> From<RecentlyViewedRecipeBorrowed<'a>> for RecentlyViewedRecipe {
    fn from(
        RecentlyViewedRecipeBorrowed {
            id,
            name,
            author,
            archived_at,
            image_id,
            image_key,
            image_background_url,
        }: RecentlyViewedRecipeBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            archived_at,
            image_id,
            image_key: image_key.map(|v| v.into()),
            image_background_url: image_background_url.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecentlyCreatedRecipe {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<String>,
    pub image_background_url: Option<String>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<String>,
    pub created_by_email: Option<String>,
    pub created_by_profile_key: Option<String>,
}
pub struct RecentlyCreatedRecipeBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub author: Option<&'a str>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<&'a str>,
    pub image_background_url: Option<&'a str>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: Option<&'a str>,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<RecentlyCreatedRecipeBorrowed<'a>> for RecentlyCreatedRecipe {
    fn from(
        RecentlyCreatedRecipeBorrowed {
            id,
            name,
            author,
            archived_at,
            image_id,
            image_key,
            image_background_url,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: RecentlyCreatedRecipeBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            author: author.map(|v| v.into()),
            archived_at,
            image_id,
            image_key: image_key.map(|v| v.into()),
            image_background_url: image_background_url.map(|v| v.into()),
            created_by_id,
            created_by_name: created_by_name.map(|v| v.into()),
            created_by_email: created_by_email.map(|v| v.into()),
            created_by_profile_key: created_by_profile_key.map(|v| v.into()),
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
pub struct RecipeNoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeNoteBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeNoteBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeNoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeNoteBorrowed) -> R,
    ) -> RecipeNoteQuery<'c, 'a, 's, C, R, N> {
        RecipeNoteQuery {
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
pub struct RecipeNoteUploadQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeNoteUploadBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeNoteUploadBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeNoteUploadQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeNoteUploadBorrowed) -> R,
    ) -> RecipeNoteUploadQuery<'c, 'a, 's, C, R, N> {
        RecipeNoteUploadQuery {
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
pub struct RecipeNoteReactionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<RecipeNoteReactionBorrowed, tokio_postgres::Error>,
    mapper: fn(RecipeNoteReactionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeNoteReactionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeNoteReactionBorrowed) -> R,
    ) -> RecipeNoteReactionQuery<'c, 'a, 's, C, R, N> {
        RecipeNoteReactionQuery {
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
pub struct RecentlyViewedRecipeQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<RecentlyViewedRecipeBorrowed, tokio_postgres::Error>,
    mapper: fn(RecentlyViewedRecipeBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecentlyViewedRecipeQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecentlyViewedRecipeBorrowed) -> R,
    ) -> RecentlyViewedRecipeQuery<'c, 'a, 's, C, R, N> {
        RecentlyViewedRecipeQuery {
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
pub struct RecentlyCreatedRecipeQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<RecentlyCreatedRecipeBorrowed, tokio_postgres::Error>,
    mapper: fn(RecentlyCreatedRecipeBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecentlyCreatedRecipeQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecentlyCreatedRecipeBorrowed) -> R,
    ) -> RecentlyCreatedRecipeQuery<'c, 'a, 's, C, R, N> {
        RecentlyCreatedRecipeQuery {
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
pub struct RecipeNotesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["-created"]`.
pub fn recipe_notes() -> RecipeNotesStmt {
    RecipeNotesStmt(
        "SELECT n.id, n.text, n.created, n.modified, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_note n JOIN core_myuser u ON u.id = n.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE n.recipe_id = $1 ORDER BY n.created DESC",
        None,
    )
}
impl RecipeNotesStmt {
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
    ) -> RecipeNoteQuery<'c, 'a, 's, C, RecipeNote, 1> {
        RecipeNoteQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeNoteBorrowed, tokio_postgres::Error> {
                    Ok(RecipeNoteBorrowed {
                        id: row.try_get(0)?,
                        text: row.try_get(1)?,
                        created: row.try_get(2)?,
                        modified: row.try_get(3)?,
                        created_by_id: row.try_get(4)?,
                        created_by_name: row.try_get(5)?,
                        created_by_email: row.try_get(6)?,
                        created_by_profile_key: row.try_get(7)?,
                    })
                },
            mapper: |it| RecipeNote::from(it),
        }
    }
}
pub struct RecipeNoteUploadsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Uploads have no default ordering, so this uses the id to be stable.
pub fn recipe_note_uploads() -> RecipeNoteUploadsStmt {
    RecipeNoteUploadsStmt(
        "SELECT up.id, up.note_id, up.key, up.background_url, up.content_type FROM core_upload up JOIN core_note n ON n.id = up.note_id WHERE n.recipe_id = $1 ORDER BY up.id",
        None,
    )
}
impl RecipeNoteUploadsStmt {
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
    ) -> RecipeNoteUploadQuery<'c, 'a, 's, C, RecipeNoteUpload, 1> {
        RecipeNoteUploadQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeNoteUploadBorrowed, tokio_postgres::Error> {
                Ok(RecipeNoteUploadBorrowed {
                    id: row.try_get(0)?,
                    note_id: row.try_get(1)?,
                    key: row.try_get(2)?,
                    background_url: row.try_get(3)?,
                    content_type: row.try_get(4)?,
                })
            },
            mapper: |it| RecipeNoteUpload::from(it),
        }
    }
}
pub struct RecipeNoteReactionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The model's `ordering = ["-created"]`.
pub fn recipe_note_reactions() -> RecipeNoteReactionsStmt {
    RecipeNoteReactionsStmt(
        "SELECT re.id, re.emoji, re.note_id, re.created, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_reaction re JOIN core_note n ON n.id = re.note_id JOIN core_myuser u ON u.id = re.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE n.recipe_id = $1 ORDER BY re.created DESC",
        None,
    )
}
impl RecipeNoteReactionsStmt {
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
    ) -> RecipeNoteReactionQuery<'c, 'a, 's, C, RecipeNoteReaction, 1> {
        RecipeNoteReactionQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecipeNoteReactionBorrowed, tokio_postgres::Error> {
                Ok(RecipeNoteReactionBorrowed {
                    id: row.try_get(0)?,
                    emoji: row.try_get(1)?,
                    note_id: row.try_get(2)?,
                    created: row.try_get(3)?,
                    created_by_id: row.try_get(4)?,
                    created_by_name: row.try_get(5)?,
                    created_by_email: row.try_get(6)?,
                    created_by_profile_key: row.try_get(7)?,
                })
            },
            mapper: |it| RecipeNoteReaction::from(it),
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
pub struct RecipeVersionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Ported from `serializers.recipe._get_versions`, which builds each version
/// as JSON. `:storage_url` replaces its hardcoded images-cdn.recipeyak.com/.
pub fn recipe_versions() -> RecipeVersionsStmt {
    RecipeVersionsStmt(
        "SELECT json_object( 'id': recipe_historical.id, 'created_at': recipe_historical.created, 'actor': ( SELECT json_object( 'id': id, 'name': coalesce(name, email), 'avatar_url': coalesce( ( SELECT $1 || key FROM core_upload WHERE core_myuser.profile_upload_id = core_upload.id ), '/avatar/' || md5(core_myuser.email) || '?d=identicon&r=g' ) ) FROM core_myuser WHERE core_myuser.id = recipe_historical.actor_id ), 'name': recipe_historical.name, 'author': recipe_historical.author, 'source': recipe_historical.source, 'time': recipe_historical.time, 'servings': recipe_historical.servings, 'archived_at': recipe_historical.archived_at, 'tags': recipe_historical.tags, 'primary_image': ( SELECT json_object( 'id': core_upload.id, 'url': $1 || key, 'backgroundUrl': background_url ) FROM core_upload WHERE core_upload.id = recipe_historical.primary_image_id ), 'ingredients': ( SELECT coalesce(json_agg(ingredient), '[]'::json) FROM ( SELECT ingredient FROM ( SELECT json_object( 'id': ingredient_id, 'type': 'ingredient', 'description': description, 'quantity': quantity, 'name': name, 'position': position, 'optional': optional ) AS ingredient FROM ingredient_historical WHERE ingredient_historical.recipe_historical_id = recipe_historical.id UNION ALL ( SELECT json_object( 'id': section_id, 'type': 'section', 'title': title, 'position': position ) AS ingredient FROM section_historical WHERE section_historical.recipe_historical_id = recipe_historical.id ) ) all_ingredients ORDER BY (ingredient->'position')::text ASC ) sub ), 'steps': ( SELECT coalesce(json_agg(step), '[]'::json) FROM ( SELECT json_object( 'id': step_id, 'text': text, 'position': position ) AS step FROM step_historical WHERE step_historical.recipe_historical_id = recipe_historical.id ORDER BY position ASC ) sub ) )::text AS version FROM recipe_historical WHERE recipe_historical.recipe_id = $2 ORDER BY recipe_historical.created DESC",
        None,
    )
}
impl RecipeVersionsStmt {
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
        storage_url: &'a T1,
        recipe_id: &'a i32,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        StringQuery {
            client,
            params: [storage_url, recipe_id],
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
        RecipeVersionsParams<T1>,
        StringQuery<'c, 'a, 's, C, String, 2>,
        C,
    > for RecipeVersionsStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipeVersionsParams<T1>,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        self.bind(client, &params.storage_url, &params.recipe_id)
    }
}
pub struct RecentlyViewedRecipesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The user's 6 most recently viewed recipes in the team.
pub fn recently_viewed_recipes() -> RecentlyViewedRecipesStmt {
    RecentlyViewedRecipesStmt(
        "SELECT r.id, r.name, r.author, r.archived_at, image.id AS image_id, image.key AS image_key, image.background_url AS image_background_url FROM recipe_view rv JOIN core_recipe r ON r.id = rv.recipe_id LEFT JOIN core_upload image ON image.id = r.primary_image_id WHERE rv.user_id = $1 AND r.team_id = $2 ORDER BY rv.last_visited_at DESC LIMIT 6",
        None,
    )
}
impl RecentlyViewedRecipesStmt {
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
        team_id: &'a i32,
    ) -> RecentlyViewedRecipeQuery<'c, 'a, 's, C, RecentlyViewedRecipe, 2> {
        RecentlyViewedRecipeQuery {
            client,
            params: [user_id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecentlyViewedRecipeBorrowed, tokio_postgres::Error> {
                Ok(RecentlyViewedRecipeBorrowed {
                    id: row.try_get(0)?,
                    name: row.try_get(1)?,
                    author: row.try_get(2)?,
                    archived_at: row.try_get(3)?,
                    image_id: row.try_get(4)?,
                    image_key: row.try_get(5)?,
                    image_background_url: row.try_get(6)?,
                })
            },
            mapper: |it| RecentlyViewedRecipe::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        RecentlyViewedRecipesParams,
        RecentlyViewedRecipeQuery<'c, 'a, 's, C, RecentlyViewedRecipe, 2>,
        C,
    > for RecentlyViewedRecipesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecentlyViewedRecipesParams,
    ) -> RecentlyViewedRecipeQuery<'c, 'a, 's, C, RecentlyViewedRecipe, 2> {
        self.bind(client, &params.user_id, &params.team_id)
    }
}
pub struct RecentlyCreatedRecipesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The team's 6 newest recipes, with who created them from their `created`
/// timeline event. Django errors if there's more than one; this takes the
/// first.
pub fn recently_created_recipes() -> RecentlyCreatedRecipesStmt {
    RecentlyCreatedRecipesStmt(
        "SELECT r.id, r.name, r.author, r.archived_at, image.id AS image_id, image.key AS image_key, image.background_url AS image_background_url, creator.id AS created_by_id, creator.name AS created_by_name, creator.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_recipe r LEFT JOIN core_upload image ON image.id = r.primary_image_id LEFT JOIN LATERAL ( SELECT u.* FROM timeline_event e JOIN core_myuser u ON u.id = e.created_by_id WHERE e.recipe_id = r.id AND e.action = 'created' ORDER BY e.created LIMIT 1 ) creator ON true LEFT JOIN core_upload profile ON profile.id = creator.profile_upload_id WHERE r.team_id = $1 ORDER BY r.created DESC LIMIT 6",
        None,
    )
}
impl RecentlyCreatedRecipesStmt {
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
    ) -> RecentlyCreatedRecipeQuery<'c, 'a, 's, C, RecentlyCreatedRecipe, 1> {
        RecentlyCreatedRecipeQuery {
            client,
            params: [team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<RecentlyCreatedRecipeBorrowed, tokio_postgres::Error> {
                Ok(RecentlyCreatedRecipeBorrowed {
                    id: row.try_get(0)?,
                    name: row.try_get(1)?,
                    author: row.try_get(2)?,
                    archived_at: row.try_get(3)?,
                    image_id: row.try_get(4)?,
                    image_key: row.try_get(5)?,
                    image_background_url: row.try_get(6)?,
                    created_by_id: row.try_get(7)?,
                    created_by_name: row.try_get(8)?,
                    created_by_email: row.try_get(9)?,
                    created_by_profile_key: row.try_get(10)?,
                })
            },
            mapper: |it| RecentlyCreatedRecipe::from(it),
        }
    }
}
