//! Port of `recipeyak.api.export_recipes_list_view`: the team's recipes, or
//! one, as JSON or YAML to download.
//!
//! GET /recipes.{json,yaml,yml} and /recipes/{id}.{json,yaml,yml}

use std::collections::HashMap;
use std::io;

use axum::extract::{OriginalUri, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use cornucopia::client::Params as _;
use cornucopia::queries::export::{
    ExportRecipesParams, export_ingredients, export_recipes, export_sections, export_steps,
};
use serde::Serialize;
use serde_json::ser::{Formatter, PrettyFormatter};

use crate::AppState;
use crate::error::ApiError;
use crate::extract::Path;
use crate::extract::team::Team;
use crate::extract::user::User;

pub const ALL_PATHS: [&str; 3] = ["/recipes.json", "/recipes.yaml", "/recipes.yml"];
/// One recipe's path is `{id}.{format}`, which is one segment to axum.
pub const ONE_PATH: &str = "/recipes/{file}";

/// Django's `fmt_dict` drops `[]`, `""`, `False` and `None` values.
#[derive(Serialize)]
struct ExportRecipe {
    id: i32,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(skip_serializing_if = "is_blank")]
    author: Option<String>,
    #[serde(skip_serializing_if = "is_blank")]
    time: Option<String>,
    #[serde(skip_serializing_if = "is_blank")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ingredients: Vec<ExportItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps: Vec<String>,
    #[serde(skip_serializing_if = "is_empty_list")]
    tags: Option<Vec<String>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum ExportItem {
    Ingredient {
        #[serde(skip_serializing_if = "String::is_empty")]
        quantity: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        name: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        description: String,
        #[serde(skip_serializing_if = "is_false")]
        optional: bool,
    },
    Section {
        #[serde(skip_serializing_if = "String::is_empty")]
        section: String,
    },
}

fn is_blank(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(str::is_empty)
}

fn is_empty_list(value: &Option<Vec<String>>) -> bool {
    value.as_ref().is_none_or(Vec::is_empty)
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Copy)]
enum Format {
    Json,
    Yaml,
}

impl Format {
    fn parse(extension: &str) -> Option<Self> {
        match extension {
            "json" => Some(Format::Json),
            "yaml" | "yml" => Some(Format::Yaml),
            _ => None,
        }
    }
}

pub async fn all_view(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
) -> Result<Response, ApiError> {
    let extension = uri.path().rsplit('.').next().unwrap_or_default();
    let format = Format::parse(extension).ok_or(ApiError::NotFound)?;
    export(state, &uri, user, team, None, format).await
}

pub async fn one_view(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
    Path(file): Path<String>,
) -> Result<Response, ApiError> {
    let (id, extension) = file.split_once('.').ok_or(ApiError::NotFound)?;
    let id: i32 = id
        .chars()
        .all(|c| c.is_ascii_digit())
        .then(|| id.parse().ok())
        .flatten()
        .ok_or(ApiError::NotFound)?;
    let format = Format::parse(extension).ok_or(ApiError::NotFound)?;
    export(state, &uri, user, team, Some(id), format).await
}

