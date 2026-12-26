use ab_glyph::{point, Font, FontRef, Glyph, GlyphId, ScaleFont};
use egui::{pos2, Align2, Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use parking_lot::Mutex;
use rustybuzz::{Face, UnicodeBuffer};
use std::collections::HashMap;
use std::sync::OnceLock;

pub(crate) static FONT_REG: &[u8] = include_bytes!("../assets/fonts/HindSiliguri-Regular.ttf");
static FONT_MED: &[u8] = include_bytes!("../assets/fonts/HindSiliguri-Medium.ttf");
static FONT_SEMI: &[u8] = include_bytes!("../assets/fonts/HindSiliguri-SemiBold.ttf");
static FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/HindSiliguri-Bold.ttf");

// Clean, razor-sharp Google Noto Sans Bengali used exclusively for Bengali numerals (০-৯)
static NUM_REG: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Regular.ttf");
static NUM_MED: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Medium.ttf");
static NUM_SEMI: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-SemiBold.ttf");
static NUM_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Bold.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    pub fn idx(self) -> usize {
        match self {
            Weight::Regular => 0,
            Weight::Medium => 1,
            Weight::SemiBold => 2,
            Weight::Bold => 3,
        }
    }
}

struct FontEntry {
    rb: Face<'static>,
    ab: FontRef<'static>,
    upem: f32,
    ascent_norm: f32,
    descent_norm: f32,
    em_to_ab: f32,
}

fn fonts() -> &'static [FontEntry; 8] {
    static FONTS: OnceLock<[FontEntry; 8]> = OnceLock::new();
    FONTS.get_or_init(|| {
        let make_bytes = |bytes: &'static [u8]| {
            let rb = Face::from_slice(bytes, 0).expect("valid TTF");
            let upem = rb.units_per_em().max(1) as f32;
            let ascent_norm = rb.ascender() as f32 / upem;
            let descent_norm = rb.descender() as f32 / upem;
            let ab = FontRef::try_from_slice(bytes).expect("valid ab_glyph TTF");
            let em_to_ab = ab.height_unscaled() / ab.units_per_em().unwrap_or(1000.0);
            FontEntry { rb, ab, upem, ascent_norm, descent_norm, em_to_ab }
        };
        [
            make_bytes(FONT_REG),
            make_bytes(FONT_MED),
            make_bytes(FONT_SEMI),
            make_bytes(FONT_BOLD),
            make_bytes(NUM_REG),
            make_bytes(NUM_MED),
            make_bytes(NUM_SEMI),
            make_bytes(NUM_BOLD),
        ]
    })
}

#[derive(Clone)]
struct ShapedGlyph {
    face_id: u8, // 0..4 HindSiliguri, 4..8 NotoSansBengali digits
    gid: u16,
    x_norm: f32,
    y_norm: f32,
}

#[derive(Clone)]
struct ShapedLine {
    glyphs: Vec<ShapedGlyph>,
    width_norm: f32,
    ascent_norm: f32,
    descent_norm: f32,
}

fn is_bn_digit(c: char) -> bool {
    matches!(c, '\u{09E6}'..='\u{09EF}')
}

