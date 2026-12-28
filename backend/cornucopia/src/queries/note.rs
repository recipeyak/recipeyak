// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct UserNotesParams {
    pub user_id: i32,
    pub team_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct TeamNoteParams {
    pub id: i32,
    pub team_id: i32,
}
#[derive(Debug)]
pub struct InsertNoteParams<T1: crate::StringSql> {
    pub text: T1,
    pub user_id: i32,
    pub recipe_id: i32,
}
#[derive(Debug)]
pub struct UpdateNoteTextParams<T1: crate::StringSql> {
    pub text: T1,
    pub id: i32,
}
#[derive(Debug)]
pub struct AttachUploadsParams<T1: crate::ArraySql<Item = i32>> {
    pub note_id: i32,
    pub upload_ids: T1,
    pub user_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct DeleteNoteParams {
    pub id: i32,
    pub team_id: i32,
    pub user_id: i32,
}
#[derive(Debug)]
pub struct InsertReactionParams<T1: crate::StringSql> {
    pub emoji: T1,
    pub user_id: i32,
    pub note_id: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct DeleteReactionParams {
    pub id: i32,
    pub user_id: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: i32,
    pub text: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub recipe_id: i32,
    pub recipe_name: String,
    pub created_by_id: i32,
    pub created_by_name: Option<String>,
    pub created_by_email: String,
    pub created_by_profile_key: Option<String>,
}
pub struct NoteBorrowed<'a> {
    pub id: i32,
    pub text: &'a str,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub recipe_id: i32,
    pub recipe_name: &'a str,
    pub created_by_id: i32,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: &'a str,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<NoteBorrowed<'a>> for Note {
    fn from(
        NoteBorrowed {
            id,
            text,
            created,
            modified,
            recipe_id,
            recipe_name,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: NoteBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            text: text.into(),
            created,
            modified,
            recipe_id,
            recipe_name: recipe_name.into(),
            created_by_id,
            created_by_name: created_by_name.map(|v| v.into()),
            created_by_email: created_by_email.into(),
            created_by_profile_key: created_by_profile_key.map(|v| v.into()),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct NoteUpload {
    pub id: i32,
    pub note_id: i32,
    pub key: String,
    pub background_url: Option<String>,
    pub content_type: String,
}
pub struct NoteUploadBorrowed<'a> {
    pub id: i32,
    pub note_id: i32,
    pub key: &'a str,
    pub background_url: Option<&'a str>,
    pub content_type: &'a str,
}
impl<'a> From<NoteUploadBorrowed<'a>> for NoteUpload {
    fn from(
        NoteUploadBorrowed {
            id,
            note_id,
            key,
            background_url,
            content_type,
        }: NoteUploadBorrowed<'a>,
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
pub struct NoteReaction {
    pub id: i32,
    pub emoji: String,
    pub note_id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<String>,
    pub created_by_email: String,
    pub created_by_profile_key: Option<String>,
}
pub struct NoteReactionBorrowed<'a> {
    pub id: i32,
    pub emoji: &'a str,
    pub note_id: i32,
    pub created: chrono::DateTime<chrono::Utc>,
    pub created_by_id: i32,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: &'a str,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<NoteReactionBorrowed<'a>> for NoteReaction {
    fn from(
        NoteReactionBorrowed {
            id,
            emoji,
            note_id,
            created,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: NoteReactionBorrowed<'a>,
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
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct TeamNote {
    pub id: i32,
    pub created_by_id: i32,
    pub recipe_id: i32,
    pub primary_image_id: Option<i32>,
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct DeleteReaction {
    pub recipe_id: i32,
    pub team_id: Option<i32>,
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct NoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<NoteBorrowed, tokio_postgres::Error>,
    mapper: fn(NoteBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> NoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(NoteBorrowed) -> R) -> NoteQuery<'c, 'a, 's, C, R, N> {
        NoteQuery {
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
pub struct NoteUploadQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<NoteUploadBorrowed, tokio_postgres::Error>,
    mapper: fn(NoteUploadBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> NoteUploadQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(NoteUploadBorrowed) -> R,
    ) -> NoteUploadQuery<'c, 'a, 's, C, R, N> {
        NoteUploadQuery {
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
pub struct NoteReactionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<NoteReactionBorrowed, tokio_postgres::Error>,
    mapper: fn(NoteReactionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> NoteReactionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(NoteReactionBorrowed) -> R,
    ) -> NoteReactionQuery<'c, 'a, 's, C, R, N> {
        NoteReactionQuery {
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
pub struct TeamNoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TeamNote, tokio_postgres::Error>,
    mapper: fn(TeamNote) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TeamNoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(TeamNote) -> R) -> TeamNoteQuery<'c, 'a, 's, C, R, N> {
        TeamNoteQuery {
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
pub struct DeleteReactionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<DeleteReaction, tokio_postgres::Error>,
    mapper: fn(DeleteReaction) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> DeleteReactionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(DeleteReaction) -> R,
    ) -> DeleteReactionQuery<'c, 'a, 's, C, R, N> {
        DeleteReactionQuery {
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
pub struct RecipeNotesStmt(&'static str, Option<tokio_postgres::Statement>);
/// The recipe's notes. The model's `ordering = ["-created"]`.
pub fn recipe_notes() -> RecipeNotesStmt {
    RecipeNotesStmt(
        "SELECT n.id, n.text, n.created, n.modified, n.recipe_id, r.name AS recipe_name, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_note n JOIN core_recipe r ON r.id = n.recipe_id JOIN core_myuser u ON u.id = n.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE n.recipe_id = $1 ORDER BY n.created DESC",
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
    ) -> NoteQuery<'c, 'a, 's, C, Note, 1> {
        NoteQuery {
            client,
            params: [recipe_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<NoteBorrowed, tokio_postgres::Error> {
                Ok(NoteBorrowed {
                    id: row.try_get(0)?,
                    text: row.try_get(1)?,
                    created: row.try_get(2)?,
                    modified: row.try_get(3)?,
                    recipe_id: row.try_get(4)?,
                    recipe_name: row.try_get(5)?,
                    created_by_id: row.try_get(6)?,
                    created_by_name: row.try_get(7)?,
                    created_by_email: row.try_get(8)?,
                    created_by_profile_key: row.try_get(9)?,
                })
            },
            mapper: |it| Note::from(it),
        }
    }
}
pub struct UserNotesStmt(&'static str, Option<tokio_postgres::Statement>);
/// Notes the user wrote on the team's recipes, newest first, like
/// `filter_notes(team=team).filter(created_by=user_id)`.
pub fn user_notes() -> UserNotesStmt {
    UserNotesStmt(
        "SELECT n.id, n.text, n.created, n.modified, n.recipe_id, r.name AS recipe_name, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_note n JOIN core_recipe r ON r.id = n.recipe_id JOIN core_myuser u ON u.id = n.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE n.created_by_id = $1 AND r.team_id = $2 ORDER BY n.created DESC",
        None,
    )
}
impl UserNotesStmt {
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
    ) -> NoteQuery<'c, 'a, 's, C, Note, 2> {
        NoteQuery {
            client,
            params: [user_id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<NoteBorrowed, tokio_postgres::Error> {
                Ok(NoteBorrowed {
                    id: row.try_get(0)?,
                    text: row.try_get(1)?,
                    created: row.try_get(2)?,
                    modified: row.try_get(3)?,
                    recipe_id: row.try_get(4)?,
                    recipe_name: row.try_get(5)?,
                    created_by_id: row.try_get(6)?,
                    created_by_name: row.try_get(7)?,
                    created_by_email: row.try_get(8)?,
                    created_by_profile_key: row.try_get(9)?,
                })
            },
            mapper: |it| Note::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, UserNotesParams, NoteQuery<'c, 'a, 's, C, Note, 2>, C>
    for UserNotesStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UserNotesParams,
    ) -> NoteQuery<'c, 'a, 's, C, Note, 2> {
        self.bind(client, &params.user_id, &params.team_id)
    }
}
pub struct NoteUploadsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The notes' uploads. Uploads have no default ordering, so this uses the id
/// to be stable.
pub fn note_uploads() -> NoteUploadsStmt {
    NoteUploadsStmt(
        "SELECT id, note_id, key, background_url, content_type FROM core_upload WHERE note_id = ANY($1) ORDER BY id",
        None,
    )
}
impl NoteUploadsStmt {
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
        note_ids: &'a T1,
    ) -> NoteUploadQuery<'c, 'a, 's, C, NoteUpload, 1> {
        NoteUploadQuery {
            client,
            params: [note_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<NoteUploadBorrowed, tokio_postgres::Error> {
                    Ok(NoteUploadBorrowed {
                        id: row.try_get(0)?,
                        note_id: row.try_get(1)?,
                        key: row.try_get(2)?,
                        background_url: row.try_get(3)?,
                        content_type: row.try_get(4)?,
                    })
                },
            mapper: |it| NoteUpload::from(it),
        }
    }
}
pub struct NoteReactionsStmt(&'static str, Option<tokio_postgres::Statement>);
/// The notes' reactions. The model's `ordering = ["-created"]`.
pub fn note_reactions() -> NoteReactionsStmt {
    NoteReactionsStmt(
        "SELECT re.id, re.emoji, re.note_id, re.created, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_reaction re JOIN core_myuser u ON u.id = re.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE re.note_id = ANY($1) ORDER BY re.created DESC",
        None,
    )
}
impl NoteReactionsStmt {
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
        note_ids: &'a T1,
    ) -> NoteReactionQuery<'c, 'a, 's, C, NoteReaction, 1> {
        NoteReactionQuery {
            client,
            params: [note_ids],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<NoteReactionBorrowed, tokio_postgres::Error> {
                    Ok(NoteReactionBorrowed {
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
            mapper: |it| NoteReaction::from(it),
        }
    }
}
pub struct NoteStmt(&'static str, Option<tokio_postgres::Statement>);
/// A note for `serialize_note`.
pub fn note() -> NoteStmt {
    NoteStmt(
        "SELECT n.id, n.text, n.created, n.modified, n.recipe_id, r.name AS recipe_name, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_note n JOIN core_recipe r ON r.id = n.recipe_id JOIN core_myuser u ON u.id = n.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE n.id = $1",
        None,
    )
}
impl NoteStmt {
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
    ) -> NoteQuery<'c, 'a, 's, C, Note, 1> {
        NoteQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<NoteBorrowed, tokio_postgres::Error> {
                Ok(NoteBorrowed {
                    id: row.try_get(0)?,
                    text: row.try_get(1)?,
                    created: row.try_get(2)?,
                    modified: row.try_get(3)?,
                    recipe_id: row.try_get(4)?,
                    recipe_name: row.try_get(5)?,
                    created_by_id: row.try_get(6)?,
                    created_by_name: row.try_get(7)?,
                    created_by_email: row.try_get(8)?,
                    created_by_profile_key: row.try_get(9)?,
                })
            },
            mapper: |it| Note::from(it),
        }
    }
}
pub struct TeamNoteStmt(&'static str, Option<tokio_postgres::Statement>);
/// `filter_notes(team=team).get(pk=...)`, with the recipe's primary image
/// for `serialize_note`.
pub fn team_note() -> TeamNoteStmt {
    TeamNoteStmt(
        "SELECT n.id, n.created_by_id, n.recipe_id, r.primary_image_id FROM core_note n JOIN core_recipe r ON r.id = n.recipe_id WHERE n.id = $1 AND r.team_id = $2",
        None,
    )
}
impl TeamNoteStmt {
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
    ) -> TeamNoteQuery<'c, 'a, 's, C, TeamNote, 2> {
        TeamNoteQuery {
            client,
            params: [id, team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<TeamNote, tokio_postgres::Error> {
                Ok(TeamNote {
                    id: row.try_get(0)?,
                    created_by_id: row.try_get(1)?,
                    recipe_id: row.try_get(2)?,
                    primary_image_id: row.try_get(3)?,
                })
            },
            mapper: |it| TeamNote::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        TeamNoteParams,
        TeamNoteQuery<'c, 'a, 's, C, TeamNote, 2>,
        C,
    > for TeamNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a TeamNoteParams,
    ) -> TeamNoteQuery<'c, 'a, 's, C, TeamNote, 2> {
        self.bind(client, &params.id, &params.team_id)
    }
}
pub struct InsertNoteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert_note() -> InsertNoteStmt {
    InsertNoteStmt(
        "INSERT INTO core_note (text, created_by_id, last_modified_by_id, recipe_id, created, modified) VALUES ($1, $2, $2, $3, now(), now()) RETURNING id",
        None,
    )
}
impl InsertNoteStmt {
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
        text: &'a T1,
        user_id: &'a i32,
        recipe_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        I32Query {
            client,
            params: [text, user_id, recipe_id],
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
        InsertNoteParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 3>,
        C,
    > for InsertNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertNoteParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        self.bind(client, &params.text, &params.user_id, &params.recipe_id)
    }
}
pub struct UpdateNoteTextStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_note_text() -> UpdateNoteTextStmt {
    UpdateNoteTextStmt(
        "UPDATE core_note SET text = $1, modified = now() WHERE id = $2",
        None,
    )
}
impl UpdateNoteTextStmt {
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
        text: &'a T1,
        id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[text, id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::StringSql>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        UpdateNoteTextParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for UpdateNoteTextStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a UpdateNoteTextParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.text, &params.id))
    }
}
pub struct TouchNoteStmt(&'static str, Option<tokio_postgres::Statement>);
/// `note.save()` with nothing changed.
pub fn touch_note() -> TouchNoteStmt {
    TouchNoteStmt("UPDATE core_note SET modified = now() WHERE id = $1", None)
}
impl TouchNoteStmt {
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
pub struct AttachUploadsStmt(&'static str, Option<tokio_postgres::Statement>);
/// Only the user's own uploads. Like `QuerySet.update`, this doesn't touch
/// `modified`.
pub fn attach_uploads() -> AttachUploadsStmt {
    AttachUploadsStmt(
        "UPDATE core_upload SET note_id = $1 WHERE id = ANY($2) AND created_by_id = $3",
        None,
    )
}
impl AttachUploadsStmt {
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
        note_id: &'a i32,
        upload_ids: &'a T1,
        user_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client
            .execute(self.0, &[note_id, upload_ids, user_id])
            .await
    }
}
impl<'a, C: GenericClient + Send + Sync, T1: crate::ArraySql<Item = i32>>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        AttachUploadsParams<T1>,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for AttachUploadsStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a AttachUploadsParams<T1>,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.note_id, &params.upload_ids, &params.user_id))
    }
}
pub struct DetachUploadsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn detach_uploads() -> DetachUploadsStmt {
    DetachUploadsStmt(
        "UPDATE core_upload SET note_id = NULL WHERE note_id = $1",
        None,
    )
}
impl DetachUploadsStmt {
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
        note_id: &'a i32,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[note_id]).await
    }
}
pub struct DeleteNoteStmt(&'static str, Option<tokio_postgres::Statement>);
/// `note.delete()`. The foreign keys don't cascade in the database, so this
/// deletes its reactions and versions and detaches its uploads, like Django.
/// Only the user's own note; returns no row otherwise.
pub fn delete_note() -> DeleteNoteStmt {
    DeleteNoteStmt(
        "WITH note AS ( SELECT n.id FROM core_note n JOIN core_recipe r ON r.id = n.recipe_id WHERE n.id = $1 AND r.team_id = $2 AND n.created_by_id = $3 ), reactions AS ( DELETE FROM core_reaction WHERE note_id IN (SELECT id FROM note) ), versions AS ( DELETE FROM note_historical WHERE note_id IN (SELECT id FROM note) ), uploads AS ( UPDATE core_upload SET note_id = NULL WHERE note_id IN (SELECT id FROM note) ) DELETE FROM core_note WHERE id IN (SELECT id FROM note) RETURNING recipe_id",
        None,
    )
}
impl DeleteNoteStmt {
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
        user_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        I32Query {
            client,
            params: [id, team_id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, DeleteNoteParams, I32Query<'c, 'a, 's, C, i32, 3>, C>
    for DeleteNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeleteNoteParams,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        self.bind(client, &params.id, &params.team_id, &params.user_id)
    }
}
pub struct InsertReactionStmt(&'static str, Option<tokio_postgres::Statement>);
/// Returns the existing reaction when the user already reacted with the
/// emoji. The no-op update is so `RETURNING` includes it.
pub fn insert_reaction() -> InsertReactionStmt {
    InsertReactionStmt(
        "INSERT INTO core_reaction (emoji, created_by_id, note_id, created, modified) VALUES ($1, $2, $3, now(), now()) ON CONFLICT ON CONSTRAINT one_reaction_per_user DO UPDATE SET emoji = EXCLUDED.emoji RETURNING id",
        None,
    )
}
impl InsertReactionStmt {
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
        emoji: &'a T1,
        user_id: &'a i32,
        note_id: &'a i32,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        I32Query {
            client,
            params: [emoji, user_id, note_id],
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
        InsertReactionParams<T1>,
        I32Query<'c, 'a, 's, C, i32, 3>,
        C,
    > for InsertReactionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertReactionParams<T1>,
    ) -> I32Query<'c, 'a, 's, C, i32, 3> {
        self.bind(client, &params.emoji, &params.user_id, &params.note_id)
    }
}
pub struct ReactionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn reaction() -> ReactionStmt {
    ReactionStmt(
        "SELECT re.id, re.emoji, re.note_id, re.created, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM core_reaction re JOIN core_myuser u ON u.id = re.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE re.id = $1",
        None,
    )
}
impl ReactionStmt {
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
    ) -> NoteReactionQuery<'c, 'a, 's, C, NoteReaction, 1> {
        NoteReactionQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<NoteReactionBorrowed, tokio_postgres::Error> {
                    Ok(NoteReactionBorrowed {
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
            mapper: |it| NoteReaction::from(it),
        }
    }
}
pub struct DeleteReactionStmt(&'static str, Option<tokio_postgres::Statement>);
/// `user_reactions(user=user).filter(pk=...).delete()`, returning what
/// `publish_recipe` needs.
pub fn delete_reaction() -> DeleteReactionStmt {
    DeleteReactionStmt(
        "DELETE FROM core_reaction re USING core_note n, core_recipe r WHERE re.id = $1 AND re.created_by_id = $2 AND n.id = re.note_id AND r.id = n.recipe_id RETURNING r.id AS recipe_id, r.team_id",
        None,
    )
}
impl DeleteReactionStmt {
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
        user_id: &'a i32,
    ) -> DeleteReactionQuery<'c, 'a, 's, C, DeleteReaction, 2> {
        DeleteReactionQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<DeleteReaction, tokio_postgres::Error> {
                    Ok(DeleteReaction {
                        recipe_id: row.try_get(0)?,
                        team_id: row.try_get(1)?,
                    })
                },
            mapper: |it| DeleteReaction::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        DeleteReactionParams,
        DeleteReactionQuery<'c, 'a, 's, C, DeleteReaction, 2>,
        C,
    > for DeleteReactionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a DeleteReactionParams,
    ) -> DeleteReactionQuery<'c, 'a, 's, C, DeleteReaction, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
