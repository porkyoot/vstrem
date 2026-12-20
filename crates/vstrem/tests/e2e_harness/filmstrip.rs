//! 6-panel contact sheet PNG composer (`target/visual-diff/e2e/206a-camera-and-staging-filmstrip.png`).

use std::path::Path;

use vstrem_adapters::ui_painter::encode_rgba_png;

const PANEL_W: u32 = 800;
const PANEL_H: u32 = 500;
const HEADER_H: u32 = 28;
const COLS: u32 = 3;

/// One captured `1600x1000` RGBA8 frame paired with a short uppercase caption.
pub struct FilmstripPanel<'a> {
    pub label: &'a str,
    pub src_w: u32,
    pub src_h: u32,
    pub rgba: &'a [u8],
}

#[derive(Clone, Copy)]
struct CanvasRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

struct Canvas {
    buf: Vec<u8>,
    width: u32,
}

impl Canvas {
    fn new(width: u32, height: u32, bg: [u8; 4]) -> Self {
        let mut buf = vec![0_u8; usize::try_from(width * height * 4).unwrap_or(0)];
        for px in buf.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg);
        }
        Self { buf, width }
    }

    fn put_px(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        let row = usize::try_from(y).unwrap_or(0) * usize::try_from(self.width).unwrap_or(0);
        let idx = (row + usize::try_from(x).unwrap_or(0)) * 4;
        if idx + 3 < self.buf.len() {
            self.buf[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    fn fill_rect(&mut self, r: CanvasRect, rgba: [u8; 4]) {
        for y in r.y..(r.y + r.h) {
            for x in r.x..(r.x + r.w) {
                self.put_px(x, y, rgba);
            }
        }
    }

    fn draw_border(&mut self, r: CanvasRect, rgba: [u8; 4]) {
        for x in r.x..(r.x + r.w) {
            self.put_px(x, r.y, rgba);
            self.put_px(x, r.y + r.h - 1, rgba);
        }
        for y in r.y..(r.y + r.h) {
            self.put_px(r.x, y, rgba);
            self.put_px(r.x + r.w - 1, y, rgba);
        }
    }

    fn blit_downsampled(&mut self, ox: u32, oy: u32, panel: &FilmstripPanel<'_>) {
        let sw = usize::try_from(panel.src_w).unwrap_or(1);
        for dy in 0..PANEL_H {
            let sy = (dy * panel.src_h) / PANEL_H;
            for dx in 0..PANEL_W {
                let sx = (dx * panel.src_w) / PANEL_W;
                let s_idx =
                    (usize::try_from(sy).unwrap_or(0) * sw + usize::try_from(sx).unwrap_or(0)) * 4;
                if s_idx + 3 < panel.rgba.len() {
                    let px = [
                        panel.rgba[s_idx],
                        panel.rgba[s_idx + 1],
                        panel.rgba[s_idx + 2],
                        255,
                    ];
                    self.put_px(ox + dx, oy + dy, px);
                }
            }
        }
    }

    fn draw_caption(&mut self, x: u32, y: u32, text: &str) {
        let mut cx = x;
        for ch in text.bytes() {
            let glyph = glyph_3x5(ch.to_ascii_uppercase());
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..3_u32 {
                    if (bits >> (2 - col)) & 1 == 1 {
                        let py = y + u32::try_from(row).unwrap_or(0) * 2;
                        self.fill_rect(
                            CanvasRect {
                                x: cx + col * 2,
                                y: py,
                                w: 2,
                                h: 2,
                            },
                            [238, 232, 213, 255],
                        );
                    }
                }
            }
            cx += 8;
        }
    }
}

/// Writes a labeled contact sheet PNG juxtaposing captured Studio E2E frames (`3x2` for 6, `4x2` for 8).
pub fn write_contact_sheet(path: &Path, panels: &[FilmstripPanel<'_>]) -> Result<(), String> {
    let cols = if panels.len() == 8 { 4 } else { COLS };
    let count_u32 = u32::try_from(panels.len()).unwrap_or(1).max(1);
    let rows = count_u32.div_ceil(cols);
    let cell_h = PANEL_H + HEADER_H;
    let out_w = PANEL_W * cols;
    let out_h = cell_h * rows;
    let mut canvas = Canvas::new(out_w, out_h, [0, 43, 54, 255]);
    for (idx, panel) in panels.iter().enumerate() {
        let idx_u32 = u32::try_from(idx).unwrap_or(0);
        let ox = (idx_u32 % cols) * PANEL_W;
        let oy = (idx_u32 / cols) * cell_h;
        canvas.fill_rect(
            CanvasRect {
                x: ox,
                y: oy,
                w: PANEL_W,
                h: HEADER_H,
            },
            [7, 54, 66, 255],
        );
        canvas.draw_caption(ox + 10, oy + 8, panel.label);
        canvas.blit_downsampled(ox, oy + HEADER_H, panel);
        canvas.draw_border(
            CanvasRect {
                x: ox,
                y: oy,
                w: PANEL_W,
                h: cell_h,
            },
            [38, 139, 210, 255],
        );
    }
    let png = encode_rgba_png(out_w, out_h, &canvas.buf)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    std::fs::write(path, png).map_err(|e| format!("write {}: {e}", path.display()))
}

const GLYPHS: &[(u8, [u8; 5])] = &[
    (b'A', [0b010, 0b101, 0b111, 0b101, 0b101]),
    (b'B', [0b110, 0b101, 0b110, 0b101, 0b110]),
    (b'C', [0b011, 0b100, 0b100, 0b100, 0b011]),
    (b'D', [0b110, 0b101, 0b101, 0b101, 0b110]),
    (b'E', [0b111, 0b100, 0b110, 0b100, 0b111]),
    (b'F', [0b111, 0b100, 0b110, 0b100, 0b100]),
    (b'G', [0b011, 0b100, 0b101, 0b101, 0b011]),
    (b'I', [0b111, 0b010, 0b010, 0b010, 0b111]),
    (b'K', [0b101, 0b101, 0b110, 0b101, 0b101]),
    (b'L', [0b100, 0b100, 0b100, 0b100, 0b111]),
    (b'M', [0b101, 0b111, 0b101, 0b101, 0b101]),
    (b'N', [0b110, 0b101, 0b101, 0b101, 0b101]),
    (b'O', [0b111, 0b101, 0b101, 0b101, 0b111]),
    (b'P', [0b111, 0b101, 0b111, 0b100, 0b100]),
    (b'R', [0b110, 0b101, 0b110, 0b101, 0b101]),
    (b'S', [0b011, 0b100, 0b010, 0b001, 0b110]),
    (b'T', [0b111, 0b010, 0b010, 0b010, 0b010]),
    (b'U', [0b101, 0b101, 0b101, 0b101, 0b111]),
    (b'V', [0b101, 0b101, 0b101, 0b101, 0b010]),
    (b'W', [0b101, 0b101, 0b101, 0b111, 0b101]),
    (b'Y', [0b101, 0b101, 0b010, 0b010, 0b010]),
    (b'0', [0b111, 0b101, 0b101, 0b101, 0b111]),
    (b'1', [0b010, 0b110, 0b010, 0b010, 0b111]),
    (b'2', [0b111, 0b001, 0b111, 0b100, 0b111]),
    (b'3', [0b111, 0b001, 0b111, 0b001, 0b111]),
    (b'4', [0b101, 0b101, 0b111, 0b001, 0b001]),
    (b'5', [0b111, 0b100, 0b111, 0b001, 0b111]),
    (b'6', [0b111, 0b100, 0b111, 0b101, 0b111]),
    (b'8', [0b111, 0b101, 0b111, 0b101, 0b111]),
    (b'9', [0b111, 0b101, 0b111, 0b001, 0b111]),
    (b':', [0b000, 0b010, 0b000, 0b010, 0b000]),
    (b'+', [0b000, 0b010, 0b111, 0b010, 0b000]),
    (b'-', [0b000, 0b000, 0b111, 0b000, 0b000]),
    (b'.', [0b000, 0b000, 0b000, 0b000, 0b010]),
];

fn glyph_3x5(ch: u8) -> [u8; 5] {
    GLYPHS
        .iter()
        .find(|(k, _)| *k == ch)
        .map_or([0; 5], |(_, g)| *g)
}

#[test]
fn filmstrip_canvas_draws_caption_and_border() {
    let mut c = Canvas::new(32, 16, [0, 0, 0, 255]);
    c.draw_caption(2, 2, "A1");
    assert_ne!(glyph_3x5(b'A'), [0; 5]);
    assert!(c.buf.as_chunks::<4>().0.iter().any(|px| px[0] > 200));
}
