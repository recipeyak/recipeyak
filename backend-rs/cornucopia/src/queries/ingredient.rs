// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertIngredientParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
> {
    pub recipe_id: i32,
    pub quantity: T1,
    pub name: T2,
    pub description: T3,
    pub position: T4,
    pub optional: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct TeamIngredientParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Debug)]
pub struct UpdateIngredientParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
> {
    pub quantity: T1,
    pub name: T2,
    pub description: T3,
    pub position: T4,
    pub optional: bool,
    pub id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Ingredient {
    pub id: i32,
    pub recipe_id: i32,
    pub quantity: String,
    pub name: String,
    pub description: String,
    pub position: String,
    pub optional: bool,
}
pub struct IngredientBorrowed<'a> {
    pub id: i32,
    pub recipe_id: i32,
    pub quantity: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub position: &'a str,
    pub optional: bool,
}
impl<'a> From<IngredientBorrowed<'a>> for Ingredient {
    fn from(
        IngredientBorrowed {
            id,
            recipe_id,
            quantity,
            name,
            description,
            position,
            optional,
        }: IngredientBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            recipe_id,
            quantity: quantity.into(),
            name: name.into(),
            description: description.into(),
            position: position.into(),
            optional,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct IngredientQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<IngredientBorrowed, tokio_postgres::Error>,
    mapper: fn(IngredientBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IngredientQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(IngredientBorrowed) -> R,
    ) -> IngredientQuery<'c, 'a, 's, C, R, N> {
        IngredientQuery {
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
pub struct InsertIngredientStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_ingredient() -> InsertIngredientStmt {
    InsertIngredientStmt(
        "INSERT INTO core_ingredient (recipe_id, quantity, name, description, \"position\", optional, created, modified) VALUES ($1, $2, $3, $4, $5, $6, now(), now()) RETURNING id, recipe_id, quantity, name, description, \"position\", optional",
        None,
    )
}
impl InsertIngredientStmt {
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
    >(
        &'s self,
        client: &'c C,
        recipe_id: &'a i32,
        quantity: &'a T1,
        name: &'a T2,
        description: &'a T3,
        position: &'a T4,
        optional: &'a bool,
    ) -> IngredientQuery<'c, 'a, 's, C, Ingredient, 6> {
        IngredientQuery {
            client,
            params: [recipe_id, quantity, name, description, position, optional],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<IngredientBorrowed, tokio_postgres::Error> {
                    Ok(IngredientBorrowed {
                        id: row.try_get(0)?,
                        recipe_id: row.try_get(1)?,
                        quantity: row.try_get(2)?,
                        name: row.try_get(3)?,
                        description: row.try_get(4)?,
                        position: row.try_get(5)?,
                        optional: row.try_get(6)?,
                    })
                },
            mapper: |it| Ingredient::from(it),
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
>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertIngredientParams<T1, T2, T3, T4>,
        IngredientQuery<'c, 'a, 's, C, Ingredient, 6>,
        C,
    > for InsertIngredientStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertIngredientParams<T1, T2, T3, T4>,
    ) -> IngredientQuery<'c, 'a, 's, C, Ingredient, 6> {
        self.bind(
            client,
            &params.recipe_id,
            &params.quantity,
            &params.name,
            &params.description,
            &params.position,
            &params.optional,
        )
    }
}
pub struct TeamIngredientStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_ingredients(team=team).get(pk=...)`, locked for the update.
pub fn team_ingredient() -> TeamIngredientStmt {
    TeamIngredientStmt(
        "SELECT i.id, i.recipe_id, i.quantity, i.name, i.description, i.\"position\", i.optional FROM core_ingredient i JOIN core_recipe r ON r.id = i.recipe_id WHERE i.id = $1 AND r.team_id = $2 FOR UPDATE OF i",
        None,
    )
}
impl TeamIngredientStmt {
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
    ) -> IngredientQuery<'c, 'a, 's, C, Ingredient, 2> {
        IngredientQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<IngredientBorrowed, tokio_postgres::Error> {
                    Ok(IngredientBorrowed {
                        id: row.try_get(0)?,
                        recipe_id: row.try_get(1)?,
                        quantity: row.try_get(2)?,
                        name: row.try_get(3)?,
                        description: row.try_get(4)?,
                        position: row.try_get(5)?,
                        optional: row.try_get(6)?,
                    })
                },
            mapper: |it| Ingredient::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        TeamIngredientParams,
        IngredientQuery<'c, 'a, 's, C, Ingredient, 2>,
        C,
    > for TeamIngredientStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a TeamIngredientParams,
    ) -> IngredientQuery<'c, 'a, 's, C, Ingredient, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct UpdateIngredientStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_ingredient() -> UpdateIngredientStmt {
    UpdateIngredientStmt(
        "UPDATE core_ingredient SET quantity = $1, name = $2, description = $3, \"position\" = $4, optional = $5, modified = now() WHERE id = $6",
        None,
    )
}
impl UpdateIngredientStmt {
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
    >(
        &'s self,
        client: &'c C,
        quantity: &'a T1,
        name: &'a T2,
        description: &'a T3,
        position: &'a T4,
        optional: &'a bool,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(
                self.0,
                &[quantity, name, description, position, optional, id],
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
>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateIngredientParams<T1, T2, T3, T4>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateIngredientStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateIngredientParams<T1, T2, T3, T4>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(
            client,
            &params.quantity,
            &params.name,
            &params.description,
            &params.position,
            &params.optional,
            &params.id,
        ))
    }
}
pub struct DeleteIngredientStmt(&'static str, Option<tokio_postgres::Statement>);
/// Deletes its cook checklist checks too, which cascade in Django.
pub fn delete_ingredient() -> DeleteIngredientStmt {
    DeleteIngredientStmt(
        "WITH checks AS ( DELETE FROM recipe_cook_checklist_check WHERE ingredient_id = $1 ) DELETE FROM core_ingredient WHERE id = $1",
        None,
    )
}
impl DeleteIngredientStmt {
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
