//! Application state, the camera, and the per-frame update and draw.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::trivially_copy_pass_by_ref,
    reason = "Framebuffer dimensions and pointer coordinates are bounded by the active viewport; small geometry values are copied by the renderer API."
)]

use macroquad::miniquad::date;
use macroquad::prelude::*;

use crate::book::flip::{self, Flip, Page, Spread};
use crate::model::content::Content;
use crate::model::entry::Entry;
use crate::model::paging::{PER_PAGE, Pager};
use crate::scene::camera::{Camera, Shot, Stage, screen_to_book};
use crate::scene::paper::Paper;
use crate::scene::props;
use crate::ui::layout::{self, Layout};
use crate::ui::nav;
use crate::ui::page::{self, IndexView};
use crate::ui::rows;
use crate::ui::text::SUPERSAMPLE;
use crate::util::calendar;
use crate::util::rng::Rng;

use crate::browser::{arm_article_popup, cancel_article_popup, open_article};

/// Stands in for "fully revealed" on pages that must not animate.
const FROZEN: f64 = 1.0e9;
/// A pointer position far away, used when nothing should react to the mouse.
const NOWHERE: Vec2 = Vec2::new(-1.0e6, -1.0e6);
/// The room colour behind the table.
const ROOM: Color = Color {
    r: 0.10,
    g: 0.075,
    b: 0.06,
    a: 1.0,
};

/// Something the reader did on the page.
#[derive(Debug)]
enum Action {
    /// Turn to another index page.
    Page(usize),
    /// Open an article URL in a new browser tab.
    OpenUrl(String),
}

/// Render textures for a turn, sized to one page: `[leaf right face, leaf left face,
/// under left, under right]`.
struct Targets {
    w: u32,
    h: u32,
    faces: [RenderTarget; 4],
}

/// The whole book.
pub struct Notes {
    /// Newest first.
    entries: Vec<Entry>,
    epigraphs: &'static [&'static str],
    /// Index pagination; its page is the index page on the right.
    pager: Pager,
    /// Index of the epigraph on the masthead.
    motto: usize,
    rng: Rng,
    year: i64,
    font: Option<Font>,
    paper: Paper,
    flip: Option<Flip>,
    /// Clock time from which a newly revealed page's rows fade in.
    fade_origin: f64,
    /// Created on the first page turn, and again if the page size changes.
    targets: Option<Targets>,
    camera: Camera,
}

impl Notes {
    /// Builds the book from the embedded content. Call once a macroquad context exists.
    pub fn new(font: Option<Font>) -> Self {
        let Content {
            mut articles,
            epigraphs,
        } = Content::load();
        // Zero-padded sequence numbers sort lexically in article order.
        articles.sort_by(|a, b| b.href.cmp(&a.href));
        let entries = articles;

        let clock = date::now();
        let mut rng = Rng::new(clock.to_bits());
        let motto = rng.below(epigraphs.len());
        Self {
            pager: Pager::new(PER_PAGE, entries.len()),
            entries,
            epigraphs,
            motto,
            rng,
            year: calendar::current_year(clock),
            font,
            paper: Paper::new(),
            flip: None,
            fade_origin: 0.0,
            targets: None,
            camera: Camera::new(),
        }
    }

