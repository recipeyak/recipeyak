// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityEvent {
    pub id: String,
    pub action: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub note_id: Option<i32>,
    pub note_text: Option<String>,
    pub recipe_id: i32,
    pub recipe_name: String,
    pub recipe_author: Option<String>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<String>,
    pub image_background_url: Option<String>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<String>,
    pub created_by_email: Option<String>,
    pub created_by_profile_key: Option<String>,
}
pub struct ActivityEventBorrowed<'a> {
    pub id: &'a str,
    pub action: &'a str,
    pub created: chrono::DateTime<chrono::Utc>,
    pub note_id: Option<i32>,
    pub note_text: Option<&'a str>,
    pub recipe_id: i32,
    pub recipe_name: &'a str,
    pub recipe_author: Option<&'a str>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
    pub image_id: Option<i32>,
    pub image_key: Option<&'a str>,
    pub image_background_url: Option<&'a str>,
    pub created_by_id: Option<i32>,
    pub created_by_name: Option<&'a str>,
    pub created_by_email: Option<&'a str>,
    pub created_by_profile_key: Option<&'a str>,
}
impl<'a> From<ActivityEventBorrowed<'a>> for ActivityEvent {
    fn from(
        ActivityEventBorrowed {
            id,
            action,
            created,
            note_id,
            note_text,
            recipe_id,
            recipe_name,
            recipe_author,
            archived_at,
            image_id,
            image_key,
            image_background_url,
            created_by_id,
            created_by_name,
            created_by_email,
            created_by_profile_key,
        }: ActivityEventBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            action: action.into(),
            created,
            note_id,
            note_text: note_text.map(|v| v.into()),
            recipe_id,
            recipe_name: recipe_name.into(),
            recipe_author: recipe_author.map(|v| v.into()),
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
pub struct ActivityEventQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ActivityEventBorrowed, tokio_postgres::Error>,
    mapper: fn(ActivityEventBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ActivityEventQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ActivityEventBorrowed) -> R,
    ) -> ActivityEventQuery<'c, 'a, 's, C, R, N> {
        ActivityEventQuery {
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
pub struct TeamActivityStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn team_activity() -> TeamActivityStmt {
    TeamActivityStmt(
        "SELECT e.id, e.action, e.created, e.note_id, e.note_text, r.id AS recipe_id, r.name AS recipe_name, r.author AS recipe_author, r.archived_at, image.id AS image_id, image.key AS image_key, image.background_url AS image_background_url, u.id AS created_by_id, u.name AS created_by_name, u.email::text AS created_by_email, profile.key AS created_by_profile_key FROM ( SELECT 'note-' || n.id AS id, 'commented' AS action, n.created, n.recipe_id, n.created_by_id, n.id AS note_id, n.text AS note_text FROM core_note n UNION ALL SELECT 'event-' || te.id AS id, te.action, te.created, te.recipe_id, te.created_by_id, NULL AS note_id, NULL AS note_text FROM timeline_event te WHERE te.action = 'created' OR ( te.action = 'archived' AND NOT EXISTS ( SELECT 1 FROM timeline_event later WHERE later.recipe_id = te.recipe_id AND later.action = 'unarchived' AND later.created >= te.created ) ) ) e JOIN core_recipe r ON r.id = e.recipe_id LEFT JOIN core_upload image ON image.id = r.primary_image_id LEFT JOIN core_myuser u ON u.id = e.created_by_id LEFT JOIN core_upload profile ON profile.id = u.profile_upload_id WHERE r.team_id = $1 AND e.created >= now() - interval '14 days' ORDER BY e.created DESC, e.id DESC LIMIT 50",
        None,
    )
}
impl TeamActivityStmt {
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
    ) -> ActivityEventQuery<'c, 'a, 's, C, ActivityEvent, 1> {
        ActivityEventQuery {
            client,
            params: [team_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ActivityEventBorrowed, tokio_postgres::Error> {
                    Ok(ActivityEventBorrowed {
                        id: row.try_get(0)?,
                        action: row.try_get(1)?,
                        created: row.try_get(2)?,
                        note_id: row.try_get(3)?,
                        note_text: row.try_get(4)?,
                        recipe_id: row.try_get(5)?,
                        recipe_name: row.try_get(6)?,
                        recipe_author: row.try_get(7)?,
                        archived_at: row.try_get(8)?,
                        image_id: row.try_get(9)?,
                        image_key: row.try_get(10)?,
                        image_background_url: row.try_get(11)?,
                        created_by_id: row.try_get(12)?,
                        created_by_name: row.try_get(13)?,
                        created_by_email: row.try_get(14)?,
                        created_by_profile_key: row.try_get(15)?,
                    })
                },
            mapper: |it| ActivityEvent::from(it),
        }
    }
}
