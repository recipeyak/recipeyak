use axum::extract::Request;
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;

use crate::redact_ical_secret;

/// Records the Sentry trace id on the request span so console logs can be
/// matched to their Sentry trace. SentryHttpLayer starts the transaction on
/// first poll, after TraceLayer builds its span, so this has to run inside it.
pub async fn trace_id(request: Request, next: Next) -> Response {
    if let Some(span) = sentry::configure_scope(|scope| scope.get_span()) {
        tracing::Span::current().record(
            "trace_id",
            tracing::field::display(span.get_trace_context().trace_id),
        );
        if let sentry::TransactionOrSpan::Transaction(tx) = span
            && let Some(redacted_path) = redact_ical_secret(request.uri().path())
        {
            let mut sentry_req = sentry::protocol::Request {
                method: Some(request.method().to_string()),
                ..Default::default()
            };
            if let Some(host) = request
                .headers()
                .get(header::HOST)
                .and_then(|h| h.to_str().ok())
            {
                sentry_req
                    .headers
                    .insert("host".to_owned(), host.to_owned());
                if let Ok(url) = format!("https://{host}{redacted_path}").parse() {
                    sentry_req.url = Some(url);
                }
            }
            tx.set_request(sentry_req);
        }
    }
    next.run(request).await
}
