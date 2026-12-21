// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertSectionParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub recipe_id: i32,
    pub title: T1,
    pub position: T2,
}
#[derive(Debug)]
pub struct UpdateSectionParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub title: T1,
    pub position: T2,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub id: i32,
    pub recipe_id: i32,
    pub title: String,
    pub position: String,
}
pub struct SectionBorrowed<'a> {
    pub id: i32,
    pub recipe_id: i32,
    pub title: &'a str,
    pub position: &'a str,
}
impl<'a> From<SectionBorrowed<'a>> for Section {
    fn from(
        SectionBorrowed {
            id,
            recipe_id,
            title,
            position,
        }: SectionBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            recipe_id,
            title: title.into(),
            position: position.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SectionWithTeam {
    pub id: i32,
    pub recipe_id: i32,
    pub title: String,
    pub position: String,
    pub team_id: Option<i32>,
}
pub struct SectionWithTeamBorrowed<'a> {
    pub id: i32,
    pub recipe_id: i32,
    pub title: &'a str,
    pub position: &'a str,
    pub team_id: Option<i32>,
}
impl<'a> From<SectionWithTeamBorrowed<'a>> for SectionWithTeam {
    fn from(
        SectionWithTeamBorrowed {
            id,
            recipe_id,
            title,
            position,
            team_id,
        }: SectionWithTeamBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            recipe_id,
            title: title.into(),
            position: position.into(),
            team_id,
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
pub struct OptionStringQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<Option<&str>, tokio_postgres::Error>,
    mapper: fn(Option<&str>) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> OptionStringQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(Option<&str>) -> R) -> OptionStringQuery<'c, 'a, 's, C, R, N> {
        OptionStringQuery {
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
pub struct SectionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SectionBorrowed, tokio_postgres::Error>,
    mapper: fn(SectionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SectionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(SectionBorrowed) -> R) -> SectionQuery<'c, 'a, 's, C, R, N> {
        SectionQuery {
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
pub struct SectionWithTeamQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SectionWithTeamBorrowed, tokio_postgres::Error>,
    mapper: fn(SectionWithTeamBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SectionWithTeamQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SectionWithTeamBorrowed) -> R,
    ) -> SectionWithTeamQuery<'c, 'a, 's, C, R, N> {
        SectionWithTeamQuery {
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
pub struct RecipeTeamStmt(&'static str, Option<tokio_postgres::Statement>);
/// The recipe's team, for `has_recipe_access`.
pub fn recipe_team() -> RecipeTeamStmt {
    RecipeTeamStmt("SELECT team_id FROM core_recipe WHERE id = $1", None)
}
impl RecipeTeamStmt {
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
    ) -> Optioni32Query<'c, 'a, 's, C, Option<i32>, 1> {
        Optioni32Query {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct LastSectionPositionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `recipe.section_set.last()`, by the model's `ordering = ["position"]`.
pub fn last_section_position() -> LastSectionPositionStmt {
    LastSectionPositionStmt(
        "SELECT max(\"position\") AS \"position\" FROM core_section WHERE recipe_id = $1",
        None,
    )
}
impl LastSectionPositionStmt {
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
    ) -> OptionStringQuery<'c, 'a, 's, C, Option<String>, 1> {
        OptionStringQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.map(|v| v.into()),
        }
    }
}
pub struct LastIngredientPositionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `recipe.ingredient_set.last()`, by the model's `ordering = ["position"]`.
pub fn last_ingredient_position() -> LastIngredientPositionStmt {
    LastIngredientPositionStmt(
        "SELECT max(\"position\") AS \"position\" FROM core_ingredient WHERE recipe_id = $1",
        None,
    )
}
impl LastIngredientPositionStmt {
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
    ) -> OptionStringQuery<'c, 'a, 's, C, Option<String>, 1> {
        OptionStringQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.map(|v| v.into()),
        }
    }
}
pub struct InsertSectionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_section() -> InsertSectionStmt {
    InsertSectionStmt(
        "INSERT INTO core_section (recipe_id, title, \"position\", created, modified) VALUES ($1, $2, $3, now(), now()) RETURNING id, recipe_id, title, \"position\"",
        None,
    )
}
impl InsertSectionStmt {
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
        title: &'a T1,
        position: &'a T2,
    ) -> SectionQuery<'c, 'a, 's, C, Section, 3> {
        SectionQuery {
            client,
            params: [recipe_id, title, position],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SectionBorrowed, tokio_postgres::Error> {
                    Ok(SectionBorrowed {
                        id: row.try_get(0)?,
                        recipe_id: row.try_get(1)?,
                        title: row.try_get(2)?,
                        position: row.try_get(3)?,
                    })
                },
            mapper: |it| Section::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertSectionParams<T1, T2>,
        SectionQuery<'c, 'a, 's, C, Section, 3>,
        C,
    > for InsertSectionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertSectionParams<T1, T2>,
    ) -> SectionQuery<'c, 'a, 's, C, Section, 3> {
        self.bind(client, &params.recipe_id, &params.title, &params.position)
    }
}
pub struct SectionWithTeamStmt(&'static str, Option<tokio_postgres::Statement>);
/// `get_object_or_404(Section, pk=...)`, with its recipe's team for
/// `has_recipe_access`. Locked for the update.
pub fn section_with_team() -> SectionWithTeamStmt {
    SectionWithTeamStmt(
        "SELECT s.id, s.recipe_id, s.title, s.\"position\", r.team_id FROM core_section s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.id = $1 FOR UPDATE OF s",
        None,
    )
}
impl SectionWithTeamStmt {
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
    ) -> SectionWithTeamQuery<'c, 'a, 's, C, SectionWithTeam, 1> {
        SectionWithTeamQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SectionWithTeamBorrowed, tokio_postgres::Error> {
                Ok(SectionWithTeamBorrowed {
                    id: row.try_get(0)?,
                    recipe_id: row.try_get(1)?,
                    title: row.try_get(2)?,
                    position: row.try_get(3)?,
                    team_id: row.try_get(4)?,
                })
            },
            mapper: |it| SectionWithTeam::from(it),
        }
    }
}
pub struct UpdateSectionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_section() -> UpdateSectionStmt {
    UpdateSectionStmt(
        "UPDATE core_section SET title = $1, \"position\" = $2, modified = now() WHERE id = $3",
        None,
    )
}
impl UpdateSectionStmt {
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
        title: &'a T1,
        position: &'a T2,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[title, position, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateSectionParams<T1, T2>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateSectionStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateSectionParams<T1, T2>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.title, &params.position, &params.id))
    }
}
pub struct DeleteSectionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_section() -> DeleteSectionStmt {
    DeleteSectionStmt("DELETE FROM core_section WHERE id = $1", None)
}
impl DeleteSectionStmt {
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
