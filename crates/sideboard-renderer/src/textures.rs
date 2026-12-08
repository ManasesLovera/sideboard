use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use sideboard_core::{Document, Element};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Cached GPU textures for embedded image elements, keyed by element id.
#[derive(Default)]
pub struct TextureStore {
    textures: HashMap<Uuid, TextureHandle>,
}

impl TextureStore {
    pub fn clear(&mut self) {
        self.textures.clear();
    }

    pub fn get(&self, id: Uuid) -> Option<&TextureHandle> {
        self.textures.get(&id)
    }

    pub fn contains(&self, id: Uuid) -> bool {
        self.textures.contains_key(&id)
    }

    pub fn prune(&mut self, document: &Document) {
        let live: HashSet<Uuid> = document
            .elements
            .iter()
            .filter(|element| element.is_image())
            .map(|element| element.id)
            .collect();
        self.textures.retain(|id, _| live.contains(id));
    }

    /// Create textures for every embedded image. Returns failures so the UI can
    /// surface them instead of silently painting placeholders.
    pub fn ensure_document_images(
        &mut self,
        ctx: &Context,
        document: &Document,
    ) -> Vec<(Uuid, String)> {
        let mut errors = Vec::new();
        for element in &document.elements {
            if !element.is_image() || self.textures.contains_key(&element.id) {
                continue;
            }
            if let Err(error) = self.load_element(ctx, element) {
                errors.push((element.id, error));
            }
        }
        self.prune(document);
        errors
    }

    pub fn load_element(&mut self, ctx: &Context, element: &Element) -> Result<(), String> {
        let (_, data, _) = element
            .image_payload()
            .ok_or_else(|| "not an image element".to_owned())?;
        let image = decode_image(data)?;
        let texture = ctx.load_texture(
            format!("sideboard-image-{}", element.id),
            image,
            TextureOptions::LINEAR,
        );
        self.textures.insert(element.id, texture);
        Ok(())
    }

    pub fn load_bytes(&mut self, ctx: &Context, id: Uuid, bytes: &[u8]) -> Result<(), String> {
        let image = decode_bytes(bytes)?;
        let texture = ctx.load_texture(
            format!("sideboard-image-{id}"),
            image,
            TextureOptions::LINEAR,
        );
        self.textures.insert(id, texture);
        Ok(())
    }
}

pub fn decode_image(base64_data: &str) -> Result<ColorImage, String> {
    let bytes = STANDARD
        .decode(base64_data)
        .map_err(|error| format!("invalid embedded image data: {error}"))?;
    decode_bytes(&bytes)
}

pub fn decode_bytes(bytes: &[u8]) -> Result<ColorImage, String> {
    let image =
        image::load_from_memory(bytes).map_err(|error| format!("unsupported image: {error}"))?;
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// Guess the image dimensions and MIME type without retaining a texture.
pub fn image_info(bytes: &[u8]) -> Result<(u32, u32, String), String> {
    let format =
        image::guess_format(bytes).map_err(|error| format!("unsupported image: {error}"))?;
    let image =
        image::load_from_memory(bytes).map_err(|error| format!("could not read image: {error}"))?;
    let mime = match format {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        image::ImageFormat::Gif => "image/gif",
        image::ImageFormat::WebP => "image/webp",
        image::ImageFormat::Bmp => "image/bmp",
        _ => "application/octet-stream",
    };
    Ok((image.width(), image.height(), mime.to_owned()))
}

pub fn encode_base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}
