//! The simulated office PC the audience sees. Everything here is painted
//! inside the application window; no real desktop, mail or file is involved.
use crate::{
    app::{App, Window},
    impact::rupees,
    simulation::{Method, Phase},
    virtual_fs::FOLDERS,
};
use chrono::{DateTime, TimeDelta, Utc};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, FontFamily, FontId, Painter, Pos2, Rect,
    Response, Sense, Shadow, Stroke, StrokeKind, Ui,
};

const INK: Color32 = Color32::from_rgb(32, 32, 32);
const MUTED: Color32 = Color32::from_rgb(98, 98, 98);
const LINE: Color32 = Color32::from_rgb(222, 222, 222);
const BLUE: Color32 = Color32::from_rgb(0, 95, 184);
const GREEN: Color32 = Color32::from_rgb(16, 112, 62);
const RED: Color32 = Color32::from_rgb(196, 30, 42);
const WHITE: Color32 = Color32::WHITE;
const TASKBAR: f32 = 46.;

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}
pub fn icons() -> FontFamily {
    FontFamily::Name("icons".into())
}

fn text(p: &Painter, at: Pos2, value: &str, size: f32, color: Color32) -> Rect {
    p.text(
        at,
        Align2::LEFT_TOP,
        value,
        FontId::proportional(size),
        color,
    )
}
fn strong(p: &Painter, at: Pos2, value: &str, size: f32, color: Color32) -> Rect {
    p.text(
        at,
        Align2::LEFT_TOP,
        value,
        FontId::new(size, bold()),
        color,
    )
}
fn centred(p: &Painter, at: Pos2, value: &str, size: f32, color: Color32) -> Rect {
    p.text(
        at,
        Align2::CENTER_CENTER,
        value,
        FontId::new(size, bold()),
        color,
    )
}
fn glyph(p: &Painter, at: Pos2, code: char, size: f32, color: Color32) {
    p.text(
        at,
        Align2::CENTER_CENTER,
        code,
        FontId::new(size, icons()),
        color,
    );
}
fn wrapped(p: &Painter, at: Pos2, value: &str, size: f32, color: Color32, width: f32) -> f32 {
    let galley = p.layout(value.into(), FontId::proportional(size), color, width);
    let height = galley.size().y;
    p.galley(at, galley, color);
    height
}
fn hot(ui: &Ui, rect: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(rect, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn button(ui: &Ui, rect: Rect, label: &str, fill: Color32, ink: Color32) -> bool {
    let response = hot(ui, rect, label);
    let fill = if response.hovered() {
        fill.gamma_multiply(0.85)
    } else {
        fill
    };
    ui.painter().rect_filled(rect, 4., fill);
    ui.painter()
        .rect_stroke(rect, 4., Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    centred(ui.painter(), rect.center(), label, 13., ink);
    response.clicked()
}
/// Indian Standard Time, computed from UTC.
fn now() -> DateTime<Utc> {
    DateTime::<Utc>::from(std::time::SystemTime::now()) + TimeDelta::minutes(330)
}

/// Draws a window frame and returns the content area and whether it was closed.
fn window(ui: &Ui, rect: Rect, title: &str, bar: Color32, ink: Color32) -> (Rect, bool) {
    let p = ui.painter();
    p.add(
        Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 2,
            color: Color32::from_black_alpha(110),
        }
        .as_shape(rect, 8.),
    );
    p.rect_filled(rect, 8., WHITE);
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), 36.));
    p.rect_filled(head, 8., bar);
    p.rect_filled(head.with_min_y(head.max.y - 8.), 0., bar);
    p.text(
        head.left_center() + vec2(14., 0.),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.),
        ink,
    );
    for (i, code) in ['\u{E8BB}', '\u{E922}', '\u{E921}'].into_iter().enumerate() {
        glyph(
            p,
            head.right_center() - vec2(22. + 44. * i as f32, 0.),
            code,
            10.,
            ink,
        );
    }
    let close = Rect::from_min_max(head.right_top() - vec2(44., 0.), head.right_bottom());
    let closed = hot(ui, close, ("close", title)).clicked();
    p.rect_stroke(
        rect,
        8.,
        Stroke::new(1.0_f32, Color32::from_gray(150)),
        StrokeKind::Inside,
    );
    (rect.with_min_y(head.max.y), closed)
}