    /// Advances input and draws one frame.
    pub fn frame(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let size = vec2(w, h);
        let now = get_time();
        let lay = layout::compute(w, h);
        let stage = Stage::new(lay.cover.center());

        // The pointer, in book pixels, from the camera as it is now.
        let (mx, my) = mouse_position();
        let pose = self.camera.pose(now);
        let book_mouse = screen_to_book(pose, vec2(mx, my), size, stage).unwrap_or(NOWHERE);
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let settled = !self.camera.moving(now) && !self.flipping(now);

        // Only pre-open a browser tab while the pointer is over an article row.
        // This keeps ordinary clicks (pagination and blank space) from creating
        // and immediately closing a temporary tab.
        let article_hovered = settled
            && self.camera.shot() == Shot::Reading
            && lay.cover.contains(book_mouse)
            && self.article_row_at(&lay, book_mouse).is_some();
        arm_article_popup(article_hovered);

        self.handle_keys(now);

        // Clicks. Outside the reading shot, a click on the book moves the camera in;
        // inside it, clicks act on the pages.
        if clicked {
            if settled {
                match self.camera.shot() {
                    Shot::Table => {
                        if lay.cover.contains(book_mouse) {
                            self.camera.go(Shot::Reading, now);
                        }
                    }
                    Shot::Reading => {
                        if lay.cover.contains(book_mouse) {
                            if let Some(action) = self.hit_pages(&lay, book_mouse) {
                                self.apply(action, now);
                            }
                        } else {
                            self.camera.go(Shot::Table, now);
                        }
                    }
                }
            }
            // Any blank tab pre-opened by the host's mousedown handler is
            // consumed by OpenUrl or closed for every other kind of click.
            cancel_article_popup();
        }

        // Draw: the pages into textures (flat), then the scene in 3D.
        let hover = if settled { book_mouse } else { NOWHERE };
        let (faces, flip) = self.render_pages(&lay, now, hover);

        clear_background(ROOM);
        set_camera(&self.camera.pose(now).to_camera());
        self.draw_scene(&stage, &lay, &faces, flip, now);
        set_default_camera();
    }

    /// Whether a page turn is still running at `now`.
    fn flipping(&self, now: f64) -> bool {
        self.flip.is_some_and(|f| !f.done(now))
    }

    /// The current masthead and index-page spread.
    fn spread(&self) -> Spread {
        Spread {
            left: Page::Masthead(self.motto),
            right: Page::Index(self.pager.page()),
        }
    }

    /// Arrow keys paginate; Escape and T control the camera distance.
    fn handle_keys(&mut self, now: f64) {
        if is_key_pressed(KeyCode::Escape) {
            self.camera.go(Shot::Table, now);
        }
        if is_key_pressed(KeyCode::T) {
            let next = match self.camera.shot() {
                Shot::Table => Shot::Reading,
                Shot::Reading => Shot::Table,
            };
            self.camera.go(next, now);
        }

        let page = self.pager.page();
        if is_key_pressed(KeyCode::Right) && self.pager.has_next() {
            self.turn_to(page + 1, true, now);
        }
        if is_key_pressed(KeyCode::Left) && self.pager.has_prev() {
            self.turn_to(page - 1, false, now);
        }
    }

    /// Carries out something the reader did on the page.
    fn apply(&mut self, action: Action, now: f64) {
        match action {
            Action::Page(page) => {
                let forward = page > self.pager.page();
                self.turn_to(page, forward, now);
            }
            Action::OpenUrl(url) => open_article(&url),
        }
    }

    /// Starts a page turn, unless one is already running or the page is invalid.
    fn turn_to(&mut self, page: usize, forward: bool, now: f64) {
        if self.flipping(now) || page == self.pager.page() || page >= self.pager.count() {
            return;
        }

        let from = self.spread();
        self.pager.go(page);
        self.motto = self.rng.below(self.epigraphs.len());
        let to = self.spread();
        self.flip = Some(Flip::between(from, to, forward, now));
        self.fade_origin = now + flip::DURATION * 0.5;
    }

    /// Resolves a click to an article link or a numbered page selector.
    fn hit_pages(&self, lay: &Layout, mouse: Vec2) -> Option<Action> {
        if let Some(index) = self.article_row_at(lay, mouse) {
            let url = self.entries[index].href.trim();
            if !url.is_empty() {
                return Some(Action::OpenUrl(url.to_owned()));
            }
        }

        nav::page_at(lay.nav, self.pager.page(), self.pager.count(), mouse).map(Action::Page)
    }

    /// Returns the global entry index under the pointer, if it is over a row.
    fn article_row_at(&self, lay: &Layout, mouse: Vec2) -> Option<usize> {
        let range = self.pager.range_for(self.pager.page());
        let row_h = layout::row_height(lay.right.h);
        rows::row_at(page::rows_rect(lay.right, row_h), row_h, range.len(), mouse)
            .map(|row| range.start + row)
    }

    /// Render textures for a turn, created or resized as needed.
    fn targets(&mut self, w: u32, h: u32) -> [RenderTarget; 4] {
        let targets = match self.targets.take() {
            Some(t) if t.w == w && t.h == h => t,
            _ => Targets {
                w,
                h,
                faces: std::array::from_fn(|_| {
                    let rt = render_target(w, h);
                    rt.texture.set_filter(FilterMode::Linear);
                    rt
                }),
            },
        };
        let faces = targets.faces.clone();
        self.targets = Some(targets);
        faces
    }

