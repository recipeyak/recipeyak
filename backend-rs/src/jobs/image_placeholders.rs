//! Makes the tiny versions of images that are shown, blurred, while the full
//! ones load.

use std::io::Cursor;
use std::time::Duration;

use anyhow::Context;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cornucopia::client::Params as _;
use cornucopia::queries::jobs::{
    SetUploadPlaceholderParams, set_upload_placeholder, uploads_without_placeholder,
};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use imgref::ImgVec;
use tokio_postgres::Client;
use url::Url;

use crate::urls::public_url;

/// The longest side, in pixels.
const SIZE: u32 = 42;
/// As close to the original as Pillow's default of 75, which made the older ones.
const QUALITY: u8 = 60;

pub async fn backfill(client: &Client, storage_url: &Url) -> anyhow::Result<()> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    let uploads = uploads_without_placeholder().bind(client).all().await?;
    // One at a time, as a decoded photo can take 100MB or more.
    for upload in &uploads {
        let url = public_url(storage_url, &upload.key);
        let bytes = match download(&http, &url).await {
            Ok(bytes) => bytes,
            Err(err) => {
                tracing::error!(error = format!("{err:#}"), url, "failed to download image");
                continue;
            }
        };
        match placeholder(&bytes) {
            Ok(background_url) => {
                set_upload_placeholder()
                    .params(
                        client,
                        &SetUploadPlaceholderParams {
                            background_url,
                            id: upload.id,
                        },
                    )
                    .await?;
                tracing::info!(upload_id = upload.id, "made placeholder");
            }
            // Such as a file with the wrong type. It's tried again on the next
            // run, so this isn't an error or we'd get one a minute.
            Err(err) => {
                tracing::warn!(
                    error = format!("{err:#}"),
                    url,
                    "failed to make placeholder"
                );
            }
        }
    }
    Ok(())
}

async fn download(http: &reqwest::Client, url: &str) -> anyhow::Result<Vec<u8>> {
    let response = http.get(url).send().await?.error_for_status()?;
    Ok(response.bytes().await?.into())
}

/// A data URL with a JPEG that fits in `SIZE`.
pub fn placeholder(bytes: &[u8]) -> anyhow::Result<String> {
    // JPEG doesn't support transparency.
    let mut image = DynamicImage::from(decode(bytes)?.into_rgb8());
    if image.width() > SIZE || image.height() > SIZE {
        image = image.resize(SIZE, SIZE, FilterType::CatmullRom);
    }
    let mut jpeg = Vec::new();
    image.write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, QUALITY))?;
    Ok(format!("data:image/jpg;base64,{}", STANDARD.encode(jpeg)))
}

/// The image, the right way up.
fn decode(bytes: &[u8]) -> anyhow::Result<DynamicImage> {
    // Goes by the contents, since the content type is whatever the uploader said.
    if bytes.get(4..8) == Some(b"ftyp") {
        return if is_avif(bytes) {
            decode_avif(bytes)
        } else {
            decode_heic(bytes)
        };
    }
    // Some sites' images are JPEG 2000, which `image` doesn't support itself.
    hayro_jpeg2000::integration::register_decoding_hook();
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

/// Whether the `ftyp` box, which starts with its length, lists an AVIF brand.
fn is_avif(bytes: &[u8]) -> bool {
    let length = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    bytes[8..length.clamp(8, bytes.len())]
        .chunks(4)
        .any(|brand| brand == b"avif" || brand == b"avis")
}

fn decode_avif(bytes: &[u8]) -> anyhow::Result<DynamicImage> {
    use avif_decode::Image;
    // The high byte is enough for a thumbnail.
    let high = |value: u16| (value >> 8) as u8;
    let image = match avif_decode::Decoder::from_avif(bytes)?.to_image()? {
        Image::Rgb8(image) => to_rgb(&image, |p| [p.r, p.g, p.b]),
        Image::Rgba8(image) => to_rgb(&image, |p| [p.r, p.g, p.b]),
        Image::Gray8(image) => to_rgb(&image, |p| [p.value(); 3]),
        Image::Rgb16(image) => to_rgb(&image, |p| [p.r, p.g, p.b].map(high)),
        Image::Rgba16(image) => to_rgb(&image, |p| [p.r, p.g, p.b].map(high)),
        Image::Gray16(image) => to_rgb(&image, |p| [high(p.value()); 3]),
    };
    image.context("unexpected avif size")
}

fn to_rgb<P: Copy>(image: &ImgVec<P>, rgb: impl Fn(P) -> [u8; 3]) -> Option<DynamicImage> {
    let pixels = image.pixels().flat_map(rgb).collect();
    let (width, height) = (
        image.width().try_into().ok()?,
        image.height().try_into().ok()?,
    );
    RgbImage::from_raw(width, height, pixels).map(DynamicImage::from)
}

/// iPhone photos. The decoder also turns them the right way up.
fn decode_heic(bytes: &[u8]) -> anyhow::Result<DynamicImage> {
    let image = heic_decoder::decode(bytes)?.to_rgb8()?;
    RgbImage::from_raw(
        image.width.try_into()?,
        image.height.try_into()?,
        image.data,
    )
    .map(DynamicImage::from)
    .context("unexpected heic size")
}