fn file_icon(p: &Painter, c: Pos2, extension: &str, locked: bool) {
    let page = Rect::from_center_size(c, vec2(15., 19.));
    if locked {
        p.rect_filled(page, 2., Color32::from_gray(238));
        p.rect_stroke(
            page,
            2.,
            Stroke::new(1.0_f32, Color32::from_gray(170)),
            StrokeKind::Inside,
        );
        glyph(p, c, '\u{E72E}', 10., RED);
        return;
    }
    let (color, letter) = match extension {
        "xlsx" | "xlsm" => (GREEN, "X"),
        "docx" => (Color32::from_rgb(33, 86, 165), "W"),
        _ => (Color32::from_rgb(200, 45, 40), "P"),
    };
    p.rect_filled(page, 2., color);
    centred(p, c, letter, 11., WHITE);
}
fn folder_icon(p: &Painter, c: Pos2, scale: f32) {
    let size = vec2(18., 13.) * scale;
    let body = Rect::from_center_size(c + vec2(0., scale), size);
    p.rect_filled(
        Rect::from_min_size(
            body.min - vec2(0., 3. * scale),
            vec2(size.x * 0.45, 6. * scale),
        ),
        1.5 * scale,
        Color32::from_rgb(214, 154, 32),
    );
    p.rect_filled(body, 1.5 * scale, Color32::from_rgb(250, 202, 84));
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let screen = ui.max_rect();
    let desk = screen.with_max_y(screen.max.y - TASKBAR);
    let phase = app.demo.phase();
    let hit = matches!(phase, Phase::Ransom | Phase::Recover);
    wallpaper(ui.painter(), screen, hit);
    shortcuts(app, ui, desk, hit);

    match phase {
        Phase::Attack => {
            app.folder = FOLDERS
                .iter()
                .position(|f| {
                    let samples = app.demo.samples();
                    *f == samples[app.demo.cursor().min(samples.len() - 1)].folder
                })
                .unwrap_or(0);
            app.selected = None;
            let sheet = Rect::from_min_size(
                desk.min + vec2(24., 18.),
                vec2(desk.width() * 0.72, desk.height() * 0.8),
            );
            spreadsheet(app, ui, sheet);
            let files = Rect::from_min_max(
                desk.max - vec2(desk.width() * 0.52, desk.height() * 0.56),
                desk.max - vec2(24., 14.),
            );
            explorer(app, ui, files);
            progress(app, ui, desk);
        }
        Phase::Ransom if app.note_open => {
            ransom(app, ui, screen);
            return;
        }
        Phase::Recover => {
            app.folder = (app.demo.cursor() * FOLDERS.len() / app.demo.samples().len())
                .min(FOLDERS.len() - 1);
            explorer(app, ui, centred_window(desk));
            progress(app, ui, desk);
        }
        _ => match app.window {
            Window::Mail => mail(app, ui, centred_window(desk)),
            Window::Sheet => spreadsheet(app, ui, centred_window(desk)),
            Window::Explorer => explorer(app, ui, centred_window(desk)),
            Window::None => {}
        },
    }
    if phase == Phase::Error {
        centred(
            ui.painter(),
            desk.center(),
            "Verification failed. Press F9 to reset.",
            24.,
            WHITE,
        );
    }
    if phase == Phase::Ready && app.window == Window::None && app.phase_time.as_secs_f32() > 2.5 {
        toast(app, ui, desk);
    }
    if phase == Phase::Restored {
        restored(app, ui, desk);
    }
    if app.technical {
        behind_the_scenes(app, ui, desk);
    }
    taskbar(app, ui, screen);
}

fn centred_window(desk: Rect) -> Rect {
    Rect::from_center_size(
        desk.center() + vec2(48., 0.),
        vec2((desk.width() - 170.).min(1230.), desk.height() - 44.),
    )
}

fn wallpaper(p: &Painter, rect: Rect, hit: bool) {
    let (top, bottom, glow) = if hit {
        (
            Color32::from_rgb(20, 4, 8),
            Color32::from_rgb(74, 8, 18),
            Color32::from_rgba_premultiplied(5, 0, 1, 3),
        )
    } else {
        (
            Color32::from_rgb(9, 38, 84),
            Color32::from_rgb(56, 142, 204),
            Color32::from_rgba_premultiplied(2, 4, 5, 4),
        )
    };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
    let c = pos2(rect.min.x + rect.width() * 0.62, rect.max.y);
    for i in 0..40 {
        p.circle_filled(c, rect.height() * (0.15 + 0.022 * i as f32), glow);
    }
    if hit {
        centred(
            p,
            rect.center() - vec2(0., 30.),
            "YOUR FILES ARE ENCRYPTED",
            44.,
            RED,
        );
        centred(
            p,
            rect.center() + vec2(0., 26.),
            "Open README_RESTORE_FILES.txt",
            20.,
            WHITE,
        );
    } else {
        let at = rect.right_bottom() - vec2(28., TASKBAR + 24.);
        p.text(
            at,
            Align2::RIGHT_BOTTOM,
            "A B C & Associates  |  Chartered Accountants",
            FontId::proportional(15.),
            Color32::from_white_alpha(170),
        );
    }
}

fn shortcuts(app: &mut App, ui: &Ui, desk: Rect, hit: bool) {
    let p = ui.painter();
    for (i, label) in [
        "Client Data",
        "Accounts Backup",
        "GST Working",
        "Recycle Bin",
    ]
    .into_iter()
    .enumerate()
    {
        let c = desk.min + vec2(52., 46. + 92. * i as f32);
        if label == "Recycle Bin" {
            glyph(p, c, '\u{E74D}', 32., WHITE);
        } else {
            folder_icon(p, c, 2.2);
        }
        p.text(
            c + vec2(0., 28.),
            Align2::CENTER_TOP,
            label,
            FontId::proportional(12.),
            WHITE,
        );
        let area = Rect::from_center_size(c + vec2(0., 12.), vec2(84., 80.));
        if i < 3 && hot(ui, area, ("shortcut", i)).clicked() {
            app.window = Window::Explorer;
        }
    }
    if hit {
        let c = desk.min + vec2(52., 46. + 92. * 4.);
        p.rect_filled(Rect::from_center_size(c, vec2(30., 38.)), 2., WHITE);
        glyph(p, c, '\u{E7BA}', 18., RED);
        p.text(
            c + vec2(0., 28.),
            Align2::CENTER_TOP,
            "README_\nRESTORE_FILES",
            FontId::proportional(12.),
            WHITE,
        );
        let area = Rect::from_center_size(c + vec2(0., 16.), vec2(90., 90.));
        if hot(ui, area, "note").clicked() {
            app.note_open = true;
        }
    }
}

