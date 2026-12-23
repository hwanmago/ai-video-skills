//! Glyph-level type: shaped lines drawn as outlines, so each letter can be moved,
//! scaled and faded on its own. Outlines never snap to pixels, so nothing jitters.
use skia_safe::font_arguments::{variation_position::Coordinate, VariationPosition};
use skia_safe::shaper::run_handler::{Buffer, RunHandler, RunInfo};
use skia_safe::{Canvas, Font, FontArguments, FontMgr, FourByteTag, Paint, Path, Point, Shaper, Typeface};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight { Black, Bold }

pub struct Glyph {
    pub i: usize,
    pub x: f32,
    pub adv: f32,
    path: Path,
}
pub struct Line {
    pub glyphs: Vec<Glyph>,
    pub size: f32,
    pub width: f32,
}
/// Per-letter transform about the letter's optical centre.
#[derive(Clone, Copy)]
pub struct Gx { pub dx: f32, pub dy: f32, pub rot: f32, pub sx: f32, pub sy: f32, pub alpha: f32 }
impl Default for Gx {
    fn default() -> Self { Gx { dx: 0.0, dy: 0.0, rot: 0.0, sx: 1.0, sy: 1.0, alpha: 1.0 } }
}

impl Line {
    pub fn draw(&self, c: &Canvas, x: f32, y: f32, paint: &Paint) { self.draw_with(c, x, y, paint, |_| Gx::default()) }
    /// Centred on `cx`, with `y` as the baseline.
    pub fn draw_mid(&self, c: &Canvas, cx: f32, y: f32, paint: &Paint) { self.draw(c, cx - self.width * 0.5, y, paint) }
    pub fn draw_with(&self, c: &Canvas, x: f32, y: f32, paint: &Paint, f: impl Fn(&Glyph) -> Gx) {
        for g in &self.glyphs {
            let t = f(g);
            if t.alpha <= 0.003 { continue; }
            let mut p = paint.clone();
            if t.alpha < 1.0 { p.set_alpha_f(p.alpha_f() * t.alpha); }
            let (cx, cy) = (g.adv * 0.5, -0.36 * self.size);
            c.save();
            c.translate((x + g.x + cx + t.dx, y + cy + t.dy));
            c.rotate(t.rot, None);
            c.scale((t.sx, t.sy));
            c.translate((-cx, -cy));
            c.draw_path(&g.path, &p);
            c.restore();
        }
    }
}

struct Collect { font: Option<Font>, glyphs: Vec<u16>, pos: Vec<Point>, run_glyphs: Vec<u16>, run_pos: Vec<Point>, pen: Point }
impl RunHandler for Collect {
    fn begin_line(&mut self) {}
    fn run_info(&mut self, _: &RunInfo) {}
    fn commit_run_info(&mut self) {}
    fn run_buffer(&mut self, info: &RunInfo) -> Buffer<'_> {
        self.font = Some(info.font.clone());
        self.run_glyphs = vec![0; info.glyph_count];
        self.run_pos = vec![Point::default(); info.glyph_count];
        let pen = self.pen;
        Buffer::new(&mut self.run_glyphs, &mut self.run_pos, pen)
    }
    fn commit_run_buffer(&mut self, info: &RunInfo) {
        self.glyphs.extend_from_slice(&self.run_glyphs);
        self.pos.extend_from_slice(&self.run_pos);
        self.pen.x += info.advance.x;
    }
    fn commit_line(&mut self) {}
}

pub struct Fonts {
    faces: [Typeface; 2],
    shaper: Shaper,
    cache: RefCell<HashMap<(Weight, u32, String), Rc<Line>>>,
}

impl Fonts {
    pub fn load(path: &str) -> Self {
        let data = std::fs::read(path).unwrap_or_else(|e| panic!("font {path}: {e}"));
        let base = FontMgr::new().new_from_data(skia_safe::Data::new_copy(&data), None).expect("parse font");
        // one variable file, two weights
        let at = |wght: f32| {
            let axis = |a: [char; 4], value: f32| Coordinate { axis: FourByteTag::from_chars(a[0], a[1], a[2], a[3]), value };
            let coords = [axis(['w', 'g', 'h', 't'], wght), axis(['o', 'p', 's', 'z'], 96.0), axis(['w', 'd', 't', 'h'], 100.0)];
            let args = FontArguments::new().set_variation_design_position(VariationPosition { coordinates: &coords });
            base.clone_with_arguments(&args).expect("font instance")
        };
        Fonts { faces: [at(800.0), at(700.0)], shaper: Shaper::new(None), cache: RefCell::new(HashMap::new()) }
    }
    /// Shaped line, cached, with display tracking (-2 % of the size).
    pub fn line(&self, w: Weight, size: f32, text: &str) -> Rc<Line> {
        let key = (w, size.to_bits(), text.to_string());
        if let Some(l) = self.cache.borrow().get(&key) { return l.clone(); }
        let face = self.faces[w as usize].clone();
        let mut font = Font::from_typeface(face, size);
        font.set_subpixel(true);
        font.set_linear_metrics(true);
        font.set_hinting(skia_safe::FontHinting::None);
        let mut h = Collect { font: None, glyphs: vec![], pos: vec![], run_glyphs: vec![], run_pos: vec![], pen: Point::default() };
        self.shaper.shape(text, &font, true, f32::MAX, &mut h);
        let run_font = h.font.clone().unwrap_or(font);
        let track = -0.02 * size;
        let n = h.glyphs.len();
        let mut glyphs = vec![];
        for k in 0..n {
            let next = if k + 1 < n { h.pos[k + 1].x } else { h.pen.x };
            glyphs.push(Glyph { i: k, x: h.pos[k].x + track * k as f32, adv: next - h.pos[k].x + track, path: run_font.get_path(h.glyphs[k]).unwrap_or_default() });
        }
        let width = h.pen.x + track * n.saturating_sub(1) as f32;
        let l = Rc::new(Line { glyphs, size, width });
        self.cache.borrow_mut().insert(key, l.clone());
        l
    }
    pub fn black(&self, size: f32, text: &str) -> Rc<Line> { self.line(Weight::Black, size, text) }
    pub fn bold(&self, size: f32, text: &str) -> Rc<Line> { self.line(Weight::Bold, size, text) }
}