async fn export(
    state: AppState,
    uri: &axum::http::Uri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
    recipe_id: Option<i32>,
    format: Format,
) -> Result<Response, ApiError> {
    // Signed out, Django's `redirect_to_login` sends you to log in first.
    if user.is_err() {
        let next = uri.path_and_query().map_or("/", |p| p.as_str());
        let next: String = url::form_urlencoded::byte_serialize(next.as_bytes())
            .collect::<String>()
            .replace("%2F", "/");
        // a 302, like Django's
        return Ok((
            StatusCode::FOUND,
            [(header::LOCATION, format!("/login/?next={next}"))],
        )
            .into_response());
    }
    let team = team?;
    let db = state.pool.get().await?;
    let rows = export_recipes()
        .params(
            &db,
            &ExportRecipesParams {
                recipe_id,
                team_id: team.id,
            },
        )
        .all()
        .await?;
    if recipe_id.is_some() && rows.is_empty() {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let ids: Vec<i32> = rows.iter().map(|r| r.id).collect();
    let mut items: HashMap<i32, Vec<(String, ExportItem)>> = HashMap::new();
    for i in export_ingredients().bind(&db, &ids).all().await? {
        items.entry(i.recipe_id).or_default().push((
            i.position,
            ExportItem::Ingredient {
                quantity: i.quantity,
                name: i.name,
                description: i.description,
                optional: i.optional,
            },
        ));
    }
    for s in export_sections().bind(&db, &ids).all().await? {
        items
            .entry(s.recipe_id)
            .or_default()
            .push((s.position, ExportItem::Section { section: s.title }));
    }
    let mut steps: HashMap<i32, Vec<(String, String)>> = HashMap::new();
    for s in export_steps().bind(&db, &ids).all().await? {
        steps
            .entry(s.recipe_id)
            .or_default()
            .push((s.position, s.text));
    }
    let recipes: Vec<ExportRecipe> = rows
        .into_iter()
        .map(|r| {
            // Python sorts these by position as strings, by code point, after
            // listing ingredients then sections; the sort is stable.
            let mut recipe_items = items.remove(&r.id).unwrap_or_default();
            recipe_items.sort_by(|a, b| a.0.cmp(&b.0));
            let mut recipe_steps = steps.remove(&r.id).unwrap_or_default();
            recipe_steps.sort_by(|a, b| a.0.cmp(&b.0));
            ExportRecipe {
                id: r.id,
                name: r.name,
                author: r.author,
                time: r.time,
                source: r.source,
                ingredients: recipe_items.into_iter().map(|(_, item)| item).collect(),
                steps: recipe_steps.into_iter().map(|(_, text)| text).collect(),
                tags: r.tags,
            }
        })
        .collect();

    match (format, recipe_id) {
        (Format::Json, Some(_)) => json_response(&recipes[0]),
        (Format::Json, None) => json_response(&recipes),
        (Format::Yaml, Some(_)) => yaml_response(&recipes[0]),
        (Format::Yaml, None) => yaml_response(&recipes),
    }
}

fn json_response(value: &impl Serialize) -> Result<Response, ApiError> {
    let mut body = Vec::new();
    let mut serializer =
        serde_json::Serializer::with_formatter(&mut body, AsciiFormatter(PrettyFormatter::new()));
    value.serialize(&mut serializer)?;
    Ok(([(header::CONTENT_TYPE, "application/json")], body).into_response())
}

fn yaml_response(value: &impl Serialize) -> Result<Response, ApiError> {
    let body = serde_norway::to_string(value)?;
    Ok(([(header::CONTENT_TYPE, "text/x-yaml")], body).into_response())
}

/// Python's `json.dumps(..., indent=2)`: pretty, with non-ASCII as `\uXXXX`
/// (`ensure_ascii`).
struct AsciiFormatter(PrettyFormatter<'static>);

impl Formatter for AsciiFormatter {
    fn write_string_fragment<W: ?Sized + io::Write>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        for c in fragment.chars() {
            if c.is_ascii() {
                write!(writer, "{c}")?;
            } else {
                let mut units = [0; 2];
                for unit in c.encode_utf16(&mut units) {
                    write!(writer, "\\u{unit:04x}")?;
                }
            }
        }
        Ok(())
    }

    fn begin_array<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_array(w)
    }
    fn end_array<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array(w)
    }
    fn begin_array_value<W: ?Sized + io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> io::Result<()> {
        self.0.begin_array_value(w, first)
    }
    fn end_array_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array_value(w)
    }
    fn begin_object<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object(w)
    }
    fn end_object<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object(w)
    }
    fn begin_object_key<W: ?Sized + io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> io::Result<()> {
        self.0.begin_object_key(w, first)
    }
    fn begin_object_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object_value(w)
    }
    fn end_object_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object_value(w)
    }
}
