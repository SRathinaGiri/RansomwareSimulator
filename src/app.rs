use crate::{
    impact::Impact,
    simulation::{Phase, Simulation},
    ui,
};
use eframe::egui;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Explorer,
    Ransom,
    Impact,
    Lessons,
}

pub struct App {
    pub(crate) demo: Simulation,
    pub(crate) impact: Impact,
    pub(crate) page: Page,
    pub(crate) selected: usize,
    pub(crate) technical: bool,
    pub(crate) speed: f64,
    pub(crate) full_screen: bool,
    pub(crate) dark: bool,
    pub(crate) presenter: String,
    pub(crate) previous: Instant,
}
impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_zoom_factor(1.24);
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Self {
            demo: Simulation::default(),
            impact: Impact::default(),
            page: Page::Explorer,
            selected: 0,
            technical: false,
            speed: 1.,
            full_screen: false,
            dark: true,
            presenter: "CA S. Rathinagiri".into(),
            previous: Instant::now(),
        }
    }
    pub(crate) fn set_full_screen(&mut self, ctx: &egui::Context, value: bool) {
        self.full_screen = value;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(value));
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let now = Instant::now();
        let before = self.demo.phase();
        self.demo
            .tick(now.duration_since(self.previous), self.speed);
        self.previous = now;
        if before == Phase::Attack && self.demo.phase() == Phase::Ransom {
            self.page = Page::Ransom;
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.set_full_screen(ctx, false);
        }
        ui::show(self, ctx);
        match self.demo.phase() {
            Phase::Attack | Phase::Recover if !self.demo.paused() => {
                ctx.request_repaint_after(std::time::Duration::from_millis(16))
            }
            Phase::Ransom => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            _ => {}
        }
    }
}