fn taskbar(app: &mut App, ui: &Ui, screen: Rect) {
    let p = ui.painter();
    let bar = screen.with_min_y(screen.max.y - TASKBAR);
    p.rect_filled(bar, 0., Color32::from_rgb(238, 242, 248));
    p.hline(
        bar.x_range(),
        bar.min.y,
        Stroke::new(1.0_f32, Color32::from_gray(205)),
    );
    let start = bar.center() - vec2(110., 0.);
    for (x, y) in [(-5.5, -5.5), (5.5, -5.5), (-5.5, 5.5), (5.5, 5.5)] {
        p.rect_filled(
            Rect::from_center_size(start + vec2(x, y), vec2(9.5, 9.5)),
            1.,
            BLUE,
        );
    }
    glyph(p, start + vec2(50., 0.), '\u{E721}', 18., INK);
    for (i, target) in [Window::Explorer, Window::Mail, Window::Sheet]
        .into_iter()
        .enumerate()
    {
        let c = start + vec2(100. + 50. * i as f32, 0.);
        let area = Rect::from_center_size(c, vec2(42., 38.));
        if app.window == target {
            p.rect_filled(area, 5., Color32::from_white_alpha(220));
            p.rect_filled(
                Rect::from_center_size(c + vec2(0., 17.), vec2(16., 3.)),
                1.5,
                BLUE,
            );
        }
        match target {
            Window::Explorer => folder_icon(p, c, 1.4),
            Window::Mail => glyph(p, c, '\u{E715}', 22., BLUE),
            _ => file_icon(p, c, "xlsx", false),
        }
        // The workbook is only reachable through the mail, as in real life.
        let allowed = target != Window::Sheet || app.macros_enabled;
        if allowed && hot(ui, area, ("task", i)).clicked() {
            app.window = target;
        }
    }
    let time = now();
    for (row, value) in [time.format("%H:%M"), time.format("%d-%m-%Y")]
        .into_iter()
        .enumerate()
    {
        p.text(
            bar.right_center() + vec2(-14., -9. + 17. * row as f32),
            Align2::RIGHT_CENTER,
            value,
            FontId::proportional(12.),
            INK,
        );
    }
    for (i, code) in ['\u{E767}', '\u{E701}'].into_iter().enumerate() {
        glyph(
            p,
            bar.right_center() - vec2(104. + 26. * i as f32, 0.),
            code,
            15.,
            INK,
        );
    }
    p.text(
        bar.left_center() + vec2(14., 0.),
        Align2::LEFT_CENTER,
        "Awareness simulation. No real files affected.",
        FontId::proportional(12.),
        MUTED,
    );
}

fn toast(app: &mut App, ui: &Ui, desk: Rect) {
    let slide = (1. - (app.phase_time.as_secs_f32() - 2.5) / 0.25).clamp(0., 1.) * 400.;
    let rect = Rect::from_min_size(desk.max - vec2(396. - slide, 150.), vec2(380., 134.));
    let p = ui.painter();
    p.add(
        Shadow {
            offset: [0, 4],
            blur: 20,
            spread: 0,
            color: Color32::from_black_alpha(100),
        }
        .as_shape(rect, 8.),
    );
    p.rect_filled(rect, 8., Color32::from_rgb(246, 248, 251));
    glyph(p, rect.min + vec2(24., 21.), '\u{E715}', 15., BLUE);
    text(p, rect.min + vec2(42., 12.), "Mail  ·  now", 12., MUTED);
    strong(
        p,
        rect.min + vec2(16., 38.),
        "GST Compliance Cell",
        15.,
        INK,
    );
    text(
        p,
        rect.min + vec2(16., 61.),
        "URGENT: ITC mismatch of ₹4,82,316 in your GSTR-3B",
        13.5,
        INK,
    );
    wrapped(
        p,
        rect.min + vec2(16., 83.),
        "Your Input Tax Credit will be blocked at midnight today unless the attached reconciliation is…",
        12.5,
        MUTED,
        350.,
    );
    if hot(ui, rect, "toast").clicked() {
        app.window = Window::Mail;
    }
}