fn is_bengali(c: char) -> bool {
    matches!(c, '\u{0980}'..='\u{09FF}')
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunKind {
    Latin,
    BnText,
    BnDigit,
}

fn shape_run(face_id: u8, text: &str, kind: RunKind, pen_x: &mut f32, glyphs: &mut Vec<ShapedGlyph>) {
    if text.is_empty() {
        return;
    }
    let f = &fonts()[face_id as usize];
    let mut buf = UnicodeBuffer::new();
    buf.push_str(text);
    buf.set_direction(rustybuzz::Direction::LeftToRight);
    buf.set_script(match kind {
        RunKind::Latin => rustybuzz::script::LATIN,
        RunKind::BnText | RunKind::BnDigit => rustybuzz::script::BENGALI,
    });
    let out = rustybuzz::shape(&f.rb, &[], buf);
    let inv = 1.0 / f.upem;
    for (info, pos) in out.glyph_infos().iter().zip(out.glyph_positions().iter()) {
        glyphs.push(ShapedGlyph {
            face_id,
            gid: info.glyph_id as u16,
            x_norm: *pen_x + pos.x_offset as f32 * inv,
            y_norm: pos.y_offset as f32 * inv,
        });
        *pen_x += pos.x_advance as f32 * inv;
    }
}

fn shape_uncached(weight: Weight, text: &str) -> ShapedLine {
    let base_id = weight.idx() as u8;
    let f = &fonts()[base_id as usize];
    let mut glyphs = Vec::with_capacity(text.len());
    let mut pen_x = 0.0f32;

    // Split runs cleanly: Bengali digits (০-৯) use crisp NotoSansBengali;
    // Bengali text uses HindSiliguri with BENGALI shaper; Latin/punctuation use HindSiliguri with LATIN shaper.
    let mut run_start = 0usize;
    let mut cur_kind: Option<RunKind> = None;
    for (idx, ch) in text.char_indices() {
        let ch_kind = if is_bn_digit(ch) {
            Some(RunKind::BnDigit)
        } else if is_bengali(ch) {
            Some(RunKind::BnText)
        } else if ch.is_ascii_alphanumeric() {
            Some(RunKind::Latin)
        } else if matches!(ch, ',' | '.' | ':' | ' ' | '-' | '+' | '%' | '/' | '(' | ')') && cur_kind == Some(RunKind::BnDigit) {
            // Keep punctuation on HindSiliguri (NotoSansBengali lacks ASCII punctuation/symbols)
            Some(RunKind::Latin)
        } else {
            None
        };
        if let Some(k) = ch_kind {
            if let Some(ck) = cur_kind {
                if ck != k {
                    let fid = if ck == RunKind::BnDigit { base_id + 4 } else { base_id };
                    shape_run(fid, &text[run_start..idx], ck, &mut pen_x, &mut glyphs);
                    run_start = idx;
                    cur_kind = Some(k);
                }
            } else {
                cur_kind = Some(k);
            }
        }
    }
    let final_k = cur_kind.unwrap_or(RunKind::Latin);
    let fid = if final_k == RunKind::BnDigit { base_id + 4 } else { base_id };
    shape_run(fid, &text[run_start..], final_k, &mut pen_x, &mut glyphs);

    ShapedLine {
        glyphs,
        width_norm: pen_x,
        ascent_norm: f.ascent_norm,
        descent_norm: f.descent_norm,
    }
}

#[derive(Clone, Copy)]
struct AtlasSlot {
    uv: Rect,
    off_x: f32,
    off_y: f32,
    w: f32,
    h: f32,
    scale_px: f32,
}

/// 60fps partial-update GPU glyph atlas.
/// Uploads ONLY tiny (~2 KB) single-glyph rectangles via `set_partial` instead of re-uploading the whole texture!
struct GlyphAtlas {
    size: usize,
    cursor_x: usize,
    cursor_y: usize,
    row_h: usize,
    slots: HashMap<(u8, u16, u16), Option<AtlasSlot>>,
    shape_cache: HashMap<(u8, String), ShapedLine>,
    pending_patches: Vec<([usize; 2], ColorImage)>,
    texture: Option<TextureHandle>,
    needs_clear: bool,
}

impl GlyphAtlas {
    fn new(size: usize) -> Self {
        Self {
            size,
            cursor_x: 1,
            cursor_y: 1,
            row_h: 0,
            slots: HashMap::with_capacity(512),
            shape_cache: HashMap::with_capacity(256),
            pending_patches: Vec::with_capacity(32),
            texture: None,
            needs_clear: true,
        }
    }

    fn reset_atlas(&mut self) {
        self.cursor_x = 1;
        self.cursor_y = 1;
        self.row_h = 0;
        self.slots.clear();
        self.pending_patches.clear();
        self.needs_clear = true;
    }

    fn get_or_shape(&mut self, weight: Weight, text: &str) -> ShapedLine {
        let key = (weight.idx() as u8, text.to_owned());
        if let Some(s) = self.shape_cache.get(&key) {
            return s.clone();
        }
        if self.shape_cache.len() > 2048 {
            self.shape_cache.clear();
        }
        let shaped = shape_uncached(weight, text);
        self.shape_cache.insert(key, shaped.clone());
        shaped
    }

    fn ensure_glyph(&mut self, face_id: u8, px_bucket: u16, gid: u16) -> Option<AtlasSlot> {
        let key = (face_id, px_bucket, gid);
        if let Some(&slot) = self.slots.get(&key) {
            return slot;
        }

        let fe = &fonts()[face_id as usize];
        let px_per_em = px_bucket as f32;
        let scaled = fe.ab.as_scaled(px_per_em * fe.em_to_ab);
        let glyph = Glyph {
            id: GlyphId(gid),
            scale: scaled.scale(),
            position: point(0.0, 0.0),
        };

        let Some(outlined) = fe.ab.outline_glyph(glyph) else {
            self.slots.insert(key, None);
            return None;
        };

        let bounds = outlined.px_bounds();
        let gw = bounds.width().ceil().max(0.0) as usize;
        let gh = bounds.height().ceil().max(0.0) as usize;
        if gw == 0 || gh == 0 || gw + 4 >= self.size || gh + 4 >= self.size {
            self.slots.insert(key, None);
            return None;
        }

        if self.cursor_x + gw + 2 > self.size {
            self.cursor_x = 1;
            self.cursor_y += self.row_h + 2;
            self.row_h = 0;
        }
        if self.cursor_y + gh + 2 > self.size {
            self.reset_atlas();
        }

        let ox = self.cursor_x;
        let oy = self.cursor_y;
        self.cursor_x += gw + 2;
        if gh > self.row_h {
            self.row_h = gh;
        }

        // Rasterize ONLY the tiny glyph bounding box!
        let mut sub_pixels = vec![Color32::TRANSPARENT; gw * gh];
        outlined.draw(|gx, gy, cov| {
            let px = gx as usize;
            let py = gy as usize;
            if px < gw && py < gh {
                let a = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
                sub_pixels[py * gw + px] = Color32::from_rgba_premultiplied(a, a, a, a);
            }
        });
        self.pending_patches.push((
            [ox, oy],
            ColorImage {
                size: [gw, gh],
                pixels: sub_pixels,
            },
        ));

        let inv_s = 1.0 / self.size as f32;
        let slot = AtlasSlot {
            uv: Rect::from_min_max(
                pos2(ox as f32 * inv_s, oy as f32 * inv_s),
                pos2((ox + gw) as f32 * inv_s, (oy + gh) as f32 * inv_s),
            ),
            off_x: bounds.min.x,
            off_y: bounds.min.y,
            w: gw as f32,
            h: gh as f32,
            scale_px: px_per_em,
        };
        self.slots.insert(key, Some(slot));
        Some(slot)
    }

    fn flush(&mut self, ctx: &Context) -> egui::TextureId {
        if self.texture.is_none() || self.needs_clear {
            let blank = ColorImage::new([self.size, self.size], Color32::TRANSPARENT);
            if let Some(tex) = &mut self.texture {
                tex.set(blank, TextureOptions::LINEAR);
            } else {
                self.texture = Some(ctx.load_texture("khoroch_bn_atlas", blank, TextureOptions::LINEAR));
            }
            self.needs_clear = false;
        }
        let tex = self.texture.as_mut().unwrap();
        if !self.pending_patches.is_empty() {
            for (pos, img) in self.pending_patches.drain(..) {
                tex.set_partial(pos, img, TextureOptions::LINEAR);
            }
        }
        tex.id()
    }
}

static ATLAS: OnceLock<Mutex<GlyphAtlas>> = OnceLock::new();

fn atlas() -> &'static Mutex<GlyphAtlas> {
    ATLAS.get_or_init(|| Mutex::new(GlyphAtlas::new(1024)))
}

