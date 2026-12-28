use crate::{
    app::{App, Page},
    education::LESSONS,
    impact::rupees,
    simulation::{Method, Phase},
};
use eframe::egui::{self, Color32, RichText, Ui};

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

pub fn show(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("presenter").show(ctx, |ui| {
        ui.add_space(6.);
        ui.heading("Ransomware Awareness Simulator");
        ui.strong("EDUCATIONAL SIMULATION — NO REAL FILES AFFECTED");
        ui.horizontal_wrapped(|ui| {
            ui.label("Presenter");
            ui.add(egui::TextEdit::singleline(&mut app.presenter).desired_width(175.));
            if ui
                .button(if app.dark {
                    "Light theme"
                } else {
                    "Dark theme"
                })
                .clicked()
            {
                app.dark = !app.dark;
                ctx.set_visuals(if app.dark {
                    egui::Visuals::dark()
                } else {
                    egui::Visuals::light()
                });
            }
            if ui
                .button(if app.full_screen {
                    "Exit full screen"
                } else {
                    "Full screen"
                })
                .clicked()
            {
                app.set_full_screen(ctx, !app.full_screen);
            }
            if ui
                .button(RichText::new("Emergency exit").color(red(ui)))
                .clicked()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.separator();
        toolbar(app, ui);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut app.page, Page::Explorer, "File explorer");
            ui.selectable_value(&mut app.page, Page::Impact, "Business impact");
            ui.selectable_value(&mut app.page, Page::Lessons, "Cybersecurity and audit");
        });
        ui.add_space(5.);
    });
    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| match app.page {
                Page::Explorer => explorer(app, ui),
                Page::Ransom => ransom(app, ui),
                Page::Impact => impact(app, ui),
                Page::Lessons => lessons(ui),
            });
    });
}
fn toolbar(app: &mut App, ui: &mut Ui) {
    let phase = app.demo.phase();
    let running = matches!(phase, Phase::Attack | Phase::Recover);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(phase == Phase::Ready, egui::Button::new("Start simulation"))
            .clicked()
        {
            app.demo.start();
            app.page = Page::Explorer;
            app.previous = std::time::Instant::now();
        }
        if ui
            .add_enabled(running && !app.demo.paused(), egui::Button::new("Pause"))
            .clicked()
        {
            app.demo.set_paused(true);
        }
        if ui
            .add_enabled(running && app.demo.paused(), egui::Button::new("Resume"))
            .clicked()
        {
            app.demo.set_paused(false);
        }
        ui.add(
            egui::Slider::new(&mut app.speed, 0.25..=4.)
                .text("Speed ×")
                .fixed_decimals(2),
        );
        ui.checkbox(&mut app.technical, "Show technical details");
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                phase == Phase::Ransom,
                egui::Button::new("Show ransom screen"),
            )
            .clicked()
        {
            app.page = Page::Ransom;
        }
        for (label, method) in [
            ("Demonstrate decryption", Method::Key),
            ("Demonstrate backup recovery", Method::Backup),
        ] {
            if ui
                .add_enabled(phase == Phase::Ransom, egui::Button::new(label))
                .clicked()
            {
                app.demo.recover(method);
                app.page = Page::Explorer;
            }
        }
        if ui.button("Reset demonstration").clicked() {
            app.demo.reset();
            app.impact = Default::default();
            app.page = Page::Explorer;
            app.selected = 0;
            app.technical = false;
            app.speed = 1.;
        }
    });
}
fn icon(ui: &mut Ui, size: f32, locked: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let rect = rect.shrink(size * 0.12);
    let paint = ui.painter();
    if locked {
        let color = red(ui);
        let shackle = egui::Rect::from_min_max(
            rect.min + egui::vec2(size * 0.16, 0.),
            rect.max - egui::vec2(size * 0.16, size * 0.29),
        );
        paint.rect_stroke(
            shackle,
            size * 0.18,
            egui::Stroke::new(size * 0.08, color),
            egui::StrokeKind::Inside,
        );
        let body = egui::Rect::from_min_max(rect.min + egui::vec2(0., size * 0.32), rect.max);
        paint.rect_filled(body, size * 0.09, color);
        paint.circle_filled(body.center(), size * 0.055, Color32::from_rgb(28, 15, 22));
    } else {
        let color = ui.visuals().text_color();
        paint.rect_stroke(
            rect.shrink2(egui::vec2(size * 0.10, 0.)),
            2.,
            egui::Stroke::new(1.4_f32, color),
            egui::StrokeKind::Inside,
        );
        for offset in [-0.13, 0.05, 0.23] {
            let center = rect.center() + egui::vec2(0., size * offset);
            paint.line_segment(
                [
                    center - egui::vec2(size * 0.16, 0.),
                    center + egui::vec2(size * 0.16, 0.),
                ],
                egui::Stroke::new(1.0_f32, color),
            );
        }
    }
}
fn explorer(app: &mut App, ui: &mut Ui) {
    let demo = &mut app.demo;
    ui.heading(r"Virtual Explorer   /   C:\HackedFolder");
    ui.label(format!("{} fictional files", demo.samples().len()));
    match demo.phase() {
        Phase::Ready => {
            if ui.button("Start Attack Simulation").clicked() {
                demo.start();
                app.previous = std::time::Instant::now();
            }
        }
        Phase::Attack | Phase::Recover => {
            let stage = if demo.phase() == Phase::Attack {
                "Affected"
            } else {
                "Restored"
            };
            ui.add(egui::ProgressBar::new(demo.progress()).show_percentage());
            ui.label(format!(
                "{stage} {} of {}  ·  {} B currently affected{}",
                demo.cursor(),
                demo.samples().len(),
                demo.affected_bytes(),
                if demo.paused() { "  ·  Paused" } else { "" }
            ));
        }
        Phase::Restored => {
            ui.colored_label(
                green(ui),
                format!(
                    "Recovery successful. All {} restored files match their originals.",
                    demo.samples().len()
                ),
            );
        }
        Phase::Error => {
            ui.colored_label(
                red(ui),
                "Verification failed. Reset the demonstration to continue.",
            );
        }
        Phase::Ransom => {
            ui.colored_label(
                red(ui),
                format!(
                    "{} locked files  ·  {} B affected",
                    demo.samples().len(),
                    demo.affected_bytes()
                ),
            );
        }
    }
    ui.add_space(8.);
    egui::Grid::new("files")
        .striped(true)
        .spacing([15., 5.])
        .show(ui, |ui| {
            for label in ["", "Name", "Category", "Size", "File type", "Status"] {
                ui.strong(label);
            }
            ui.end_row();
            for (index, sample) in demo.samples().iter().enumerate() {
                let locked = demo.locked(index);
                let name = if locked {
                    format!(
                        "{}.locked",
                        sample
                            .name
                            .rsplit_once('.')
                            .map_or(sample.name, |(stem, _)| stem)
                    )
                } else {
                    sample.name.into()
                };
                icon(ui, 17., locked);
                ui.selectable_value(&mut app.selected, index, name);
                ui.label(sample.category);
                ui.label(format!("{} B", sample.bytes().len()));
                ui.label(if locked {
                    "Locked"
                } else {
                    match sample.name.rsplit('.').next() {
                        Some("xlsx") => "Spreadsheet",
                        Some("docx") => "Document",
                        _ => "PDF",
                    }
                });
                if locked {
                    ui.colored_label(red(ui), "Encrypted");
                } else if demo.restored(index) {
                    ui.colored_label(green(ui), "Restored");
                } else {
                    ui.label("Available");
                }
                ui.end_row();
            }
        });
    ui.separator();
    ui.heading("Selected document");
    if let Some(preview) = demo.preview(app.selected) {
        ui.label(preview);
    } else {
        ui.label("Preview unavailable while this sample is locked.");
    }
    if app.technical {
        if let Some(sealed) = demo.technical(app.selected) {
            let (ciphertext, tag) = sealed.bytes.split_at(sealed.bytes.len() - 16);
            ui.group(|ui| {
                ui.strong("AES-256-GCM · internally generated sample");
                ui.label(demo.samples()[app.selected].text());
                ui.label(format!("Encryption time  {:.2?}", sealed.elapsed));
                for (label, data) in [
                    ("Nonce", sealed.nonce.as_slice()),
                    ("Authentication tag", tag),
                    ("Ciphertext", ciphertext),
                ] {
                    ui.label(label);
                    let mut hex = data
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    ui.add(
                        egui::TextEdit::multiline(&mut hex)
                            .interactive(false)
                            .desired_width(510.)
                            .desired_rows(2),
                    );
                }
            });
        } else {
            ui.label("Select a locked sample to inspect the encryption details.");
        }
    }
}
fn ransom(app: &App, ui: &mut Ui) {
    let seconds = app.demo.seconds_remaining() as i64;
    let timer = chrono::TimeDelta::seconds(seconds);
    egui::Frame::new().fill(Color32::from_rgb(24, 15, 21)).inner_margin(24.).corner_radius(12.).show(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(Color32::from_rgb(241, 227, 234));
        ui.visuals_mut().dark_mode = true;
        icon(ui, 82., true);
        ui.label(RichText::new("YOUR FILES HAVE BEEN ENCRYPTED!").size(34.).strong().color(red(ui)));
        ui.label("Your accounting records, financial statements, tax returns and audit working papers are inaccessible.");
        ui.add_space(16.);
        ui.heading(format!("Simulated ransom demand  {}", rupees(app.impact.ransom).trim_end_matches(".00")));
        ui.heading(format!("Time remaining  {:02}:{:02}:{:02}", timer.num_hours(), timer.num_minutes() % 60, seconds % 60));
        ui.label("The countdown is illustrative and has no effect on the files.");
        ui.add_space(14.);
        egui::Grid::new("ransom-stats").spacing([24., 9.]).show(ui, |ui| {
            for (label, value) in [
                ("Files affected", app.demo.samples().len().to_string()),
                ("Data affected", format!("{} B of sample data", app.demo.affected_bytes())),
                ("Business applications affected", "4 simulated workflows · accounting, tax, payroll and audit".into()),
                ("Estimated operational downtime", format!("{} hours", app.impact.downtime)),
            ] { ui.strong(label); ui.label(value); ui.end_row(); }
        });
    });
}
fn impact(app: &mut App, ui: &mut Ui) {
    let impact = &mut app.impact;
    ui.heading("Business impact calculator");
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
fn lessons(ui: &mut Ui) {
    ui.heading("Cybersecurity and audit lessons");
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
}