fn mail(app: &mut App, ui: &Ui, rect: Rect) {
    let (body, closed) = window(
        ui,
        rect,
        "Inbox  –  accounts@abc-associates.example",
        BLUE,
        WHITE,
    );
    let p = ui.painter().with_clip_rect(body);
    let p = &p;
    let list = body.with_max_x(body.min.x + 320.);
    p.rect_filled(list.shrink(1.), 0., Color32::from_rgb(247, 248, 250));
    p.vline(list.max.x, body.y_range(), Stroke::new(1.0_f32, LINE));
    strong(p, list.min + vec2(16., 12.), "Inbox", 18., INK);
    let clock = now().format("%H:%M").to_string();
    for (i, (from, subject, when)) in [
        (
            "GST Compliance Cell",
            "URGENT: ITC mismatch of ₹4,82,316",
            clock.as_str(),
        ),
        (
            "Example Traders",
            "December purchase bills attached",
            "11:42",
        ),
        (
            "Sample Textiles Pvt Ltd",
            "Re: Audit confirmation letters",
            "10:18",
        ),
        ("Office Admin", "Holiday list for 2027", "09:55"),
        ("Demo Foods LLP", "TDS challan copy", "Yesterday"),
        (
            "Partner’s Office",
            "Statutory due dates: January",
            "Yesterday",
        ),
        ("Model Steels", "Query on reverse charge", "Sat"),
    ]
    .into_iter()
    .enumerate()
    {
        let row = Rect::from_min_size(list.min + vec2(1., 48. + 68. * i as f32), vec2(318., 67.));
        if i == 0 {
            p.rect_filled(row, 0., Color32::from_rgb(212, 229, 247));
            p.rect_filled(row.with_max_x(row.min.x + 4.), 0., BLUE);
        }
        strong(p, row.min + vec2(16., 12.), from, 14., INK);
        text(
            p,
            row.min + vec2(16., 35.),
            subject,
            13.,
            if i == 0 { BLUE } else { MUTED },
        );
        p.text(
            row.right_top() + vec2(-12., 14.),
            Align2::RIGHT_TOP,
            when,
            FontId::proportional(12.),
            MUTED,
        );
        p.hline(row.x_range(), row.max.y, Stroke::new(1.0_f32, LINE));
    }
    let x = list.max.x + 28.;
    let width = body.max.x - x - 28.;
    let mut y = body.min.y + 18.;
    strong(
        p,
        pos2(x, y),
        "URGENT: ITC mismatch of ₹4,82,316 in your GSTR-3B",
        21.,
        INK,
    );
    y += 44.;
    p.circle_filled(pos2(x + 20., y + 20.), 20., Color32::from_rgb(150, 72, 20));
    centred(p, pos2(x + 20., y + 20.), "GC", 14., WHITE);
    strong(p, pos2(x + 52., y), "GST Compliance Cell", 15., INK);
    text(
        p,
        pos2(x + 52., y + 21.),
        "notice@gst-itc-helpdesk.example   To: accounts",
        13.,
        MUTED,
    );
    y += 56.;
    let card = Rect::from_min_size(pos2(x, y), vec2(350., 54.));
    let open = hot(ui, card, "attachment");
    p.rect_filled(
        card,
        5.,
        if open.hovered() {
            Color32::from_rgb(222, 236, 250)
        } else {
            Color32::from_rgb(246, 246, 246)
        },
    );
    p.rect_stroke(card, 5., Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    file_icon(p, card.left_center() + vec2(24., 0.), "xlsm", false);
    strong(
        p,
        card.min + vec2(46., 9.),
        "GST_Reconciliation_FY2026-27.xlsm",
        14.,
        INK,
    );
    text(p, card.min + vec2(46., 29.), "148 KB", 12., MUTED);
    y += 74.;
    for paragraph in [
        "Dear Taxpayer / Authorised Representative,",
        "During system verification, a mismatch of ₹4,82,316 was found between the ITC claimed in your GSTR-3B and the ITC available in GSTR-2B.",
        "You are required to reconcile and respond before 11:59 PM TODAY. Failing this, your Input Tax Credit will be blocked and penalty proceedings will be initiated without further notice.",
        "To complete the process:\n     1.  Open the attached Excel utility\n     2.  Click “Enable Content” on the yellow bar\n     3.  Click the button “Click me for GST Reconciliation”",
        "This is a system generated mail. Do not reply.",
        "Regards,\nGST Compliance Cell",
    ] {
        y += wrapped(p, pos2(x, y), paragraph, 15., INK, width) + 14.;
    }
    if open.clicked() {
        app.window = Window::Sheet;
    } else if closed {
        app.window = Window::None;
    }
}

const INVOICES: [(&str, &str, &str, u32, u32); 12] = [
    (
        "33ABCDE1234F1Z5",
        "Example Traders",
        "ET/1041",
        53100,
        53100,
    ),
    (
        "29ABCDE1234F1Z5",
        "Sample Textiles Pvt Ltd",
        "ST/0212",
        88200,
        0,
    ),
    ("27ABCDE1234F1Z5", "Model Steels", "MS/7751", 74340, 74340),
    ("33FGHIJ5678K1Z9", "Specimen Papers", "SP/0093", 6372, 6372),
    ("07ABCDE1234F1Z5", "Example Chemicals", "EC/4410", 131860, 0),
    ("33LMNOP9012Q1Z3", "Demo Foods LLP", "DF/0388", 13806, 13806),
    ("24ABCDE1234F1Z5", "Pattern Plastics", "PP/1207", 96240, 0),
    (
        "36ABCDE1234F1Z5",
        "Placeholder Motors",
        "PM/0066",
        45900,
        45900,
    ),
    (
        "33RSTUV3456W1Z1",
        "Illustration Prints",
        "IP/0519",
        9720,
        9720,
    ),
    ("32ABCDE1234F1Z5", "Mock Spices", "MK/2204", 78016, 0),
    ("19ABCDE1234F1Z5", "Dummy Jute Works", "DJ/0831", 88000, 0),
    (
        "33WXYZA7890B1Z7",
        "Notional Packaging",
        "NP/1190",
        27540,
        27540,
    ),
];

fn spreadsheet(app: &mut App, ui: &Ui, rect: Rect) {
    let title = "GST_Reconciliation_FY2026-27.xlsm  –  Spreadsheet";
    let (body, closed) = window(ui, rect, title, GREEN, WHITE);
    let clip = ui.painter().with_clip_rect(body);
    let p = &clip;
    let ready = app.demo.phase() == Phase::Ready;
    let ribbon = Rect::from_min_size(body.min, vec2(body.width(), 34.));
    p.rect_filled(
        ribbon.shrink2(vec2(1., 0.)),
        0.,
        Color32::from_rgb(243, 243, 243),
    );
    let mut x = ribbon.min.x + 18.;
    for tab in [
        "File",
        "Home",
        "Insert",
        "Page Layout",
        "Formulas",
        "Data",
        "Review",
        "View",
    ] {
        let color = if tab == "Home" { GREEN } else { INK };
        x = text(p, pos2(x, ribbon.min.y + 8.), tab, 13., color).max.x + 22.;
    }
    let mut y = ribbon.max.y;
    if !app.macros_enabled {
        let bar = Rect::from_min_size(pos2(body.min.x + 1., y), vec2(body.width() - 2., 38.));
        p.rect_filled(bar, 0., Color32::from_rgb(255, 242, 190));
        glyph(
            p,
            bar.left_center() + vec2(22., 0.),
            '\u{EA18}',
            16.,
            Color32::from_rgb(150, 98, 0),
        );
        let end = strong(p, bar.min + vec2(40., 10.), "SECURITY WARNING", 13., INK)
            .max
            .x;
        let end = text(
            p,
            pos2(end + 12., bar.min.y + 10.),
            "Macros have been disabled.",
            13.,
            INK,
        );
        let enable = Rect::from_min_size(pos2(end.max.x + 18., bar.min.y + 6.), vec2(120., 26.));
        if button(ui, enable, "Enable Content", WHITE, INK) {
            app.macros_enabled = true;
            app.macro_error = false;
        }
        y = bar.max.y;
    }
    // Column and row headings.
    let left = body.min.x + 36.;
    let widths = [150., 190., 100., 130., 130., 120., 150.];
    p.rect_filled(
        Rect::from_min_max(pos2(body.min.x + 1., y), pos2(body.max.x - 1., y + 22.)),
        0.,
        Color32::from_rgb(236, 236, 236),
    );
    let grid = pos2(left, y + 22.);
    let mut edges = vec![left];
    for width in widths {
        edges.push(edges[edges.len() - 1] + width);
    }
    while edges[edges.len() - 1] < body.max.x {
        edges.push(edges[edges.len() - 1] + 90.);
    }
    let foot = body.max.y - 30.;
    for (i, edge) in edges.iter().enumerate() {
        p.vline(*edge, y..=foot, Stroke::new(1.0_f32, LINE));
        if i + 1 < edges.len() {
            let c = pos2((edge + edges[i + 1]) / 2., y + 11.);
            let letter = char::from(b'A' + i as u8).to_string();
            p.text(
                c,
                Align2::CENTER_CENTER,
                letter,
                FontId::proportional(12.),
                MUTED,
            );
        }
    }
    let mut row = 0;
    while grid.y + 24. * (row as f32) < foot {
        let at = grid.y + 24. * row as f32;
        p.hline(body.x_range(), at, Stroke::new(1.0_f32, LINE));
        p.text(
            pos2(body.min.x + 18., at + 12.),
            Align2::CENTER_CENTER,
            row + 1,
            FontId::proportional(12.),
            MUTED,
        );
        row += 1;
    }
    let cell = |column: usize, row: usize| pos2(edges[column] + 7., grid.y + 24. * row as f32 + 4.);
    // Title and button sit on top of the first rows.
    let banner = Rect::from_min_max(grid, pos2(edges[7], grid.y + 96.));
    p.rect_filled(banner, 0., Color32::from_rgb(22, 66, 110));
    strong(
        p,
        banner.min + vec2(18., 18.),
        "GST Reconciliation Utility",
        24.,
        WHITE,
    );
    text(
        p,
        banner.min + vec2(18., 54.),
        "GSTR-2B vs Purchase Register  |  December 2026",
        14.,
        WHITE,
    );
    let click = Rect::from_min_size(
        pos2(banner.min.x + 500., banner.min.y + 22.),
        vec2(330., 52.),
    );
    let press = hot(ui, click, "reconcile");
    let orange = if press.hovered() && ready {
        Color32::from_rgb(214, 96, 0)
    } else {
        Color32::from_rgb(237, 119, 18)
    };
    p.rect_filled(
        click.translate(vec2(0., 3.)),
        7.,
        Color32::from_rgb(140, 62, 0),
    );
    p.rect_filled(click, 7., orange);
    centred(
        p,
        click.center(),
        "Click me for GST Reconciliation",
        17.,
        WHITE,
    );
    for (i, heading) in [
        "Supplier GSTIN",
        "Supplier",
        "Invoice No.",
        "ITC as per books",
        "ITC as per 2B",
        "Difference",
        "Status",
    ]
    .into_iter()
    .enumerate()
    {
        let head = Rect::from_min_max(
            pos2(edges[i], grid.y + 96.),
            pos2(edges[i + 1], grid.y + 120.),
        );
        p.rect_filled(head, 0., Color32::from_rgb(216, 228, 240));
        strong(p, cell(i, 4), heading, 13., INK);
    }
    let money = |value: u32| rupees(value.into()).replace('₹', "");
    for (i, (gstin, name, invoice, books, portal)) in INVOICES.into_iter().enumerate() {
        for (column, value) in [gstin, name, invoice].into_iter().enumerate() {
            text(p, cell(column, i + 5), value, 13., INK);
        }
        for (column, value) in [(3, books), (4, portal), (5, books - portal)] {
            p.text(
                pos2(edges[column + 1] - 8., cell(column, i + 5).y),
                Align2::RIGHT_TOP,
                money(value),
                FontId::proportional(13.),
                INK,
            );
        }
        let (status, color) = if books == portal {
            ("Matched", GREEN)
        } else {
            ("Not in GSTR-2B", RED)
        };
        text(p, cell(6, i + 5), status, 13., color);
    }
    let gap: u32 = INVOICES
        .iter()
        .map(|(_, _, _, books, portal)| books - portal)
        .sum();
    strong(p, cell(1, 17), "Total ITC mismatch", 13., INK);
    p.text(
        pos2(edges[6] - 8., cell(5, 17).y),
        Align2::RIGHT_TOP,
        money(gap),
        FontId::new(13., bold()),
        RED,
    );
    p.rect_filled(
        Rect::from_min_max(pos2(body.min.x + 1., foot), body.max - vec2(1., 1.)),
        6.,
        Color32::from_rgb(243, 243, 243),
    );
    strong(
        p,
        pos2(body.min.x + 44., foot + 6.),
        "Reconciliation",
        13.,
        GREEN,
    );
    text(
        p,
        pos2(body.min.x + 160., foot + 6.),
        "Instructions",
        13.,
        INK,
    );

    if app.macro_error {
        let dialog = Rect::from_center_size(body.center(), vec2(470., 160.));
        let (inner, dismissed) = window(ui, dialog, "Spreadsheet", WHITE, INK);
        glyph(
            ui.painter(),
            inner.min + vec2(34., 36.),
            '\u{E7BA}',
            28.,
            Color32::from_rgb(214, 140, 0),
        );
        wrapped(
            ui.painter(),
            inner.min + vec2(66., 18.),
            "Cannot run this macro. Macros are disabled in this workbook. Click “Enable Content” to continue.",
            14.,
            INK,
            380.,
        );
        let ok = Rect::from_min_size(inner.max - vec2(106., 42.), vec2(90., 28.));
        if button(ui, ok, "OK", Color32::from_gray(240), INK) || dismissed {
            app.macro_error = false;
        }
    } else if ready && press.clicked() {
        app.run_macro();
    } else if ready && closed {
        app.window = Window::None;
    }
}

fn explorer(app: &mut App, ui: &Ui, rect: Rect) {
    let (body, closed) = window(
        ui,
        rect,
        "Client Data",
        Color32::from_rgb(232, 238, 246),
        INK,
    );
    let clip = ui.painter().with_clip_rect(body);
    let p = &clip;
    let folder = FOLDERS[app.folder];
    let address = Rect::from_min_size(body.min + vec2(14., 8.), vec2(body.width() - 28., 30.));
    p.rect_filled(address, 4., Color32::from_rgb(245, 246, 248));
    let path = format!("This PC   ›   Office Server (Z:)   ›   Client Data   ›   {folder}");
    text(p, address.min + vec2(12., 6.), &path, 13., INK);
    let top = address.max.y + 8.;
    p.hline(body.x_range(), top, Stroke::new(1.0_f32, LINE));
    let side = body.min.x + 158.;
    p.vline(side, top..=body.max.y, Stroke::new(1.0_f32, LINE));
    for (i, name) in FOLDERS.into_iter().enumerate() {
        let row = Rect::from_min_size(
            pos2(body.min.x + 6., top + 8. + 32. * i as f32),
            vec2(146., 30.),
        );
        if i == app.folder {
            p.rect_filled(row, 4., Color32::from_rgb(215, 231, 247));
        }
        folder_icon(p, row.left_center() + vec2(18., 0.), 1.);
        text(p, row.min + vec2(36., 6.), name, 13., INK);
        let samples = app.demo.samples();
        if (0..samples.len()).any(|n| samples[n].folder == name && app.demo.locked(n)) {
            glyph(p, row.right_center() - vec2(14., 0.), '\u{E72E}', 12., RED);
        }
        if hot(ui, row, ("folder", i)).clicked() {
            app.folder = i;
            app.selected = None;
        }
    }
    let wide = body.width() > 900.;
    let edge = if wide { body.max.x - 340. } else { body.max.x };
    let name_x = side + 14.;
    let size_x = edge - 16.;
    let kind_x = size_x - 200.;
    let date_x = kind_x - 130.;
    for (x, label) in [
        (name_x, "Name"),
        (date_x, "Date modified"),
        (kind_x, "Type"),
    ] {
        if x == date_x && !wide {
            continue;
        }
        text(p, pos2(x, top + 7.), label, 12.5, MUTED);
    }
    p.text(
        pos2(size_x, top + 7.),
        Align2::RIGHT_TOP,
        "Size",
        FontId::proportional(12.5),
        MUTED,
    );
    p.hline(side..=edge, top + 30., Stroke::new(1.0_f32, LINE));
    let hit = app.demo.phase() == Phase::Ransom;
    let mut y = top + 34.;
    let mut clicked = None;
    for (index, sample) in app.demo.samples().iter().enumerate() {
        if sample.folder != folder {
            continue;
        }
        let row = Rect::from_min_max(pos2(side + 4., y), pos2(edge - 4., y + 30.));
        let locked = app.demo.locked(index);
        if app.selected == Some(index) {
            p.rect_filled(row, 4., Color32::from_rgb(215, 231, 247));
        } else if locked {
            p.rect_filled(row, 4., Color32::from_rgb(253, 238, 238));
        }
        file_icon(
            p,
            pos2(name_x + 8., row.center().y),
            sample.extension(),
            locked,
        );
        let name = if locked {
            format!("{}.locked", sample.name)
        } else {
            sample.name.to_owned()
        };
        let ink = if locked { RED } else { INK };
        text(p, pos2(name_x + 24., y + 6.), &name, 13., ink);
        if wide {
            let modified = if locked {
                now()
            } else {
                now() - TimeDelta::days(sample.days_old + 1) - TimeDelta::minutes(index as i64 * 7)
            };
            text(
                p,
                pos2(date_x, y + 6.),
                &modified.format("%d-%m-%Y %H:%M").to_string(),
                12.5,
                MUTED,
            );
        }
        let kind = if locked {
            "LOCKED File"
        } else {
            match sample.extension() {
                "xlsx" => "Excel Worksheet",
                "docx" => "Word Document",
                _ => "PDF Document",
            }
        };
        text(p, pos2(kind_x, y + 6.), kind, 12.5, MUTED);
        p.text(
            pos2(size_x, y + 6.),
            Align2::RIGHT_TOP,
            format!("{} KB", sample.display_kb),
            FontId::proportional(12.5),
            MUTED,
        );
        if hot(ui, row, ("file", index)).clicked() {
            clicked = Some(index);
        }
        y += 31.;
    }
    if hit {
        let row = Rect::from_min_max(pos2(side + 4., y), pos2(edge - 4., y + 30.));
        glyph(p, pos2(name_x + 8., row.center().y), '\u{E7BA}', 15., RED);
        strong(
            p,
            pos2(name_x + 24., y + 6.),
            "README_RESTORE_FILES.txt",
            13.,
            INK,
        );
        text(p, pos2(kind_x, y + 6.), "Text Document", 12.5, MUTED);
        if hot(ui, row, "readme").clicked() {
            app.note_open = true;
        }
    }
    if clicked.is_some() {
        app.selected = clicked;
    }
    if wide {
        p.vline(edge, top..=body.max.y, Stroke::new(1.0_f32, LINE));
        preview(
            app,
            p,
            Rect::from_min_max(pos2(edge, top), body.max).shrink(18.),
        );
    }
    if closed {
        app.window = Window::None;
    }
}

fn preview(app: &App, p: &Painter, area: Rect) {
    let Some(index) = app.selected else {
        p.text(
            area.center(),
            Align2::CENTER_CENTER,
            "Select a file to preview",
            FontId::proportional(14.),
            MUTED,
        );
        return;
    };
    let sample = &app.demo.samples()[index];
    if let Some(content) = app.demo.preview(index) {
        strong(p, area.min, sample.name, 14., INK);
        let galley = p.layout(content.into(), FontId::monospace(12.), INK, area.width());
        p.galley(area.min + vec2(0., 34.), galley, INK);
        return;
    }
    let message = format!(
        "Cannot open “{}.locked” because the file format or file extension is not valid. The file may be corrupted.",
        sample.name
    );
    glyph(p, area.min + vec2(12., 14.), '\u{E7BA}', 24., RED);
    let y = area.min.y
        + 38.
        + wrapped(
            p,
            area.min + vec2(0., 38.),
            &message,
            14.,
            INK,
            area.width(),
        );
    let Some(sealed) = app.demo.technical(index) else {
        return;
    };
    text(
        p,
        pos2(area.min.x, y + 14.),
        "What is inside the file now",
        12.5,
        MUTED,
    );
    let hex = hex(&sealed.bytes[..sealed.bytes.len().min(130)]);
    let galley = p.layout(hex, FontId::monospace(12.), RED, area.width());
    p.galley(pos2(area.min.x, y + 36.), galley, RED);
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x} ")).collect()
}

