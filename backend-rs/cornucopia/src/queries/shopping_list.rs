// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct ShoppingListRecipesParams {
    pub team_id: i32,
    pub calendar_id: i32,
    pub start: chrono::NaiveDate,
    pub end: chrono::NaiveDate,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ShoppingListRecipes {
    pub id: i32,
    pub recipe_id: i32,
    pub recipe_name: String,
}
pub struct ShoppingListRecipesBorrowed<'a> {
    pub id: i32,
    pub recipe_id: i32,
    pub recipe_name: &'a str,
}
impl<'a> From<ShoppingListRecipesBorrowed<'a>> for ShoppingListRecipes {
    fn from(
        ShoppingListRecipesBorrowed {
            id,
            recipe_id,
            recipe_name,
        }: ShoppingListRecipesBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            recipe_id,
            recipe_name: recipe_name.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ShoppingListIngredients {
    pub recipe_id: i32,
    pub quantity: String,
    pub name: String,
}
pub struct ShoppingListIngredientsBorrowed<'a> {
    pub recipe_id: i32,
    pub quantity: &'a str,
    pub name: &'a str,
}
impl<'a> From<ShoppingListIngredientsBorrowed<'a>> for ShoppingListIngredients {
    fn from(
        ShoppingListIngredientsBorrowed {
            recipe_id,
            quantity,
            name,
        }: ShoppingListIngredientsBorrowed<'a>,
    ) -> Self {
        Self {
            recipe_id,
            quantity: quantity.into(),
            name: name.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct ShoppingListRecipesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ShoppingListRecipesBorrowed, tokio_postgres::Error>,
    mapper: fn(ShoppingListRecipesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ShoppingListRecipesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ShoppingListRecipesBorrowed) -> R,
    ) -> ShoppingListRecipesQuery<'c, 'a, 's, C, R, N> {
        ShoppingListRecipesQuery {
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
pub struct ShoppingListIngredientsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ShoppingListIngredientsBorrowed, tokio_postgres::Error>,
    mapper: fn(ShoppingListIngredientsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ShoppingListIngredientsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ShoppingListIngredientsBorrowed) -> R,
    ) -> ShoppingListIngredientsQuery<'c, 'a, 's, C, R, N> {
        ShoppingListIngredientsQuery {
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
pub struct ShoppingListRecipesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The pinned calendar's scheduled recipes in the date range, by the model's
/// `ordering = ["-on"]`, then by id where Django's order is arbitrary.
pub fn shopping_list_recipes() -> ShoppingListRecipesStmt {
    ShoppingListRecipesStmt(
        "SELECT s.id, s.recipe_id, r.name AS recipe_name FROM core_scheduledrecipe s JOIN core_recipe r ON r.id = s.recipe_id WHERE s.team_id = $1 AND s.calendar_id = $2 AND s.\"on\" >= $3 AND s.\"on\" <= $4 ORDER BY s.\"on\" DESC, s.id",
        None,
    )
}
impl ShoppingListRecipesStmt {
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
        calendar_id: &'a i32,
        start: &'a chrono::NaiveDate,
        end: &'a chrono::NaiveDate,
    ) -> ShoppingListRecipesQuery<'c, 'a, 's, C, ShoppingListRecipes, 4> {
        ShoppingListRecipesQuery {
            client,
            params: [team_id, calendar_id, start, end],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ShoppingListRecipesBorrowed, tokio_postgres::Error> {
                Ok(ShoppingListRecipesBorrowed {
                    id: row.try_get(0)?,
                    recipe_id: row.try_get(1)?,
                    recipe_name: row.try_get(2)?,
                })
            },
            mapper: |it| ShoppingListRecipes::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ShoppingListRecipesParams,
        ShoppingListRecipesQuery<'c, 'a, 's, C, ShoppingListRecipes, 4>,
        C,
    > for ShoppingListRecipesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ShoppingListRecipesParams,
    ) -> ShoppingListRecipesQuery<'c, 'a, 's, C, ShoppingListRecipes, 4> {
        self.bind(
            client,
            &params.team_id,
            &params.calendar_id,
            &params.start,
            &params.end,
        )
    }
}
pub struct ShoppingListIngredientsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The recipes' ingredients, each recipe's in the model's
/// `ordering = ["position"]`.
pub fn shopping_list_ingredients() -> ShoppingListIngredientsStmt {
    ShoppingListIngredientsStmt(
        "SELECT recipe_id, quantity, name FROM core_ingredient WHERE recipe_id = ANY($1) ORDER BY recipe_id, \"position\"",
        None,
    )
}
impl ShoppingListIngredientsStmt {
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
    ) -> ShoppingListIngredientsQuery<'c, 'a, 's, C, ShoppingListIngredients, 1> {
        ShoppingListIngredientsQuery {
            client,
            params: [recipe_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ShoppingListIngredientsBorrowed, tokio_postgres::Error> {
                Ok(ShoppingListIngredientsBorrowed {
                    recipe_id: row.try_get(0)?,
                    quantity: row.try_get(1)?,
                    name: row.try_get(2)?,
                })
            },
            mapper: |it| ShoppingListIngredients::from(it),
        }
    }
}
pub struct InsertShoppingListStmt(&'static str, Option<tokio_postgres::Statement>);
/// Django saves each shopping list it serves. It passes the JSON as a string
/// to the JSONField, so the stored value is a JSON string of the JSON.
pub fn insert_shopping_list() -> InsertShoppingListStmt {
    InsertShoppingListStmt(
        "INSERT INTO core_shoppinglist (ingredients, created, modified) VALUES (to_jsonb($1::text), now(), now())",
        None,
    )
}
impl InsertShoppingListStmt {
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
        ingredients: &'a T1,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[ingredients]).await
    }
}
