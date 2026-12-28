// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct RecentlyViewedRecipesParams {
    pub user_id: i32,
    pub team_id: i32,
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