fn progress(app: &App, ui: &Ui, desk: Rect) {
    let attack = app.demo.phase() == Phase::Attack;
    let at = if attack {
        desk.min + vec2(desk.width() * 0.32, desk.height() * 0.27)
    } else {
        desk.center() + vec2(48., desk.height() * 0.32)
    };
    let title = if attack {
        "GST Reconciliation"
    } else {
        "File recovery"
    };
    let rect = Rect::from_center_size(at, vec2(470., 142.));
    let (inner, _) = window(ui, rect, title, WHITE, INK);
    let p = ui.painter();
    let done = app.demo.progress();
    let label = if app.demo.paused() {
        "Paused"
    } else if attack {
        match (done * 4.) as u32 {
            0 => "Reading purchase register…",
            1 => "Matching invoices with GSTR-2B…",
            2 => "Calculating eligible ITC…",
            _ => "Almost done. Please do not close this window…",
        }
    } else {
        match app.demo.method() {
            Method::Backup => "Restoring from offline backup and verifying each file…",
            Method::Key => "Decrypting with the key and verifying each file…",
        }
    };
    text(p, inner.min + vec2(20., 16.), label, 14.5, INK);
    let track = Rect::from_min_size(inner.min + vec2(20., 48.), vec2(430., 14.));
    p.rect_filled(track, 7., Color32::from_gray(225));
    p.rect_filled(
        Rect::from_min_size(track.min, vec2(track.width() * done, 14.)),
        7.,
        if attack { GREEN } else { BLUE },
    );
    let detail = if attack {
        format!("{:.0}% complete", done * 100.)
    } else {
        format!(
            "{} of {} files",
            app.demo.cursor(),
            app.demo.samples().len()
        )
    };
    text(p, inner.min + vec2(20., 72.), &detail, 13., MUTED);
}

