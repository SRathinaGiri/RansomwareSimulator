use crate::{
    app::{App, Page},
    desktop,
    education::{LESSONS, RED_FLAGS},
    impact::rupees,
    simulation::{Method, Phase},
};
use eframe::egui::{self, Button, Color32, FontId, RichText, Ui};

fn red(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(255, 113, 123)
    } else {
        Color32::from_rgb(160, 28, 45)
    }
}
fn green(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(109, 224, 171)
    } else {
        Color32::from_rgb(19, 104, 62)
    }
}
fn title(ui: &mut Ui, value: &str) {
    ui.label(RichText::new(value).font(FontId::new(32., desktop::bold())));
    ui.add_space(10.);
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if app.bar {
        egui::TopBottomPanel::top("presenter").show(ctx, |ui| {
            ui.add_space(4.);
            controls(app, ui);
            ui.add_space(4.);
        });
    }
    if app.page == Page::Live {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| desktop::show(app, ui));
        return;
    }
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.style_mut()
            .text_styles
            .iter_mut()
            .for_each(|(style, font)| {
                font.size = match style {
                    egui::TextStyle::Heading => 26.,
                    _ => 18.,
                };
            });
        egui::Frame::new().inner_margin(28.).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| match app.page {
                    Page::RedFlags => red_flags(ui),
                    Page::Impact => impact(app, ui),
                    _ => lessons(&app.presenter, ui),
                });
        });
    });
}

/// Presenter controls, hidden from the audience in full screen (F1 toggles).
fn controls(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let phase = app.demo.phase();
    let running = matches!(phase, Phase::Attack | Phase::Recover);
    ui.horizontal_wrapped(|ui| {
        if ui.button("Go live (F11)").clicked() {
            app.set_full_screen(&ctx, true);
        }
        if ui
            .add_enabled(
                !running && app.page != Page::Lessons,
                Button::new("Next step (F2)"),
            )
            .clicked()
        {
            app.next();
        }
        let label = if app.demo.paused() {
            "Resume (F4)"
        } else {
            "Pause (F4)"
        };
        if ui.add_enabled(running, Button::new(label)).clicked() {
            app.demo.set_paused(!app.demo.paused());
        }
        ui.checkbox(&mut app.technical, "Behind the scenes (F3)");
        for (label, method) in [
            ("Restore from backup", Method::Backup),
            ("Recover with key", Method::Key),
        ] {
            if ui
                .add_enabled(phase == Phase::Ransom, Button::new(label))
                .clicked()
            {
                app.recover(method);
            }
        }
        if ui.button("Reset (F9)").clicked() {
            app.reset();
        }
        if ui.button("Hide controls (F1)").clicked() {
            app.bar = false;
        }
        if ui.button(RichText::new("Exit").color(red(ui))).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut app.page, Page::Live, "Live demo");
        ui.selectable_value(&mut app.page, Page::RedFlags, "Red flags");
        ui.selectable_value(&mut app.page, Page::Impact, "Business impact");
        ui.selectable_value(&mut app.page, Page::Lessons, "Controls and audit");
        ui.separator();
        ui.add(
            egui::Slider::new(&mut app.speed, 0.25..=4.)
                .text("Speed ×")
                .fixed_decimals(2),
        );
        if ui
            .button(if app.dark {
                "Light theme"
            } else {
                "Dark theme"
            })
            .clicked()
        {
            app.dark = !app.dark;
            ctx.set_theme(if app.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
        }
        ui.label("Presenter");
        ui.add(egui::TextEdit::singleline(&mut app.presenter).desired_width(160.));
    });
}

fn red_flags(ui: &mut Ui) {
    title(ui, "Six moments when this attack could have been stopped");
    let bold = |value: &str| RichText::new(value).font(FontId::new(20., desktop::bold()));
    let (bad, good) = (red(ui), green(ui));
    for (index, (name, seen, action)) in RED_FLAGS.iter().enumerate() {
        ui.label(bold(&format!("{}.  {name}", index + 1)).color(bad));
        ui.label(*seen);
        ui.label(RichText::new(*action).color(good));
        ui.add_space(13.);
    }
}
fn impact(app: &mut App, ui: &mut Ui) {
    let impact = &mut app.impact;
    title(ui, "What does this cost the firm?");
    egui::Grid::new("impact-inputs")
        .spacing([20., 8.])
        .show(ui, |ui| {
            ui.label("Employees affected");
            ui.add(egui::DragValue::new(&mut impact.employees).range(0..=1_000_000));
            ui.end_row();
            for (label, input) in [
                ("Average hourly employee cost (₹)", &mut impact.hourly_cost),
                ("Estimated downtime (hours)", &mut impact.downtime),
                (
                    "Estimated revenue loss per hour (₹)",
                    &mut impact.hourly_revenue_loss,
                ),
                ("Recovery expenditure (₹)", &mut impact.recovery),
                ("Simulated ransom demand (₹)", &mut impact.ransom),
            ] {
                ui.label(label);
                ui.add(
                    egui::DragValue::new(input)
                        .range(0.0..=1_000_000_000.0)
                        .max_decimals(2),
                );
                ui.end_row();
            }
        });
    ui.separator();
    ui.label(format!(
        "Employee productivity loss  {}",
        rupees(impact.productivity())
    ));
    ui.label(format!("Revenue loss  {}", rupees(impact.revenue())));
    ui.heading(format!(
        "Estimated total impact  {}",
        rupees(impact.total())
    ));
    ui.label(format!(
        "Simulated ransom shown separately  {}",
        rupees(impact.ransom)
    ));
}
fn lessons(presenter: &str, ui: &mut Ui) {
    title(ui, "Controls and audit lessons");
    for (name, controls) in LESSONS {
        egui::CollapsingHeader::new(*name)
            .default_open(true)
            .show(ui, |ui| {
                for (control, description) in *controls {
                    ui.strong(*control);
                    ui.label(*description);
                    ui.add_space(4.);
                }
            });
    }
    ui.heading("3-2-1 backup strategy");
    ui.label("Keep three copies of the data, including the working copy. Use two different types of storage media and keep one copy off-site. Protect an offline or immutable copy and test restoration periodically.");
    ui.add_space(16.);
    ui.label(format!("Presented by {presenter}"));
}
