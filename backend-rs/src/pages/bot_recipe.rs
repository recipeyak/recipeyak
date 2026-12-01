//! Port of `recipeyak.api.recipe_bot_detail_view`: the page link previewers
//! (Facebook, Twitter, WhatsApp, Snapchat) get for a recipe link, which nginx
//! rewrites for them. It has a title and image, then redirects. There's no
//! session, so it isn't limited to a team.
//!
//! GET /api/v1/bot-recipes/{recipe_id}[-slug]

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use cornucopia::queries::export::bot_recipe;

use crate::AppState;
use crate::config::ImageTransform;
use crate::error::ApiError;
use crate::extract::Path;
use crate::urls::public_url;

pub const PATH: &str = "/api/v1/bot-recipes/{*recipe}";

pub async fn view(
    State(state): State<AppState>,
    Path(recipe): Path<String>,
) -> Result<Response, ApiError> {
    // [0-9]+(-.*)?
    let digits = recipe.chars().take_while(char::is_ascii_digit).count();
    let (id, rest) = recipe.split_at(digits);
    let id: Option<i32> = id.parse().ok();
    let (Some(id), true) = (id, rest.is_empty() || rest.starts_with('-')) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let db = state.pool.get().await?;
    let Some(recipe) = bot_recipe().bind(&db, &id).opt().await? else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };

    let mut title = recipe.name;
    if let Some(author) = recipe.author.filter(|a| !a.is_empty()) {
        title += &format!(" by {author}");
    }
    let image = recipe.image_key.map(|key| {
        let mut url: url::Url = public_url(&state.config.storage_url, &key)
            .parse()
            .expect("a URL");
        // Open Graph images should be 1200x630, so the image CDN crops them.
        url.set_query(Some(match state.config.image_transform {
            ImageTransform::Imgix => "w=1200&h=910&fit=crop&q=30",
            ImageTransform::Twicpics => "twic=v1/cover=1200x910/quality=30",
        }));
        String::from(url)
    });
    // The Django template, including the blank lines its `{% if %}` leaves.
    // The title is autoescaped and the image URL isn't.
    let image_tag = image
        .map(|url| format!("\n<meta property=\"og:image\" content=\"{url}\" />\n"))
        .unwrap_or_default();
    let body = format!(
        "<html>\n<head>\n<meta property=\"og:title\" content=\"{}\" />\n{image_tag}\n\
         <link rel=\"apple-touch-icon\" href=\"https://images-cdn.recipeyak.com/recipeyak-logo-3x-white.png\">\n\
         <meta http-equiv=\"refresh\" content=\"0; url=https://recipeyak.com/recipes/{}/\">\n</head>\n</html>",
        escape_html(&title),
        recipe.id
    );
    Ok(([(header::CONTENT_TYPE, "text/html; charset=utf-8")], body).into_response())
}

/// Django's `escape`.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