fn restored(app: &App, ui: &Ui, desk: Rect) {
    let rect = Rect::from_min_size(desk.max - vec2(436., 106.), vec2(420., 90.));
    let p = ui.painter();
    p.rect_filled(rect, 8., Color32::from_rgb(14, 104, 60));
    glyph(
        p,
        rect.left_center() + vec2(34., 0.),
        '\u{E73E}',
        28.,
        WHITE,
    );
    strong(
        p,
        rect.min + vec2(68., 20.),
        "Recovery complete",
        18.,
        WHITE,
    );
    let line = format!(
        "All {} files match their originals.",
        app.demo.samples().len()
    );
    text(p, rect.min + vec2(68., 47.), &line, 14., WHITE);
}

/// Shows what the victim cannot see. File lines reflect the real in-memory
/// encryption; the other lines describe steps this program does not perform.
fn behind_the_scenes(app: &App, ui: &Ui, desk: Rect) {
    let rect = Rect::from_min_size(pos2(desk.max.x - 500., desk.min.y + 14.), vec2(486., 300.));
    let p = &ui.painter().with_clip_rect(rect);
    p.rect_filled(rect, 6., Color32::from_rgb(10, 14, 18));
    strong(
        p,
        rect.min + vec2(16., 12.),
        "Behind the scenes",
        15.,
        Color32::from_rgb(255, 196, 90),
    );
    let green = Color32::from_rgb(120, 230, 150);
    let grey = Color32::from_rgb(175, 185, 195);
    let mut lines: Vec<(String, Color32)> = Vec::new();
    let cursor = app.demo.cursor();
    match app.demo.phase() {
        Phase::Ready => {
            let state = if app.macros_enabled {
                "Macros ENABLED. The attacker’s code may now run."
            } else {
                "Macros blocked. The PC is still safe."
            };
            lines.push((state.into(), green));
        }
        Phase::Attack | Phase::Ransom => {
            for step in [
                "Macro runs with the user’s own access rights",
                "Typical attack: fetch the main program  [not performed]",
                "Typical attack: delete local backups  [not performed]",
                "Encrypting sample data in memory, AES-256-GCM:",
            ] {
                lines.push((step.into(), grey));
            }
            for index in cursor.saturating_sub(7)..cursor {
                if let Some(sealed) = app.demo.technical(index) {
                    let sample = &app.demo.samples()[index];
                    let name: String = sample.name.chars().take(34).collect();
                    lines.push((format!("{name:<35}{}", hex(&sealed.bytes[..6])), green));
                }
            }
        }
        _ => lines.push((
            format!("{cursor} files recovered and compared with originals"),
            green,
        )),
    }
    for (i, (line, color)) in lines.into_iter().enumerate() {
        p.text(
            rect.min + vec2(16., 42. + 22. * i as f32),
            Align2::LEFT_TOP,
            line,
            FontId::monospace(12.5),
            color,
        );
    }
}