    /// Paints the pages that are visible now into textures. Returns the four
    /// textures (see [`Targets`]) and the turn in progress, if any.
    fn render_pages(
        &mut self,
        lay: &Layout,
        now: f64,
        hover: Vec2,
    ) -> ([RenderTarget; 4], Option<Flip>) {
        let (w, h) = (lay.right.w, lay.right.h);
        let faces = self.targets((w * SUPERSAMPLE) as u32, (h * SUPERSAMPLE) as u32);
        let local = Rect::new(0.0, 0.0, w, h);
        let flip = self.flip.filter(|f| !f.done(now));

        match flip {
            None => {
                let spread = self.spread();
                let elapsed = now - self.fade_origin;
                self.render_page(&faces[2], spread.left, false, elapsed, hover, local);
                self.render_page(&faces[3], spread.right, true, elapsed, hover, local);
            }
            Some(f) => {
                // Only the page being revealed fades its rows in; the rest are settled.
                let elapsed_of = |page: Page| {
                    if f.reveal == Some(page) {
                        now - self.fade_origin
                    } else {
                        FROZEN
                    }
                };
                self.render_page(
                    &faces[0],
                    f.right_face,
                    true,
                    elapsed_of(f.right_face),
                    NOWHERE,
                    local,
                );
                self.render_page(
                    &faces[1],
                    f.left_face,
                    false,
                    elapsed_of(f.left_face),
                    NOWHERE,
                    local,
                );
                self.render_page(
                    &faces[2],
                    f.under_left,
                    false,
                    elapsed_of(f.under_left),
                    NOWHERE,
                    local,
                );
                self.render_page(
                    &faces[3],
                    f.under_right,
                    true,
                    elapsed_of(f.under_right),
                    NOWHERE,
                    local,
                );
            }
        }
        (faces, flip)
    }

    /// Paints one page's paper and printed content into `target`.
    fn render_page(
        &self,
        target: &RenderTarget,
        page: Page,
        is_right: bool,
        elapsed: f64,
        mouse: Vec2,
        local: Rect,
    ) {
        let mut camera = Camera2D::from_display_rect(local);
        camera.render_target = Some(target.clone());
        set_camera(&camera);
        clear_background(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        });
        self.draw_page(page, local, is_right, elapsed, mouse);
        set_default_camera();
    }

    /// Paints one page's paper and printed content.
    fn draw_page(&self, page: Page, rect: Rect, is_right: bool, elapsed: f64, mouse: Vec2) {
        self.paper.draw_face(rect, is_right);
        let font = self.font.as_ref();
        match page {
            Page::Masthead(motto) => {
                let epigraph = self.epigraphs.get(motto).copied().unwrap_or("");
                page::masthead(rect, font, epigraph, self.entries.len(), self.year);
            }
            Page::Index(index_page) => {
                let range = self.pager.range_for(index_page);
                let view = IndexView {
                    font,
                    rect,
                    entries: &self.entries[range],
                    page_no: index_page + 1,
                    page_count: self.pager.count(),
                    row_h: layout::row_height(rect.h),
                    elapsed,
                };
                page::index(&view, mouse);
            }
        }
    }

    /// Places the table, the book and the turning leaf in 3D, in that order.
    fn draw_scene(
        &self,
        stage: &Stage,
        lay: &Layout,
        faces: &[RenderTarget; 4],
        flip: Option<Flip>,
        now: f64,
    ) {
        self.paper.draw_table();
        props::draw();
        self.paper.draw_cover(stage, lay.cover);
        self.paper.draw_page(stage, &faces[2].texture, lay.left);
        self.paper.draw_page(stage, &faces[3].texture, lay.right);
        self.paper
            .draw_gutter(stage, lay.right.x, lay.right.y, lay.right.h);
        if let Some(f) = flip {
            self.paper.draw_leaf(
                stage,
                lay.right,
                f.angle(now),
                &faces[0].texture,
                &faces[1].texture,
            );
        }
    }
}
