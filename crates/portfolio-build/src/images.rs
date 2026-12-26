//! Les images PNG du site, dessinées à la génération : icônes et image de partage.

use portfolio_core::{Error, Result};

// Le papier, l'encre et l'accent de `styles/tokens.css`.
const PAPER: [u8; 3] = [0xf5, 0xf3, 0xee];
const INK: [u8; 3] = [0x12, 0x12, 0x12];
const ACCENT: [u8; 3] = [0xe4, 0x50, 0x0e];

/// Une lettre de 5 × 7 points, une ligne par octet.
fn glyph(letter: char) -> [u8; 7] {
    match letter {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        _ => [0; 7],
    }
}

/// Une image unie sur laquelle on pose des aplats.
struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(width: usize, height: usize, background: [u8; 3]) -> Self {
        Canvas {
            width,
            height,
            pixels: background.repeat(width * height),
        }
    }

    /// Un rectangle, coupé aux bords de l'image.
    fn fill(&mut self, x: usize, y: usize, width: usize, height: usize, color: [u8; 3]) {
        for row in y..(y + height).min(self.height) {
            for column in x..(x + width).min(self.width) {
                let at = (row * self.width + column) * 3;
                self.pixels[at..at + 3].copy_from_slice(&color);
            }
        }
    }

    /// Une ligne de texte centrée, dont le haut est à `y`.
    fn text(&mut self, text: &str, y: usize, scale: usize, color: [u8; 3]) {
        let columns = (text.chars().count() * 6).saturating_sub(1);
        let left = self.width.saturating_sub(columns * scale) / 2;
        for (i, letter) in text.chars().enumerate() {
            for (row, bits) in glyph(letter).into_iter().enumerate() {
                for column in 0..5 {
                    if bits & (0b10000 >> column) != 0 {
                        let x = left + (i * 6 + column) * scale;
                        self.fill(x, y + row * scale, scale, scale, color);
                    }
                }
            }
        }
    }

    fn png(self) -> Result<Vec<u8>> {
        let failed = |e: png::EncodingError| Error::content("image PNG", e.to_string());
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(failed)?;
        writer.write_image_data(&self.pixels).map_err(failed)?;
        writer.finish().map_err(failed)?;
        Ok(bytes)
    }
}

/// L'icône carrée. Le monogramme tient dans la zone sûre des icônes masquables.
pub fn icon(size: usize) -> Result<Vec<u8>> {
    let mut canvas = Canvas::new(size, size, INK);
    let scale = (size / 20).max(1);
    canvas.text("ML", size.saturating_sub(7 * scale) / 2, scale, PAPER);
    canvas.fill(0, size - size / 12, size * 2 / 5, size / 12, ACCENT);
    canvas.png()
}

/// L'image de partage, 1200 × 630.
pub fn share_image() -> Result<Vec<u8>> {
    let mut canvas = Canvas::new(1200, 630, PAPER);
    canvas.text("MAXIME", 90, 16, INK);
    canvas.text("NATHAN", 240, 16, INK);
    canvas.text("LESTAGE", 390, 16, INK);
    canvas.fill(0, 612, 1200, 18, INK);
    canvas.fill(0, 612, 276, 18, ACCENT);
    canvas.png()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_have_the_declared_size() {
        for (bytes, width, height) in [
            (icon(192).unwrap(), 192, 192),
            (share_image().unwrap(), 1200, 630),
        ] {
            let reader = png::Decoder::new(bytes.as_slice()).read_info().unwrap();
            assert_eq!((reader.info().width, reader.info().height), (width, height));
        }
    }

    #[test]
    fn the_share_image_has_the_site_colors() {
        let bytes = share_image().unwrap();
        let mut reader = png::Decoder::new(bytes.as_slice()).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut pixels).unwrap();
        assert_eq!(pixels[..3], PAPER);
        assert_eq!(pixels[629 * 1200 * 3..][..3], ACCENT);
        assert_eq!(pixels[pixels.len() - 3..], INK);
    }
}