fn ransom(app: &mut App, ui: &Ui, screen: Rect) {
    let p = ui.painter();
    let age = app.phase_time.as_secs_f32();
    p.rect_filled(screen, 0., Color32::BLACK);
    // A moment of black screen before the note appears.
    if age < 1.1 {
        return;
    }
    let fade = ((age - 1.1) / 0.35).clamp(0., 1.);
    let tint = |color: Color32| color.gamma_multiply(fade);
    p.rect_filled(screen, 0., tint(Color32::from_rgb(122, 8, 20)));
    let page = Rect::from_center_size(screen.center(), vec2(1180., 700.));
    let left = page.min + vec2(0., 10.);
    glyph(p, left + vec2(130., 90.), '\u{E72E}', 120., tint(WHITE));
    let pale = Color32::from_rgb(255, 205, 205);
    let seconds = app.demo.seconds_remaining();
    let clock = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    );
    for (y, label, value) in [
        (200., "Price doubles in", clock),
        (
            310.,
            "Files encrypted",
            app.demo.samples().len().to_string(),
        ),
        (
            420.,
            "Amount demanded",
            rupees(app.impact.ransom).trim_end_matches(".00").to_owned(),
        ),
    ] {
        let card = Rect::from_min_size(left + vec2(0., y), vec2(262., 96.));
        p.rect_filled(card, 6., tint(Color32::from_rgb(78, 2, 10)));
        centred(p, card.center() - vec2(0., 26.), label, 14., tint(pale));
        centred(
            p,
            card.center() + vec2(0., 14.),
            &value,
            33.,
            tint(Color32::from_rgb(255, 224, 92)),
        );
    }
    let x = page.min.x + 300.;
    strong(
        p,
        pos2(x, page.min.y + 8.),
        "Oops! Your files have been encrypted.",
        40.,
        tint(WHITE),
    );
    let note = Rect::from_min_max(
        pos2(x, page.min.y + 78.),
        pos2(page.max.x, page.max.y - 96.),
    );
    p.rect_filled(note, 6., tint(WHITE));
    let mut y = note.min.y + 22.;
    for (heading, detail) in [
        (
            "What happened to my computer?",
            "Your accounts, GST and income tax records, audit working papers, payroll and client documents on this computer and on the office server are locked. You cannot open them without our key.",
        ),
        (
            "We also have a copy",
            "Client PAN, bank details and financial statements were copied before encryption. If you do not pay, they will be published and your clients will be informed.",
        ),
        (
            "Can I recover my files?",
            "Only we hold the key. Do not rename files or call a technician. Any attempt to repair will destroy your data permanently.",
        ),
        (
            "How do I pay?",
            "Payment address:  [ withheld: this is a simulation ]\nAfter 24 hours the price doubles. After 7 days the key is deleted.",
        ),
    ] {
        strong(p, pos2(note.min.x + 26., y), heading, 23., tint(RED));
        y += 34.;
        y += wrapped(p, pos2(note.min.x + 26., y), detail, 19., tint(INK), note.width() - 52.) + 17.;
    }
    text(
        p,
        pos2(x, note.max.y + 20.),
        "Awareness simulation. No real files are affected.",
        14.,
        tint(pale),
    );
    let look = Rect::from_min_size(pos2(page.max.x - 210., note.max.y + 12.), vec2(210., 38.));
    if button(
        ui,
        look,
        "Check my files",
        Color32::from_rgb(78, 2, 10),
        WHITE,
    ) {
        app.note_open = false;
        app.window = Window::Explorer;
    }
}
