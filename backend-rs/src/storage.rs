//! S3 uploads and presigned URLs, matching `recipeyak.storage.s3`.
//!
//! boto3 isn't configured with a region, so it signs for us-east-1, which is
//! where the bucket lives.

use std::time::Duration;

use aws_credential_types::Credentials;
use aws_sdk_s3::config::Region;
use aws_sdk_s3::presigning::PresigningConfig;

/// boto3's default `ExpiresIn`.
const EXPIRES_IN: Duration = Duration::from_secs(3600);

/// Only signs URLs, so the client is built without HTTP support: setting up TLS
/// takes over 100ms. Sending requests needs aws-sdk-s3's `default-https-client`.
#[derive(Clone, Debug)]
pub struct S3 {
    pub bucket: String,
    client: aws_sdk_s3::Client,
}

impl S3 {
    /// `endpoint_url` is for a fake S3, in development and tests.
    pub fn new(
        bucket: String,
        access_key_id: &str,
        secret_access_key: &str,
        endpoint_url: Option<String>,
    ) -> Self {
        // A fake doesn't have a hostname per bucket.
        let force_path_style = endpoint_url.is_some();
        let mut config = aws_sdk_s3::Config::builder()
            .behavior_version_latest()
            .region(Region::new("us-east-1"))
            .credentials_provider(Credentials::new(
                access_key_id,
                secret_access_key,
                None,
                None,
                "recipeyak",
            ))
            .force_path_style(force_path_style);
        config.set_endpoint_url(endpoint_url);
        Self {
            bucket,
            client: aws_sdk_s3::Client::from_conf(config.build()),
        }
    }

    /// A URL the browser can `PUT` the file to. It has to send the same
    /// `Content-Length`, `Content-Type`, and `x-amz-meta-*` headers.
    pub async fn presign_put_object(
        &self,
        key: &str,
        content_length: i64,
        content_type: &str,
        db_id: &str,
    ) -> anyhow::Result<String> {
        let presigning = PresigningConfig::expires_in(EXPIRES_IN)?;
        let request = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_length(content_length)
            .content_type(content_type)
            .metadata("db_id", db_id)
            .presigned(presigning)
            .await?;
        Ok(request.uri().to_string())
    }

    pub async fn put_object(
        &self,
        http: &reqwest::Client,
        key: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> anyhow::Result<()> {
        let request = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .presigned(PresigningConfig::expires_in(EXPIRES_IN)?)
            .await?;
        http.put(request.uri())
            .header("content-type", content_type)
            .body(body)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
