//! Sending email, like `django.core.mail.send_mail`.

use std::time::Duration;

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::stub::AsyncStubTransport;
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config::Smtp;
use crate::error::ApiError;

const FROM: &str = "app@recipeyak.com";

#[derive(Clone)]
pub enum Mailer {
    Smtp(AsyncSmtpTransport<Tokio1Executor>),
    /// Logs emails instead, for development.
    Log,
    /// Keeps them, for tests.
    Stub(AsyncStubTransport),
}

impl Mailer {
    pub fn new(smtp: Option<&Smtp>) -> anyhow::Result<Self> {
        let Some(smtp) = smtp else {
            return Ok(Self::Log);
        };
        let transport = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp.host)?
            .port(smtp.port)
            .credentials(Credentials::new(smtp.user.clone(), smtp.password.clone()))
            .timeout(Some(Duration::from_secs(10)))
            .build();
        Ok(Self::Smtp(transport))
    }

    pub async fn send(&self, to: Address, subject: &str, body: String) -> Result<(), ApiError> {
        if let Self::Log = self {
            tracing::info!("email to {to}: {subject}\n{body}");
            return Ok(());
        }
        let message = Message::builder()
            .from(FROM.parse()?)
            .to(Mailbox::new(None, to))
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)?;
        match self {
            Self::Smtp(transport) => {
                transport.send(message).await?;
            }
            Self::Stub(transport) => transport.send(message).await?,
            Self::Log => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_smtp_transport() {
        // Panics if TLS has no crypto provider.
        let smtp = Smtp {
            host: "smtp.example.com".into(),
            port: 587,
            user: "user".into(),
            password: "password".into(),
        };
        assert!(matches!(Mailer::new(Some(&smtp)), Ok(Mailer::Smtp(_))));
    }
}
