//! Shared premultiplied sprite for the F9, F10 and pipeline overlays.
//! Derived from launcher/src/assets/moonshine-logo.png.
use std::sync::OnceLock;

pub(super) const MOONSHINE_LOGO_W: u32 = 336;
pub(super) const MOONSHINE_LOGO_H: u32 = 120;
static MOONSHINE_LOGO_ZLIB: &[u8] = include_bytes!("moonshine_logo.rgba.zlib");

pub(super) fn moonshine_logo_pixels() -> &'static [[u8; 4]] {
    static PIXELS: OnceLock<Vec<[u8; 4]>> = OnceLock::new();
    PIXELS.get_or_init(|| {
        let count = (MOONSHINE_LOGO_W as usize) * (MOONSHINE_LOGO_H as usize);
        let mut raw = vec![0u8; count * 4];
        let (out, rc) = zlib_rs::decompress_slice(
            &mut raw,
            MOONSHINE_LOGO_ZLIB,
            zlib_rs::InflateConfig::default(),
        );
        if rc != zlib_rs::ReturnCode::Ok || out.len() != count * 4 {
            return vec![[0, 0, 0, 0]; count];
        }
        raw.chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect()
    })
}
