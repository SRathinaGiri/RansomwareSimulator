use crate::{
    desktop,
    impact::Impact,
    simulation::{Method, Phase, Simulation},
    ui,
};
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, Key, ViewportCommand};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Live,
    RedFlags,
    Impact,
    Lessons,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Window {
    None,
    Mail,
    Sheet,
    Explorer,
}

pub struct App {
    pub(crate) demo: Simulation,
    pub(crate) impact: Impact,
    pub(crate) page: Page,
    pub(crate) window: Window,
    pub(crate) macros_enabled: bool,
    pub(crate) macro_error: bool,
    pub(crate) note_open: bool,
    pub(crate) folder: usize,
    pub(crate) selected: Option<usize>,
    pub(crate) technical: bool,
    pub(crate) bar: bool,
    pub(crate) speed: f64,
    pub(crate) full_screen: bool,
    placing: bool,
    pub(crate) dark: bool,
    pub(crate) presenter: String,
    pub(crate) previous: Instant,
    /// Time spent in the current simulation phase.
    pub(crate) phase_time: Duration,
}

impl Default for App {
    fn default() -> Self {
        Self {
            demo: Simulation::default(),
            impact: Impact::default(),
            page: Page::Live,
            window: Window::None,
            macros_enabled: false,
            macro_error: false,
            note_open: true,
            folder: 0,
            selected: None,
            technical: false,
            bar: true,
            speed: 1.,
            full_screen: false,
            placing: false,
            dark: false,
            presenter: "CA S. Rathinagiri".into(),
            previous: Instant::now(),
            phase_time: Duration::ZERO,
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_fonts(fonts());
        cc.egui_ctx.set_theme(egui::Theme::Light);
        Self::default()
    }

    /// Covers the monitor with a borderless window. The usual full-screen mode
    /// is avoided because some graphics drivers stop updating the picture on
    /// screen captures and shared displays. One extra pixel row prevents that.
    pub(crate) fn set_full_screen(&mut self, ctx: &egui::Context, value: bool) {
        if value == self.full_screen {
            return;
        }
        self.full_screen = value;
        self.bar = !value;
        self.placing = value;
        if !value {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        }
        // Maximising first tells us which monitor the window is on.
        ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
    }

    fn place_full_screen(&mut self, ctx: &egui::Context) {
        let (outer, inner, monitor) = ctx.input(|input| {
            let view = input.viewport();
            let ready = view.maximized == Some(true);
            (
                view.outer_rect.filter(|_| ready),
                view.inner_rect,
                view.monitor_size,
            )
        });
        let (Some(outer), Some(inner), Some(monitor)) = (outer, inner, monitor) else {
            return;
        };
        self.placing = false;
        // A maximised window hides equally wide borders beyond the left and top edges.
        let border = inner.min.x - outer.min.x;
        let origin = egui::pos2(inner.min.x, outer.min.y + border);
        let extra = egui::vec2(0., 1. / ctx.pixels_per_point());
        for command in [
            ViewportCommand::Decorations(false),
            ViewportCommand::Maximized(false),
            ViewportCommand::OuterPosition(origin),
            ViewportCommand::InnerSize(monitor + extra),
        ] {
            ctx.send_viewport_cmd(command);
        }
    }

    pub(crate) fn reset(&mut self) {
        self.demo.reset();
        self.impact = Impact::default();
        self.page = Page::Live;
        self.window = Window::None;
        self.macros_enabled = false;
        self.macro_error = false;
        self.note_open = true;
        self.folder = 0;
        self.selected = None;
        self.technical = false;
        self.speed = 1.;
        self.phase_time = Duration::ZERO;
    }

    pub(crate) fn run_macro(&mut self) {
        if self.macros_enabled {
            self.demo.start();
        } else {
            self.macro_error = true;
        }
    }

    pub(crate) fn recover(&mut self, method: Method) {
        self.demo.recover(method);
        self.window = Window::Explorer;
        self.page = Page::Live;
        self.selected = None;
    }

    /// Performs whatever the audience expects to happen next.
    pub(crate) fn next(&mut self) {
        match (self.page, self.demo.phase()) {
            (Page::Live, Phase::Ready) => match self.window {
                Window::Sheet if self.macros_enabled => self.run_macro(),
                Window::Sheet => {
                    self.macros_enabled = true;
                    self.macro_error = false;
                }
                Window::Mail => self.window = Window::Sheet,
                _ => self.window = Window::Mail,
            },
            (Page::Live, Phase::Ransom) if self.note_open => {
                self.note_open = false;
                self.window = Window::Explorer;
            }
            (Page::Live, Phase::Ransom) => self.recover(Method::Backup),
            (Page::Live, Phase::Restored) => self.page = Page::RedFlags,
            (Page::RedFlags, _) => self.page = Page::Impact,
            (Page::Impact, _) => self.page = Page::Lessons,
            _ => {}
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let pressed = |key| ctx.input(|input| input.key_pressed(key));
        if pressed(Key::Escape) {
            self.set_full_screen(ctx, false);
        }
        if pressed(Key::F11) {
            self.set_full_screen(ctx, !self.full_screen);
        }
        if pressed(Key::F1) {
            self.bar = !self.bar;
        }
        if pressed(Key::F2) || pressed(Key::PageDown) {
            self.next();
        }
        if pressed(Key::F3) {
            self.technical = !self.technical;
        }
        if pressed(Key::F4) && !ctx.input(|input| input.modifiers.alt) {
            self.demo.set_paused(!self.demo.paused());
        }
        if pressed(Key::F9) {
            self.reset();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Lay everything out on a virtual 800-point-high screen, so text is
        // equally readable on a laptop and on a projector.
        let screen = ctx.screen_rect().size() * ctx.zoom_factor();
        let zoom = (screen.y / 800.).min(screen.x / 1280.).clamp(0.4, 4.);
        if (zoom - ctx.zoom_factor()).abs() > 0.005 {
            ctx.set_zoom_factor(zoom);
        }

        let now = Instant::now();
        let elapsed = now.duration_since(self.previous);
        self.previous = now;
        if self.placing {
            self.place_full_screen(ctx);
        }
        self.frame(ctx, elapsed);
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

impl App {
    fn frame(&mut self, ctx: &egui::Context, elapsed: Duration) {
        let before = self.demo.phase();
        self.demo.tick(elapsed, self.speed);
        self.keys(ctx);
        ui::show(self, ctx);
        if self.demo.phase() == before {
            self.phase_time += elapsed;
        } else {
            self.phase_time = Duration::ZERO;
            if self.demo.phase() == Phase::Ransom {
                self.folder = 0;
                self.note_open = true;
                self.page = Page::Live;
            }
        }
    }
}

/// Uses the fonts already installed with Windows, read-only, so the desktop
/// looks familiar. Falls back to the built-in font when they are missing.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (family, files) in [
        (FontFamily::Proportional, &["segoeui.ttf"][..]),
        (FontFamily::Monospace, &["consola.ttf"][..]),
        (desktop::bold(), &["seguisb.ttf", "segoeuib.ttf"][..]),
        (desktop::icons(), &["SegoeIcons.ttf", "segmdl2.ttf"][..]),
    ] {
        let list = fonts
            .families
            .entry(family)
            .or_insert_with(|| fallback.clone());
        for file in files {
            if let Ok(bytes) = std::fs::read(format!(r"C:\Windows\Fonts\{file}")) {
                fonts
                    .font_data
                    .insert((*file).into(), Arc::new(FontData::from_owned(bytes)));
                list.insert(0, (*file).into());
                break;
            }
        }
    }
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    struct Stage {
        app: App,
        ctx: egui::Context,
        texts: Vec<(String, Pos2)>,
    }

    impl Stage {
        fn new() -> Self {
            let ctx = egui::Context::default();
            ctx.set_fonts(fonts());
            let mut stage = Self {
                app: App::default(),
                ctx,
                texts: Vec::new(),
            };
            stage.run(0., vec![]);
            stage.run(0., vec![]);
            stage
        }
        fn run(&mut self, seconds: f32, events: Vec<Event>) {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1422., 800.))),
                events,
                ..Default::default()
            };
            let app = &mut self.app;
            let output = self.ctx.run(input, |ctx| {
                app.frame(ctx, Duration::from_secs_f32(seconds));
            });
            self.texts = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Text(text) => Some((
                        text.galley.text().to_owned(),
                        text.visual_bounding_rect().center(),
                    )),
                    _ => None,
                })
                .collect();
        }
        fn sees(&self, wanted: &str) -> bool {
            self.texts.iter().any(|(text, _)| text.contains(wanted))
        }
        /// Clicks the topmost text containing `wanted`.
        fn click(&mut self, wanted: &str) {
            let pos = self
                .texts
                .iter()
                .rev()
                .find(|(text, _)| text.contains(wanted))
                .unwrap_or_else(|| panic!("“{wanted}” is not on screen"))
                .1;
            self.run(0., vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                let event = Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                self.run(0., vec![event]);
            }
            self.run(0., vec![]);
        }
    }

    #[test]
    fn mouse_story_from_mail_to_recovery() {
        for (button, method_text) in [
            ("Restore from backup", "offline backup"),
            ("Recover with key", "Decrypting with the key"),
        ] {
            let mut stage = Stage::new();
            assert!(!stage.sees("Mail  ·  now"));
            stage.run(3., vec![]);
            stage.run(0., vec![]);
            stage.click("GST Compliance Cell");
            stage.click("GST_Reconciliation_FY2026-27.xlsm");
            stage.click("Click me for GST Reconciliation");
            assert!(stage.sees("Cannot run this macro"));
            assert_eq!(stage.app.demo.phase(), Phase::Ready);
            stage.click("OK");
            stage.click("Enable Content");
            assert!(!stage.sees("SECURITY WARNING"));
            stage.click("Click me for GST Reconciliation");
            assert_eq!(stage.app.demo.phase(), Phase::Attack);
            stage.run(4.5, vec![]);
            stage.run(0., vec![]);
            assert!(stage.sees(".locked"));
            stage.run(5.6, vec![]);
            stage.run(2., vec![]);
            stage.run(0., vec![]);
            assert!(stage.sees("Your files have been encrypted"));
            assert!(stage.sees("Awareness simulation"));
            stage.click("Check my files");
            stage.click("Trial Balance FY 2025-26.xlsx.locked");
            assert!(stage.sees("Cannot open"));
            stage.click("README_RESTORE_FILES.txt");
            assert!(stage.sees("Your files have been encrypted"));
            stage.click(button);
            assert!(stage.sees(method_text));
            stage.run(5., vec![]);
            stage.run(0., vec![]);
            assert!(stage.sees("Recovery complete"));
            stage.click("Reset (F9)");
            assert_eq!(stage.app.demo.phase(), Phase::Ready);
        }
    }

    #[test]
    fn next_step_key_walks_the_whole_talk() {
        let mut stage = Stage::new();
        let next = |stage: &mut Stage| {
            let event = Event::Key {
                key: Key::F2,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            stage.run(0., vec![event]);
            stage.run(0., vec![]);
        };
        for _ in 0..4 {
            next(&mut stage);
        }
        assert_eq!(stage.app.demo.phase(), Phase::Attack);
        stage.run(11., vec![]);
        next(&mut stage);
        assert!(!stage.app.note_open);
        next(&mut stage);
        stage.run(5., vec![]);
        assert_eq!(stage.app.demo.phase(), Phase::Restored);
        for expected in ["Six moments", "cost the firm", "Controls and audit lessons"] {
            next(&mut stage);
            assert!(stage.sees(expected), "{expected}");
        }
    }
}
