// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct RecipesToIndexParams<T1: crate::ArraySql<Item = i32>> {
    pub recipe_ids: T1,
    pub all: bool,
}
#[derive(Debug)]
pub struct SetUploadPlaceholderParams<T1: crate::StringSql> {
    pub background_url: T1,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct RecipeIndexQueue {
    pub id: i32,
    pub recipe_id: i32,
    pub deleted: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UploadsWithoutPlaceholder {
    pub id: i32,
    pub key: String,
}
pub struct UploadsWithoutPlaceholderBorrowed<'a> {
    pub id: i32,
    pub key: &'a str,
}
impl<'a> From<UploadsWithoutPlaceholderBorrowed<'a>> for UploadsWithoutPlaceholder {
    fn from(
        UploadsWithoutPlaceholderBorrowed { id, key }: UploadsWithoutPlaceholderBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            key: key.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct RecipeIndexQueueQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<RecipeIndexQueue, tokio_postgres::Error>,
    mapper: fn(RecipeIndexQueue) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RecipeIndexQueueQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(RecipeIndexQueue) -> R,
    ) -> RecipeIndexQueueQuery<'c, 'a, 's, C, R, N> {
        RecipeIndexQueueQuery {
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
pub struct UploadsWithoutPlaceholderQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(
        &tokio_postgres::Row,
    ) -> Result<UploadsWithoutPlaceholderBorrowed, tokio_postgres::Error>,
    mapper: fn(UploadsWithoutPlaceholderBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UploadsWithoutPlaceholderQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UploadsWithoutPlaceholderBorrowed) -> R,
    ) -> UploadsWithoutPlaceholderQuery<'c, 'a, 's, C, R, N> {
        UploadsWithoutPlaceholderQuery {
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
pub struct DeleteOldCookChecklistsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Checklists nobody has touched for a day, 10 recipes at a time.
pub fn delete_old_cook_checklists() -> DeleteOldCookChecklistsStmt {
    DeleteOldCookChecklistsStmt(
        "DELETE FROM recipe_cook_checklist_check WHERE recipe_id IN ( SELECT recipe_id FROM recipe_cook_checklist_check GROUP BY recipe_id HAVING max(modified) < now() - '24 hours'::interval LIMIT 10 )",
        None,
    )
}
impl DeleteOldCookChecklistsStmt {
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
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[]).await
    }
}
pub struct RecipeIndexQueueStmt(&'static str, Option<tokio_postgres::Statement>);
/// Recipes that changed since they were last sent to Algolia. Triggers add them.
pub fn recipe_index_queue() -> RecipeIndexQueueStmt {
    RecipeIndexQueueStmt(
        "SELECT id, recipe_id, deleted FROM recipe_index_queue",
        None,
    )
}
impl RecipeIndexQueueStmt {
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
    ) -> RecipeIndexQueueQuery<'c, 'a, 's, C, RecipeIndexQueue, 0> {
        RecipeIndexQueueQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<RecipeIndexQueue, tokio_postgres::Error> {
                    Ok(RecipeIndexQueue {
                        id: row.try_get(0)?,
                        recipe_id: row.try_get(1)?,
                        deleted: row.try_get(2)?,
                    })
                },
            mapper: |it| RecipeIndexQueue::from(it),
        }
    }
}
pub struct DeleteFromRecipeIndexQueueStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_from_recipe_index_queue() -> DeleteFromRecipeIndexQueueStmt {
    DeleteFromRecipeIndexQueueStmt("DELETE FROM recipe_index_queue WHERE id = ANY($1)", None)
}
impl DeleteFromRecipeIndexQueueStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>(
        &'s self,
        client: &'c C,
        ids: &'a T1,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[ids]).await
    }
}
pub struct RecipesToIndexStmt(&'static str, Option<tokio_postgres::Statement>);
/// Algolia's copy of the recipes, as JSON.
pub fn recipes_to_index() -> RecipesToIndexStmt {
    RecipesToIndexStmt(
        "SELECT json_object( 'objectID': id, 'id': id, 'name': name, 'author': author, 'source': source, 'time': time, 'servings': servings, 'archived': archived_at is distinct from null, 'archived_at': archived_at, 'tags': tags, 'team_id': team_id, 'primary_image': ( select json_object( 'url': 'https://images-cdn.recipeyak.com/' || \"key\" , 'background_url': \"background_url\", 'created_by_id': \"created_by_id\" ) from core_upload where core_upload.id = core_recipe.primary_image_id ), 'archived_by_id': ( select created_by_id from ( select distinct on (recipe_id) recipe_id, action, created_by_id from timeline_event where action in ('archived', 'unarchived') order by recipe_id, created desc ) sub where action = 'archived' and created_by_id is not null and recipe_id = core_recipe.id ), 'favorite_by_user_id': ( select json_agg(distinct user_id) from recipe_favorite where recipe_id = core_recipe.id ), 'created_by_id': ( select created_by_id from timeline_event where recipe_id = core_recipe.id and action = 'created' limit 1 ), 'scheduled_by_id': ( select json_agg(distinct created_by_id) from core_scheduledrecipe where recipe_id = core_recipe.id and created_by_id is not null ), 'scheduled_count': ( SELECT count(*) FROM core_scheduledrecipe WHERE core_scheduledrecipe.recipe_id = core_recipe.id and core_scheduledrecipe.on > (now() - '1.5 years'::interval) and core_scheduledrecipe.on < now() ), 'scheduled_count_all_time': ( SELECT count(*) FROM core_scheduledrecipe WHERE core_scheduledrecipe.recipe_id = core_recipe.id ), 'ingredients': ( SELECT json_agg(ingredient) FROM ( SELECT json_object( 'id': id, 'description': \"description\", 'quantity_name': \"quantity\" || ' ' || \"name\", 'quantity_name_description': \"quantity\" || ' ' || \"name\" || ', ' || \"description\", 'recipe_id': \"recipe_id\", 'quantity': \"quantity\", 'name': \"name\", 'optional': \"optional\" ) AS ingredient FROM core_ingredient WHERE recipe_id = core_recipe.id ORDER BY position ASC ) sub ) )::text AS recipe FROM core_recipe WHERE team_id IS NOT NULL and (core_recipe.id = ANY($1) or $2)",
        None,
    )
}
impl RecipesToIndexStmt {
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
        all: &'a bool,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        StringQuery {
            client,
            params: [recipe_ids, all],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.into(),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::ArraySql<Item = i32>>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        RecipesToIndexParams<T1>,
        StringQuery<'c, 'a, 's, C, String, 2>,
        C,
    > for RecipesToIndexStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a RecipesToIndexParams<T1>,
    ) -> StringQuery<'c, 'a, 's, C, String, 2> {
        self.bind(client, &params.recipe_ids, &params.all)
    }
}
pub struct UploadsWithoutPlaceholderStmt(&'static str, Option<tokio_postgres::Statement>);
/// Newest first, so ones that keep failing can't hold up the rest.
pub fn uploads_without_placeholder() -> UploadsWithoutPlaceholderStmt {
    UploadsWithoutPlaceholderStmt(
        "SELECT id, key FROM core_upload WHERE completed AND background_url IS NULL AND (note_id IS NOT NULL OR recipe_id IS NOT NULL) AND content_type LIKE 'image/%' ORDER BY id DESC LIMIT 50",
        None,
    )
}
impl UploadsWithoutPlaceholderStmt {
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
    ) -> UploadsWithoutPlaceholderQuery<'c, 'a, 's, C, UploadsWithoutPlaceholder, 0> {
        UploadsWithoutPlaceholderQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<UploadsWithoutPlaceholderBorrowed, tokio_postgres::Error> {
                Ok(UploadsWithoutPlaceholderBorrowed {
                    id: row.try_get(0)?,
                    key: row.try_get(1)?,
                })
            },
            mapper: |it| UploadsWithoutPlaceholder::from(it),
        }
    }
}
pub struct SetUploadPlaceholderStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn set_upload_placeholder() -> SetUploadPlaceholderStmt {
    SetUploadPlaceholderStmt(
        "UPDATE core_upload SET background_url = $1 WHERE id = $2 AND background_url IS NULL",
        None,
    )
}
impl SetUploadPlaceholderStmt {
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
        background_url: &'a T1,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[background_url, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        SetUploadPlaceholderParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for SetUploadPlaceholderStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a SetUploadPlaceholderParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.background_url, &params.id))
    }
}