/// Ensures GPU texture exists and uploads only tiny newly-rasterized glyph patches (~2 KB each).
pub fn flush_atlas(ctx: &Context) {
    let mut a = atlas().lock();
    let had_work = a.texture.is_none() || a.needs_clear || !a.pending_patches.is_empty();
    if had_work {
        let _ = a.flush(ctx);
    }
}

/// Measures width of a shaped Bengali/mixed string in logical dp.
pub fn measure_width(text: &str, size_dp: f32, weight: Weight) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut a = atlas().lock();
    a.get_or_shape(weight, text).width_norm * size_dp
}

/// Truncates cleanly with ellipsis (`…`) to fit `max_width_dp`.
pub fn truncate_to_width(text: &str, size_dp: f32, weight: Weight, max_width_dp: f32) -> String {
    if measure_width(text, size_dp, weight) <= max_width_dp {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let cand: String = chars[..mid].iter().collect::<String>() + "…";
        if measure_width(&cand, size_dp, weight) <= max_width_dp {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        "…".to_string()
    } else {
        chars[..lo].iter().collect::<String>() + "…"
    }
}

pub fn draw_text(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    size_dp: f32,
    weight: Weight,
    color: Color32,
) -> Rect {
    if text.is_empty() || color.a() == 0 {
        return Rect::from_min_size(pos, egui::Vec2::ZERO);
    }

    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point().clamp(1.0, 4.0);
    // Bucket to nearest 4px multiple so cache hit rate stays super high across screen!
    let raw_px = (size_dp * ppp).round().max(12.0) as u16;
    let px_bucket = ((raw_px + 3) & !3).min(180);

    let mut a = atlas().lock();
    let shaped = a.get_or_shape(weight, text);
    let width_dp = shaped.width_norm * size_dp;
    let ascent_dp = shaped.ascent_norm * size_dp;
    let descent_dp = shaped.descent_norm * size_dp;
    let visual_h = size_dp * 0.72;

    let origin_x = match align.x() {
        egui::Align::LEFT => pos.x,
        egui::Align::Center => pos.x - width_dp * 0.5,
        egui::Align::RIGHT => pos.x - width_dp,
    };
    let baseline_y = match align.y() {
        egui::Align::TOP => pos.y + ascent_dp * 0.85,
        egui::Align::Center => pos.y + visual_h * 0.42,
        egui::Align::BOTTOM => pos.y + descent_dp * 0.4,
    };
    let top_y = baseline_y - ascent_dp;
    let height_dp = ascent_dp - descent_dp;

    let mut slots: Vec<(f32, f32, AtlasSlot)> = Vec::with_capacity(shaped.glyphs.len());
    for g in &shaped.glyphs {
        if let Some(slot) = a.ensure_glyph(g.face_id, px_bucket, g.gid) {
            slots.push((g.x_norm, g.y_norm, slot));
        }
    }
    let tex_id = a.flush(ctx);
    drop(a);

    if !slots.is_empty() {
        let mut mesh = egui::epaint::Mesh::with_texture(tex_id);
        for (x_norm, y_norm, slot) in slots {
            let dp_per_px = size_dp / slot.scale_px;
            let gx = origin_x + x_norm * size_dp + slot.off_x * dp_per_px;
            let gy = baseline_y - y_norm * size_dp + slot.off_y * dp_per_px;
            let gw = slot.w * dp_per_px;
            let gh = slot.h * dp_per_px;
            mesh.add_rect_with_uv(Rect::from_min_size(pos2(gx, gy), egui::vec2(gw, gh)), slot.uv, color);
        }
        painter.add(mesh);
    }

    Rect::from_min_size(pos2(origin_x, top_y), egui::vec2(width_dp, height_dp))
}

pub fn draw_text_clipped(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    size_dp: f32,
    weight: Weight,
    color: Color32,
    max_width_dp: f32,
) -> Rect {
    let fitted = truncate_to_width(text, size_dp, weight, max_width_dp);
    draw_text(painter, pos, align, &fitted, size_dp, weight, color)
}
