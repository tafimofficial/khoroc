use crate::anim::{smooth_towards, Scroller};
use crate::bridge::{drain_events, haptic, open_text_prompt, safe_insets, set_system_bars_dark, share_text, BridgeEvent, HapticKind, SafeInsets};
use crate::icons::{draw_backspace, draw_calendar, draw_cat_icon, draw_chevron, draw_close, draw_moon_sun, draw_plus, draw_tab_report, draw_tab_settings, draw_tab_today};
use crate::model::{
    add_months, days_in_month, fmt_date, fmt_date_group, fmt_num, fmt_taka, localize_digits,
    month_compact, month_short, sat_first_weekday, today_date, tr, AppData, Category, Expense,
    Lang, ThemeMode,
};
use crate::storage::{export_csv, Storage};
use crate::theme::{draw_text, draw_text_clipped, install_fonts, rgb, with_alpha, Palette, Weight};
use chrono::{Datelike, Duration, NaiveDate};
use egui::{pos2, vec2, Align2, Context, CornerRadius, Rect, Sense, Stroke, Ui};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Today,
    Report,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReportMode {
    Day,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalTarget {
    AddDate,
    ReportDate,
}

struct Draft {
    editing_id: Option<u64>,
    digits: String,
    category: Category,
    date: NaiveDate,
    note: String,
}

impl Draft {
    fn new() -> Self {
        Self {
            editing_id: None,
            digits: String::new(),
            category: Category::Food,
            date: today_date(),
            note: String::new(),
        }
    }
    fn from_expense(e: &Expense) -> Self {
        let s = if e.amount_minor % 100 == 0 {
            format!("{}", e.amount_minor / 100)
        } else {
            format!("{:.2}", e.amount_minor as f64 / 100.0)
        };
        Self {
            editing_id: Some(e.id),
            digits: s,
            category: e.category,
            date: e.date,
            note: e.note.clone(),
        }
    }
}

struct Toast {
    msg: String,
    timer: f32,
    undo: Option<Expense>,
}

/// Cached sorted indices & precomputed totals so scrolling allocates ZERO memory at 60fps!
struct Cache {
    version: u64,
    sorted_idx: Vec<usize>,
    today_date: NaiveDate,
    today_total: i64,
    month_total: i64,
    year_total: i64,
}

impl Cache {
    fn empty() -> Self {
        Self {
            version: u64::MAX,
            sorted_idx: Vec::new(),
            today_date: today_date(),
            today_total: 0,
            month_total: 0,
            year_total: 0,
        }
    }
}

pub struct KhorochApp {
    storage: Storage,
    data: AppData,
    version: u64,
    cache: Cache,

    tab: Tab,
    report_mode: ReportMode,
    rep_date: NaiveDate,
    rep_year: i32,
    rep_month: u32,

    insets: SafeInsets,
    insets_timer: f32,
    last_frame: Instant,

    scroll_today: Scroller,
    scroll_report: Scroller,
    last_today_h: f32,
    last_report_h: f32,

    add_open: bool,
    add_t: f32,
    draft: Draft,

    selected_id: Option<u64>,
    cal_target: Option<CalTarget>,
    cal_year: i32,
    cal_month: u32,

    toast: Option<Toast>,
    confirm_clear: bool,
}

impl KhorochApp {
    pub fn new(cc: &eframe::CreationContext<'_>, storage: Storage) -> Self {
        install_fonts(&cc.egui_ctx);
        let data = storage.load();
        set_system_bars_dark(data.theme == ThemeMode::Dark);
        let today = today_date();
        Self {
            storage,
            data,
            version: 1,
            cache: Cache::empty(),
            tab: Tab::Today,
            report_mode: ReportMode::Month,
            rep_date: today,
            rep_year: today.year(),
            rep_month: today.month(),
            insets: SafeInsets::default(),
            insets_timer: 0.0,
            last_frame: Instant::now(),
            scroll_today: Scroller::default(),
            scroll_report: Scroller::default(),
            last_today_h: 500.0,
            last_report_h: 500.0,
            add_open: false,
            add_t: 0.0,
            draft: Draft::new(),
            selected_id: None,
            cal_target: None,
            cal_year: today.year(),
            cal_month: today.month(),
            toast: None,
            confirm_clear: false,
        }
    }

    fn save(&mut self) {
        self.version += 1;
        let _ = self.storage.save(&self.data);
    }

    fn rebuild_cache_if_needed(&mut self) {
        let today = today_date();
        if self.cache.version == self.version && self.cache.today_date == today {
            return;
        }
        let mut idx: Vec<usize> = (0..self.data.expenses.len()).collect();
        idx.sort_by(|&a, &b| {
            let ea = &self.data.expenses[a];
            let eb = &self.data.expenses[b];
            eb.date.cmp(&ea.date).then(eb.time_secs.cmp(&ea.time_secs)).then(eb.id.cmp(&ea.id))
        });
        let (mut tt, mut mt, mut yt) = (0i64, 0i64, 0i64);
        for e in &self.data.expenses {
            if e.date == today {
                tt += e.amount_minor;
            }
            if e.date.year() == today.year() {
                yt += e.amount_minor;
                if e.date.month() == today.month() {
                    mt += e.amount_minor;
                }
            }
        }
        self.cache = Cache {
            version: self.version,
            sorted_idx: idx,
            today_date: today,
            today_total: tt,
            month_total: mt,
            year_total: yt,
        };
    }

    fn show_toast(&mut self, msg: &str, undo: Option<Expense>) {
        self.toast = Some(Toast {
            msg: msg.to_string(),
            timer: if undo.is_some() { 4.0 } else { 2.0 },
            undo,
        });
    }

    fn process_events(&mut self) -> bool {
        let evs = drain_events();
        let had = !evs.is_empty();
        for ev in evs {
            match ev {
                BridgeEvent::TextInputResult { tag, value } => {
                    if tag == "note" {
                        self.draft.note = value;
                    }
                }
                BridgeEvent::ExportMessage { msg } => self.show_toast(&msg, None),
            }
        }
        had
    }
}

impl eframe::App for KhorochApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        self.insets_timer -= dt;
        if self.insets_timer <= 0.0 {
            self.insets = safe_insets(ctx.pixels_per_point());
            self.insets_timer = 0.5;
        }
        let had_events = self.process_events();
        self.rebuild_cache_if_needed();

        let mut anim = had_events;
        anim |= smooth_towards(&mut self.add_t, if self.add_open { 1.0 } else { 0.0 }, 16.0, dt);
        if let Some(t) = &mut self.toast {
            t.timer -= dt;
            if t.timer <= 0.0 {
                self.toast = None;
            } else {
                anim = true;
            }
        }

        let p = Palette::from_mode(self.data.theme);
        let full = ctx.screen_rect();
        let top = self.insets.top;
        let bot = self.insets.bottom;
        let modal = self.add_open || self.selected_id.is_some() || self.cal_target.is_some();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.bg))
            .show(ctx, |ui| {
                let viewport = Rect::from_min_max(pos2(full.left(), full.top() + top), pos2(full.right(), full.bottom() - bot));

                match self.tab {
                    Tab::Today => {
                        anim |= self.scroll_today.update(ctx, viewport, self.last_today_h, dt, modal);
                        let off = self.scroll_today.offset;
                        self.last_today_h = draw_today(self, ui, viewport, off, &p);
                    }
                    Tab::Report => {
                        anim |= self.scroll_report.update(ctx, viewport, self.last_report_h, dt, modal);
                        let off = self.scroll_report.offset;
                        self.last_report_h = draw_report(self, ui, viewport, off, &p);
                    }
                    Tab::Settings => {
                        draw_settings(self, ui, viewport, &p);
                    }
                }

                // Bottom clean 3-tab bar + subtle floating Add pill
                let bar_h = 60.0;
                draw_bottom_bar(self, ui, full, bot, bar_h, &p);

                // Clean Add button pill on Today tab only so Report stays completely unobstructed
                if self.tab == Tab::Today && !self.add_open {
                    let lang = self.data.lang;
                    let pill = Rect::from_center_size(pos2(full.center().x, full.bottom() - bot - bar_h - 32.0), vec2(156.0, 46.0));
                    let painter = ui.painter();
                    painter.rect_filled(pill, CornerRadius::same(23), p.accent);
                    draw_plus(painter, pos2(pill.left() + 26.0, pill.center().y), 18.0, p.accent_fg, 2.4);
                    draw_text(painter, pos2(pill.center().x + 11.0, pill.center().y), Align2::CENTER_CENTER, tr(lang, "খরচ লিখুন", "Add Expense"), 14.5, Weight::Bold, p.accent_fg);
                    if ui.interact(pill, ui.id().with("fab_add"), Sense::click()).clicked() {
                        self.draft = Draft::new();
                        if self.tab == Tab::Report && self.report_mode == ReportMode::Day {
                            self.draft.date = self.rep_date;
                        }
                        self.add_open = true;
                        haptic(HapticKind::Tick);
                    }
                }

                // Toast bar (clean above FAB)
                if let Some((msg, undo)) = self.toast.as_ref().map(|t| (t.msg.clone(), t.undo.clone())) {
                    let tr_r = Rect::from_center_size(pos2(full.center().x, full.bottom() - bot - bar_h - 86.0), vec2(full.width() - 36.0, 42.0));
                    let painter = ui.painter();
                    painter.rect_filled(tr_r, CornerRadius::same(12), p.card_alt);
                    painter.rect_stroke(tr_r, CornerRadius::same(12), Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
                    draw_text_clipped(painter, pos2(tr_r.left() + 14.0, tr_r.center().y), Align2::LEFT_CENTER, &msg, 12.5, Weight::SemiBold, p.text, tr_r.width() - 90.0);
                    if let Some(ex) = undo {
                        let ub = Rect::from_min_size(pos2(tr_r.right() - 74.0, tr_r.top() + 7.0), vec2(64.0, 28.0));
                        painter.rect_filled(ub, CornerRadius::same(8), p.accent_soft);
                        draw_text(painter, ub.center(), Align2::CENTER_CENTER, tr(self.data.lang, "ফেরান", "UNDO"), 11.5, Weight::Bold, p.accent);
                        if ui.interact(ub, ui.id().with("undo_btn"), Sense::click()).clicked() {
                            self.data.expenses.push(ex);
                            self.save();
                            self.toast = None;
                        }
                    }
                }

                if let Some(eid) = self.selected_id {
                    draw_detail_dialog(self, ui, full, eid, &p);
                }

                if self.add_t > 0.01 {
                    draw_add_sheet(self, ui, full, self.add_t, &p);
                }

                if let Some(ct) = self.cal_target {
                    draw_calendar_dialog(self, ui, full, ct, &p);
                }
            });

        // Upload only tiny (~2 KB) newly-rasterized glyph patches!
        crate::text_bn::flush_atlas(ctx);

        if anim {
            ctx.request_repaint();
        }
    }
}

fn draw_today(app: &mut KhorochApp, ui: &mut Ui, vp: Rect, scroll_y: f32, p: &Palette) -> f32 {
    let lang = app.data.lang;
    let today = app.cache.today_date;
    let pad = 16.0;
    let x = vp.left() + pad;
    let w = vp.width() - pad * 2.0;
    let mut y = vp.top() + 12.0 - scroll_y;
    let painter = ui.painter().clone();

    // Minimal Header
    draw_text(&painter, pos2(x, y + 14.0), Align2::LEFT_CENTER, tr(lang, "খরচ", "Khoroch"), 23.0, Weight::Bold, p.text);
    draw_text(&painter, pos2(x, y + 36.0), Align2::LEFT_CENTER, &fmt_date(today, lang), 12.5, Weight::Medium, p.text_sub);

    let th_r = Rect::from_center_size(pos2(x + w - 18.0, y + 20.0), vec2(36.0, 36.0));
    painter.rect_filled(th_r, CornerRadius::same(12), p.card);
    draw_moon_sun(&painter, th_r.center(), 18.0, p.accent, p.is_dark);
    if ui.interact(th_r, ui.id().with("top_theme"), Sense::click()).clicked() && !app.scroll_today.just_dragged() {
        app.data.theme = if app.data.theme == ThemeMode::Dark { ThemeMode::Light } else { ThemeMode::Dark };
        set_system_bars_dark(app.data.theme == ThemeMode::Dark);
        app.save();
        haptic(HapticKind::Tick);
    }
    y += 58.0;

    // 1 Calm Summary Card (clean 2-column Month | Year footer with crisp vertical hairline divider)
    let card_r = Rect::from_min_size(pos2(x, y), vec2(w, 128.0));
    painter.rect_filled(card_r, CornerRadius::same(20), p.card);
    painter.rect_stroke(card_r, CornerRadius::same(20), Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
    draw_text(&painter, pos2(card_r.left() + 20.0, card_r.top() + 24.0), Align2::LEFT_CENTER, tr(lang, "আজকের মোট খরচ", "Today's Total"), 12.5, Weight::Medium, p.text_sub);
    draw_text(&painter, pos2(card_r.left() + 20.0, card_r.top() + 56.0), Align2::LEFT_CENTER, &fmt_taka(app.cache.today_total, lang), 29.0, Weight::Bold, p.text);

    // Subtle horizontal separator + balanced Month / Year columns (NO ugly dot or cramped symbol!)
    let div_y = card_r.top() + 84.0;
    painter.line_segment([pos2(card_r.left() + 20.0, div_y), pos2(card_r.right() - 20.0, div_y)], Stroke::new(1.0_f32, p.border));
    let mid_x = card_r.center().x;
    painter.line_segment([pos2(mid_x, div_y + 8.0), pos2(mid_x, card_r.bottom() - 10.0)], Stroke::new(1.0_f32, p.border));

    let foot_y = div_y + 22.0;
    let m_txt = format!("{}: {}", tr(lang, "এ মাস", "Month"), fmt_taka(app.cache.month_total, lang));
    let y_txt = format!("{}: {}", tr(lang, "এ বছর", "Year"), fmt_taka(app.cache.year_total, lang));
    draw_text_clipped(&painter, pos2(card_r.left() + 20.0, foot_y), Align2::LEFT_CENTER, &m_txt, 12.0, Weight::SemiBold, p.accent, card_r.width() * 0.5 - 28.0);
    draw_text_clipped(&painter, pos2(mid_x + 14.0, foot_y), Align2::LEFT_CENTER, &y_txt, 12.0, Weight::SemiBold, p.accent, card_r.width() * 0.5 - 28.0);
    y += 146.0;

    // Today's Expenses List
    draw_text(&painter, pos2(x + 2.0, y + 8.0), Align2::LEFT_CENTER, tr(lang, "আজকের তালিকা", "Today's Expenses"), 14.0, Weight::SemiBold, p.text_sub);
    y += 28.0;

    let mut today_count = 0usize;
    let mut tapped_id = None;
    for &i in &app.cache.sorted_idx {
        let e = &app.data.expenses[i];
        if e.date != today {
            continue;
        }
        today_count += 1;
        let rr = Rect::from_min_size(pos2(x, y), vec2(w, 60.0));
        if rr.bottom() >= vp.top() - 20.0 && rr.top() <= vp.bottom() + 20.0 {
            if draw_expense_row(ui, rr, e, lang, p) && !app.scroll_today.just_dragged() {
                tapped_id = Some(e.id);
            }
        }
        y += 68.0;
    }
    if let Some(id) = tapped_id {
        app.selected_id = Some(id);
        haptic(HapticKind::Tick);
    }

    if today_count == 0 {
        let er = Rect::from_min_size(pos2(x, y), vec2(w, 96.0));
        painter.rect_filled(er, CornerRadius::same(16), p.card);
        draw_text(&painter, er.center() + vec2(0.0, -9.0), Align2::CENTER_CENTER, tr(lang, "আজ এখনো কোনো খরচ নেই", "No expenses today"), 14.0, Weight::SemiBold, p.text);
        draw_text(&painter, er.center() + vec2(0.0, 14.0), Align2::CENTER_CENTER, tr(lang, "নিচের + বাটনে ট্যাপ করে খরচ লিখুন", "Tap + below to add an expense"), 12.0, Weight::Regular, p.text_sub);
        y += 112.0;
    }

    (y + scroll_y - vp.top()) + 136.0
}

fn draw_report(app: &mut KhorochApp, ui: &mut Ui, vp: Rect, scroll_y: f32, p: &Palette) -> f32 {
    let lang = app.data.lang;
    let today = app.cache.today_date;
    let pad = 16.0;
    let x = vp.left() + pad;
    let w = vp.width() - pad * 2.0;
    let mut y = vp.top() + 14.0 - scroll_y;
    let painter = ui.painter().clone();

    draw_text(&painter, pos2(x, y + 12.0), Align2::LEFT_CENTER, tr(lang, "হিসাব ও রিপোর্ট", "Report"), 22.0, Weight::Bold, p.text);
    let radd = Rect::from_center_size(pos2(x + w - 18.0, y + 12.0), vec2(36.0, 36.0));
    painter.rect_filled(radd, CornerRadius::same(11), p.accent);
    draw_plus(&painter, radd.center(), 18.0, p.accent_fg, 2.4);
    if ui.interact(radd, ui.id().with("rep_plus"), Sense::click()).clicked() && !app.scroll_report.just_dragged() {
        app.draft = Draft::new();
        if app.report_mode == ReportMode::Day {
            app.draft.date = app.rep_date;
        }
        app.add_open = true;
        haptic(HapticKind::Tick);
    }
    y += 40.0;

    // 3 simple pills: দিন | মাস | বছর
    let seg = Rect::from_min_size(pos2(x, y), vec2(w, 38.0));
    painter.rect_filled(seg, CornerRadius::same(12), p.card);
    let sw = (w - 6.0) / 3.0;
    for (i, (m, lbl)) in [
        (ReportMode::Day, tr(lang, "দিন", "Day")),
        (ReportMode::Month, tr(lang, "মাস", "Month")),
        (ReportMode::Year, tr(lang, "বছর", "Year")),
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(pos2(seg.left() + 3.0 + i as f32 * sw, seg.top() + 3.0), vec2(sw, 32.0));
        let active = app.report_mode == *m;
        if active {
            painter.rect_filled(r, CornerRadius::same(9), p.accent);
        }
        draw_text(&painter, r.center(), Align2::CENTER_CENTER, lbl, 13.0, if active { Weight::Bold } else { Weight::SemiBold }, if active { p.accent_fg } else { p.text_sub });
        if ui.interact(r, ui.id().with(("rm", i)), Sense::click()).clicked() && !app.scroll_report.just_dragged() {
            app.report_mode = *m;
            app.scroll_report.reset();
            haptic(HapticKind::Tick);
        }
    }
    y += 48.0;

    // Date Stepper < Date >
    let nav = Rect::from_min_size(pos2(x, y), vec2(w, 42.0));
    painter.rect_filled(nav, CornerRadius::same(12), p.card);
    let prev_r = Rect::from_min_size(nav.min, vec2(44.0, 42.0));
    let next_r = Rect::from_min_size(pos2(nav.right() - 44.0, nav.top()), vec2(44.0, 42.0));
    draw_chevron(&painter, prev_r.center(), 14.0, p.accent, -1);
    draw_chevron(&painter, next_r.center(), 14.0, p.accent, 1);
    let nav_lbl = match app.report_mode {
        ReportMode::Day => fmt_date(app.rep_date, lang),
        ReportMode::Month => localize_digits(&format!("{} {}", month_short(app.rep_month, lang), app.rep_year), lang == Lang::Bn),
        ReportMode::Year => fmt_num(app.rep_year, lang),
    };
    draw_text(&painter, nav.center(), Align2::CENTER_CENTER, &nav_lbl, 14.5, Weight::Bold, p.text);
    if ui.interact(prev_r, ui.id().with("rp_prev"), Sense::click()).clicked() && !app.scroll_report.just_dragged() {
        match app.report_mode {
            ReportMode::Day => app.rep_date -= Duration::days(1),
            ReportMode::Month => {
                let d = add_months(NaiveDate::from_ymd_opt(app.rep_year, app.rep_month, 1).unwrap(), -1);
                app.rep_year = d.year();
                app.rep_month = d.month();
            }
            ReportMode::Year => app.rep_year -= 1,
        }
        haptic(HapticKind::Tick);
    }
    if ui.interact(next_r, ui.id().with("rp_next"), Sense::click()).clicked() && !app.scroll_report.just_dragged() {
        match app.report_mode {
            ReportMode::Day => app.rep_date += Duration::days(1),
            ReportMode::Month => {
                let d = add_months(NaiveDate::from_ymd_opt(app.rep_year, app.rep_month, 1).unwrap(), 1);
                app.rep_year = d.year();
                app.rep_month = d.month();
            }
            ReportMode::Year => app.rep_year += 1,
        }
        haptic(HapticKind::Tick);
    }
    if ui.interact(Rect::from_min_max(pos2(prev_r.right(), nav.top()), pos2(next_r.left(), nav.bottom())), ui.id().with("rp_cal"), Sense::click()).clicked()
        && !app.scroll_report.just_dragged()
    {
        app.cal_target = Some(CalTarget::ReportDate);
        app.cal_year = app.rep_year;
        app.cal_month = app.rep_month;
        haptic(HapticKind::Tick);
    }
    y += 52.0;

    // Collect matching indices in 1 pass
    let mut total = 0i64;
    let mut matched: Vec<usize> = Vec::new();
    let mut cat_map: HashMap<Category, i64> = HashMap::new();
    let mut month_totals = [0i64; 12];

    for &idx in &app.cache.sorted_idx {
        let e = &app.data.expenses[idx];
        let hit = match app.report_mode {
            ReportMode::Day => e.date == app.rep_date,
            ReportMode::Month => e.date.year() == app.rep_year && e.date.month() == app.rep_month,
            ReportMode::Year => e.date.year() == app.rep_year,
        };
        if hit {
            total += e.amount_minor;
            matched.push(idx);
            *cat_map.entry(e.category).or_insert(0) += e.amount_minor;
            if app.report_mode == ReportMode::Year {
                month_totals[(e.date.month() - 1) as usize] += e.amount_minor;
            }
        }
    }

    // 1 Clean Total Card
    let tc = Rect::from_min_size(pos2(x, y), vec2(w, 84.0));
    painter.rect_filled(tc, CornerRadius::same(18), p.card);
    painter.rect_stroke(tc, CornerRadius::same(18), Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
    draw_text(&painter, pos2(tc.left() + 18.0, tc.top() + 26.0), Align2::LEFT_CENTER, tr(lang, "মোট খরচ", "Total Spent"), 12.0, Weight::Medium, p.text_sub);
    draw_text(&painter, pos2(tc.left() + 18.0, tc.top() + 56.0), Align2::LEFT_CENTER, &fmt_taka(total, lang), 26.0, Weight::Bold, p.danger);
    let cnt_s = if lang == Lang::Bn { format!("{}টি খরচ", fmt_num(matched.len(), lang)) } else { format!("{} items", matched.len()) };
    draw_text(&painter, pos2(tc.right() - 18.0, tc.center().y), Align2::RIGHT_CENTER, &cnt_s, 12.5, Weight::SemiBold, p.text_sub);
    y += 96.0;

    // Simple 12-Month Bars in Year Mode
    if app.report_mode == ReportMode::Year {
        let br = Rect::from_min_size(pos2(x, y), vec2(w, 134.0));
        painter.rect_filled(br, CornerRadius::same(16), p.card);
        let max_m = month_totals.iter().copied().max().unwrap_or(0).max(100_00) as f32;
        let cw = (w - 16.0) / 12.0;
        let bw = (cw * 0.56).clamp(8.0, 16.0);
        let bot_y = br.bottom() - 26.0;
        let max_h = 84.0;
        for m in 1..=12u32 {
            let val = month_totals[(m - 1) as usize];
            let cx = br.left() + 8.0 + (m as f32 - 0.5) * cw;
            let h = ((val as f32 / max_m) * max_h).max(if val > 0 { 6.0 } else { 3.0 });
            let bar_r = Rect::from_min_max(pos2(cx - bw * 0.5, bot_y - h), pos2(cx + bw * 0.5, bot_y));
            let col = if val > 0 { p.accent } else { p.card_alt };
            painter.rect_filled(bar_r, CornerRadius::same(4), col);
            draw_text(&painter, pos2(cx, bot_y + 12.0), Align2::CENTER_CENTER, month_compact(m, lang), 10.0, Weight::Medium, p.text_muted);
            let slot = Rect::from_min_max(pos2(cx - cw * 0.5, br.top()), pos2(cx + cw * 0.5, br.bottom()));
            if ui.interact(slot, ui.id().with(("ym_bar", m)), Sense::click()).clicked() && !app.scroll_report.just_dragged() {
                app.rep_month = m;
                app.report_mode = ReportMode::Month;
                app.scroll_report.reset();
                haptic(HapticKind::Tick);
            }
        }
        y += 146.0;
    }

    // Simple Category Bars (only in Month / Year when non-empty)
    if app.report_mode != ReportMode::Day && !cat_map.is_empty() && total > 0 {
        let mut cats: Vec<(Category, i64)> = cat_map.into_iter().collect();
        cats.sort_by(|a, b| b.1.cmp(&a.1));
        let ch = 20.0 + cats.len() as f32 * 30.0;
        let cr = Rect::from_min_size(pos2(x, y), vec2(w, ch));
        painter.rect_filled(cr, CornerRadius::same(16), p.card);
        let mut cy = cr.top() + 18.0;
        for (cat, amt) in cats {
            let col = rgb(cat.color());
            draw_text(&painter, pos2(cr.left() + 14.0, cy), Align2::LEFT_CENTER, cat.name(lang), 12.0, Weight::Medium, p.text);
            let bar_r = Rect::from_min_size(pos2(cr.left() + 92.0, cy - 3.5), vec2((w - 186.0).max(60.0), 7.0));
            painter.rect_filled(bar_r, CornerRadius::same(4), p.card_alt);
            let frac = (amt as f32 / total as f32).clamp(0.0, 1.0);
            painter.rect_filled(Rect::from_min_size(bar_r.min, vec2(bar_r.width() * frac, 7.0)), CornerRadius::same(4), col);
            draw_text(&painter, pos2(cr.right() - 14.0, cy), Align2::RIGHT_CENTER, &fmt_taka(amt, lang), 12.0, Weight::SemiBold, p.text_sub);
            cy += 30.0;
        }
        y += ch + 14.0;
    }

    // Expense Rows (date-grouped)
    if matched.is_empty() {
        draw_text(&painter, pos2(x + w * 0.5, y + 32.0), Align2::CENTER_CENTER, tr(lang, "এই সময়ে কোনো খরচ নেই", "No expenses for this period"), 13.5, Weight::Medium, p.text_muted);
        y += 70.0;
    } else {
        let mut last_date: Option<NaiveDate> = None;
        let mut tapped_id = None;
        let shown = matched.len().min(200);
        for &idx in matched.iter().take(shown) {
            let e = &app.data.expenses[idx];
            if app.report_mode != ReportMode::Day && last_date != Some(e.date) {
                last_date = Some(e.date);
                if y + 24.0 >= vp.top() - 20.0 && y <= vp.bottom() + 20.0 {
                    draw_text(&painter, pos2(x + 2.0, y + 12.0), Align2::LEFT_CENTER, &fmt_date_group(e.date, today, lang), 11.5, Weight::SemiBold, p.text_muted);
                }
                y += 26.0;
            }
            let rr = Rect::from_min_size(pos2(x, y), vec2(w, 60.0));
            if rr.bottom() >= vp.top() - 20.0 && rr.top() <= vp.bottom() + 20.0 {
                if draw_expense_row(ui, rr, e, lang, p) && !app.scroll_report.just_dragged() {
                    tapped_id = Some(e.id);
                }
            }
            y += 68.0;
        }
        if let Some(id) = tapped_id {
            app.selected_id = Some(id);
            haptic(HapticKind::Tick);
        }
    }

    (y + scroll_y - vp.top()) + 136.0
}

fn draw_settings(app: &mut KhorochApp, ui: &mut Ui, vp: Rect, p: &Palette) {
    let lang = app.data.lang;
    let pad = 16.0;
    let x = vp.left() + pad;
    let w = vp.width() - pad * 2.0;
    let mut y = vp.top() + 14.0;
    let painter = ui.painter().clone();

    draw_text(&painter, pos2(x, y + 12.0), Align2::LEFT_CENTER, tr(lang, "সেটিংস", "Settings"), 22.0, Weight::Bold, p.text);
    y += 48.0;

    let rows: [(&str, &str, &str); 3] = [
        ("theme", tr(lang, "থিম", "Theme"), if app.data.theme == ThemeMode::Dark { tr(lang, "ডার্ক মোড", "Dark Mode") } else { tr(lang, "লাইট মোড", "Light Mode") }),
        ("lang", tr(lang, "ভাষা", "Language"), if lang == Lang::Bn { "বাংলা" } else { "English" }),
        ("csv", tr(lang, "CSV এক্সপোর্ট", "Export CSV"), tr(lang, "Downloads/Khoroch ফোল্ডারে সেভ করুন", "Save to Downloads/Khoroch")),
    ];

    for (tag, title, val) in rows {
        let r = Rect::from_min_size(pos2(x, y), vec2(w, 60.0));
        painter.rect_filled(r, CornerRadius::same(16), p.card);
        draw_text(&painter, pos2(r.left() + 16.0, r.center().y - 9.0), Align2::LEFT_CENTER, title, 14.5, Weight::SemiBold, p.text);
        draw_text(&painter, pos2(r.left() + 16.0, r.center().y + 11.0), Align2::LEFT_CENTER, val, 11.5, Weight::Regular, p.text_sub);
        if ui.interact(r, ui.id().with(("set", tag)), Sense::click()).clicked() {
            match tag {
                "theme" => {
                    app.data.theme = if app.data.theme == ThemeMode::Dark { ThemeMode::Light } else { ThemeMode::Dark };
                    set_system_bars_dark(app.data.theme == ThemeMode::Dark);
                    app.save();
                }
                "lang" => {
                    app.data.lang = if lang == Lang::Bn { Lang::En } else { Lang::Bn };
                    app.save();
                }
                "csv" => {
                    let csv = export_csv(&app.data.expenses, lang);
                    share_text("khoroch.csv", "text/csv", &csv);
                    app.show_toast(tr(lang, "CSV সেভ হচ্ছে...", "Saving CSV..."), None);
                }
                _ => {}
            }
            haptic(HapticKind::Tick);
        }
        y += 69.0;
    }

    // Clear all (2-tap confirm)
    y += 12.0;
    let clr = Rect::from_min_size(pos2(x, y), vec2(w, 48.0));
    painter.rect_filled(clr, CornerRadius::same(14), p.danger_soft);
    let lbl = if app.confirm_clear {
        tr(lang, "আবার ট্যাপ করে সব মুছে ফেলুন", "Tap again to delete all")
    } else {
        tr(lang, "সব হিসাব মুছে ফেলুন", "Delete All Expenses")
    };
    draw_text(&painter, clr.center(), Align2::CENTER_CENTER, lbl, 13.5, Weight::Bold, p.danger);
    if ui.interact(clr, ui.id().with("set_clear"), Sense::click()).clicked() {
        if app.confirm_clear {
            app.data.expenses.clear();
            app.confirm_clear = false;
            app.save();
            app.show_toast(tr(lang, "সব হিসাব মুছে ফেলা হয়েছে", "All cleared"), None);
        } else {
            app.confirm_clear = true;
        }
        haptic(HapticKind::Tick);
    }

    draw_text(&painter, pos2(x + w * 0.5, vp.bottom() - 90.0), Align2::CENTER_CENTER, tr(lang, "খরচ — ১০০% অফলাইন, পিউর রাস্ট", "Khoroch — 100% Offline, Pure Rust"), 11.5, Weight::Medium, p.text_muted);
}

fn draw_expense_row(ui: &mut Ui, r: Rect, e: &Expense, lang: Lang, p: &Palette) -> bool {
    let painter = ui.painter().clone();
    painter.rect_filled(r, CornerRadius::same(14), p.card);
    let col = rgb(e.category.color());
    let ic = Rect::from_center_size(pos2(r.left() + 28.0, r.center().y), vec2(36.0, 36.0));
    painter.rect_filled(ic, CornerRadius::same(11), with_alpha(col, 0.16));
    draw_cat_icon(&painter, e.category.icon(), ic.center(), 18.0, col);

    let amt_s = fmt_taka(e.amount_minor, lang);
    let max_w = (r.width() - 150.0).max(80.0);
    let title = if !e.note.trim().is_empty() { e.note.trim() } else { e.category.name(lang) };
    draw_text_clipped(&painter, pos2(ic.right() + 12.0, r.center().y - 9.0), Align2::LEFT_CENTER, title, 14.0, Weight::SemiBold, p.text, max_w);
    let sub = format!("{}, {}", e.category.name(lang), e.time_label(lang));
    draw_text_clipped(&painter, pos2(ic.right() + 12.0, r.center().y + 11.0), Align2::LEFT_CENTER, &sub, 11.0, Weight::Regular, p.text_muted, max_w);

    draw_text(&painter, pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, &amt_s, 15.0, Weight::Bold, p.text);
    ui.interact(r, ui.id().with(("erow", e.id)), Sense::click()).clicked()
}

fn draw_bottom_bar(app: &mut KhorochApp, ui: &mut Ui, full: Rect, bot: f32, bar_h: f32, p: &Palette) {
    let painter = ui.painter().clone();
    let lang = app.data.lang;
    let bar_r = Rect::from_min_max(pos2(full.left(), full.bottom() - bot - bar_h), pos2(full.right(), full.bottom()));
    painter.rect_filled(bar_r, CornerRadius::ZERO, p.card);
    painter.line_segment([bar_r.left_top(), bar_r.right_top()], Stroke::new(1.0_f32, p.border));

    let tw = full.width() / 3.0;
    let items = [
        (Tab::Today, tr(lang, "আজ", "Today")),
        (Tab::Report, tr(lang, "হিসাব", "Report")),
        (Tab::Settings, tr(lang, "সেটিংস", "Settings")),
    ];
    for (i, (tab, lbl)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(full.left() + i as f32 * tw, bar_r.top()), vec2(tw, bar_h));
        let active = app.tab == *tab;
        let col = if active { p.accent } else { p.text_muted };
        let ic = pos2(r.center().x, r.top() + 21.0);
        match tab {
            Tab::Today => draw_tab_today(&painter, ic, 19.0, col),
            Tab::Report => draw_tab_report(&painter, ic, 19.0, col),
            Tab::Settings => draw_tab_settings(&painter, ic, 19.0, col),
        }
        draw_text(&painter, pos2(r.center().x, r.top() + 43.0), Align2::CENTER_CENTER, lbl, 11.0, if active { Weight::Bold } else { Weight::Medium }, col);
        if ui.interact(r, ui.id().with(("tab", i)), Sense::click()).clicked() && app.tab != *tab {
            app.tab = *tab;
            app.confirm_clear = false;
            haptic(HapticKind::Tick);
        }
    }
}

fn draw_add_sheet(app: &mut KhorochApp, ui: &mut Ui, full: Rect, t: f32, p: &Palette) {
    let painter = ui.painter().clone();
    let lang = app.data.lang;
    let is_bn = lang == Lang::Bn;
    let ease = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);

    painter.rect_filled(full, CornerRadius::ZERO, with_alpha(p.scrim, 0.7 * ease));
    let sheet_h = (full.height() - app.insets.top - 24.0).min(548.0);
    let sheet = Rect::from_min_max(pos2(full.left(), full.bottom() - sheet_h * ease), full.max);

    if ui.interact(Rect::from_min_max(full.min, pos2(full.right(), sheet.top())), ui.id().with("add_scrim"), Sense::click()).clicked() {
        app.add_open = false;
        return;
    }
    let _ = ui.interact(sheet, ui.id().with("add_bg"), Sense::click());

    let rnd = CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 };
    painter.rect_filled(sheet, rnd, p.card);

    let pad = 16.0;
    let x = sheet.left() + pad;
    let w = sheet.width() - pad * 2.0;
    let mut y = sheet.top() + 18.0;

    // Header
    draw_text(&painter, pos2(x, y + 12.0), Align2::LEFT_CENTER, if app.draft.editing_id.is_some() { tr(lang, "খরচ এডিট করুন", "Edit Expense") } else { tr(lang, "খরচ লিখুন", "Add Expense") }, 17.5, Weight::Bold, p.text);
    let xr = Rect::from_center_size(pos2(x + w - 16.0, y + 12.0), vec2(32.0, 32.0));
    painter.rect_filled(xr, CornerRadius::same(10), p.card_alt);
    draw_close(&painter, xr.center(), 14.0, p.text_sub);
    if ui.interact(xr, ui.id().with("add_x"), Sense::click()).clicked() {
        app.add_open = false;
        return;
    }
    y += 38.0;

    // Big Clean Amount Box
    let ab = Rect::from_min_size(pos2(x, y), vec2(w, 60.0));
    painter.rect_filled(ab, CornerRadius::same(14), p.bg);
    let disp = if app.draft.digits.is_empty() {
        tr(lang, "০ টাকা", "Tk 0").to_string()
    } else if is_bn {
        format!("{} টাকা", localize_digits(&app.draft.digits, true))
    } else {
        format!("Tk {}", app.draft.digits)
    };
    draw_text(&painter, pos2(ab.right() - 16.0, ab.center().y), Align2::RIGHT_CENTER, &disp, 30.0, Weight::Bold, if app.draft.digits.is_empty() { p.text_muted } else { p.accent });
    y += 70.0;

    // 4x2 Simple Category Grid
    let cw = (w - 18.0) / 4.0;
    for (i, &cat) in Category::ALL.iter().enumerate() {
        let col_i = (i % 4) as f32;
        let row_i = (i / 4) as f32;
        let cr = Rect::from_min_size(pos2(x + col_i * (cw + 6.0), y + row_i * 42.0), vec2(cw, 36.0));
        let sel = app.draft.category == cat;
        let cc = rgb(cat.color());
        painter.rect_filled(cr, CornerRadius::same(10), if sel { with_alpha(cc, 0.22) } else { p.card_alt });
        if sel {
            painter.rect_stroke(cr, CornerRadius::same(10), Stroke::new(1.2_f32, cc), egui::StrokeKind::Inside);
        }
        draw_text_clipped(&painter, cr.center(), Align2::CENTER_CENTER, cat.name(lang), 11.5, if sel { Weight::Bold } else { Weight::Medium }, if sel { cc } else { p.text_sub }, cw - 6.0);
        if ui.interact(cr, ui.id().with(("cat_p", i)), Sense::click()).clicked() {
            app.draft.category = cat;
            haptic(HapticKind::Tick);
        }
    }
    y += 92.0;

    // Date & Note row
    let dw = 148.0;
    let dr = Rect::from_min_size(pos2(x, y), vec2(dw, 38.0));
    painter.rect_filled(dr, CornerRadius::same(11), p.bg);
    draw_calendar(&painter, pos2(dr.left() + 16.0, dr.center().y), 14.0, p.accent);
    let today = today_date();
    let dlbl = if app.draft.date == today {
        tr(lang, "আজ", "Today").into()
    } else if app.draft.date == today - Duration::days(1) {
        tr(lang, "গতকাল", "Yesterday").into()
    } else {
        fmt_date(app.draft.date, lang)
    };
    draw_text_clipped(&painter, pos2(dr.left() + 30.0, dr.center().y), Align2::LEFT_CENTER, &dlbl, 12.0, Weight::SemiBold, p.text, dw - 34.0);
    if ui.interact(dr, ui.id().with("ad_date"), Sense::click()).clicked() {
        app.cal_target = Some(CalTarget::AddDate);
        app.cal_year = app.draft.date.year();
        app.cal_month = app.draft.date.month();
        haptic(HapticKind::Tick);
    }

    let nr = Rect::from_min_size(pos2(dr.right() + 8.0, y), vec2(w - dw - 8.0, 38.0));
    painter.rect_filled(nr, CornerRadius::same(11), p.bg);
    let ntxt = if app.draft.note.is_empty() { tr(lang, "নোট লিখুন (ঐচ্ছিক)", "Note (optional)") } else { &app.draft.note };
    draw_text_clipped(&painter, pos2(nr.left() + 12.0, nr.center().y), Align2::LEFT_CENTER, ntxt, 12.0, Weight::Regular, if app.draft.note.is_empty() { p.text_muted } else { p.text }, nr.width() - 20.0);
    if ui.interact(nr, ui.id().with("ad_note"), Sense::click()).clicked() {
        open_text_prompt("note", tr(lang, "নোট লিখুন", "Add Note"), &app.draft.note, tr(lang, "যেমন: রিকশা ভাড়া, নাস্তা", "e.g. lunch, bus"), p.is_dark);
        haptic(HapticKind::Tick);
    }
    y += 48.0;

    // Simple 3x4 Numeric Keypad
    let save_h = 48.0;
    let bot_pad = app.insets.bottom.max(10.0) + 10.0;
    let avail = (sheet.bottom() - bot_pad - save_h - 10.0 - y).clamp(150.0, 212.0);
    let kw = (w - 14.0) / 3.0;
    let kh = (avail - 21.0) / 4.0;
    let keys = [["7", "8", "9"], ["4", "5", "6"], ["1", "2", "3"], [".", "0", "⌫"]];
    for (ri, row) in keys.iter().enumerate() {
        for (ci, &k) in row.iter().enumerate() {
            let kr = Rect::from_min_size(pos2(x + ci as f32 * (kw + 7.0), y + ri as f32 * (kh + 7.0)), vec2(kw, kh));
            painter.rect_filled(kr, CornerRadius::same(12), p.card_alt);
            if k == "⌫" {
                draw_backspace(&painter, kr.center(), 20.0, p.text_sub);
            } else {
                draw_text(&painter, kr.center(), Align2::CENTER_CENTER, &localize_digits(k, is_bn), 22.0, Weight::Bold, p.text);
            }
            if ui.interact(kr, ui.id().with(("num", ri, ci)), Sense::click()).clicked() {
                if k == "⌫" {
                    app.draft.digits.pop();
                } else if k == "." {
                    if !app.draft.digits.contains('.') && app.draft.digits.len() < 10 {
                        if app.draft.digits.is_empty() {
                            app.draft.digits.push('0');
                        }
                        app.draft.digits.push('.');
                    }
                } else if app.draft.digits.len() < 10 {
                    app.draft.digits.push_str(k);
                }
                haptic(HapticKind::Tick);
            }
        }
    }

    // Save button
    let sr = Rect::from_min_size(pos2(x, y + avail + 10.0), vec2(w, save_h));
    painter.rect_filled(sr, CornerRadius::same(14), p.accent);
    draw_text(&painter, sr.center(), Align2::CENTER_CENTER, tr(lang, "সেভ করুন", "Save"), 15.5, Weight::Bold, p.accent_fg);
    if ui.interact(sr, ui.id().with("ad_save"), Sense::click()).clicked() {
        if let Ok(val) = app.draft.digits.parse::<f64>() {
            if val > 0.0 && val < 999_999_999.0 {
                let minor = (val * 100.0).round() as i64;
                if let Some(eid) = app.draft.editing_id {
                    if let Some(ex) = app.data.expenses.iter_mut().find(|e| e.id == eid) {
                        ex.amount_minor = minor;
                        ex.category = app.draft.category;
                        ex.date = app.draft.date;
                        ex.note = app.draft.note.trim().to_string();
                    }
                    app.show_toast(tr(lang, "আপডেট হয়েছে", "Updated"), None);
                } else {
                    app.data.add_expense(minor, app.draft.category, app.draft.date, app.draft.note.trim().to_string());
                    app.show_toast(tr(lang, "সেভ হয়েছে", "Saved"), None);
                }
                app.save();
                app.add_open = false;
                haptic(HapticKind::Success);
            }
        } else {
            haptic(HapticKind::Error);
        }
    }
}

fn draw_detail_dialog(app: &mut KhorochApp, ui: &mut Ui, full: Rect, id: u64, p: &Palette) {
    let Some(e) = app.data.expenses.iter().find(|x| x.id == id).cloned() else {
        app.selected_id = None;
        return;
    };
    let lang = app.data.lang;
    let painter = ui.painter().clone();
    painter.rect_filled(full, CornerRadius::ZERO, p.scrim);
    let cw = (full.width() - 40.0).min(360.0);
    let card = Rect::from_center_size(full.center(), vec2(cw, 224.0));
    if ui.interact(Rect::from_min_max(full.min, pos2(full.right(), card.top())), ui.id().with("dt_t"), Sense::click()).clicked()
        || ui.interact(Rect::from_min_max(pos2(full.left(), card.bottom()), full.max), ui.id().with("dt_b"), Sense::click()).clicked()
    {
        app.selected_id = None;
        return;
    }
    let _ = ui.interact(card, ui.id().with("dt_c"), Sense::click());
    painter.rect_filled(card, CornerRadius::same(20), p.card);
    draw_text(&painter, pos2(card.center().x, card.top() + 36.0), Align2::CENTER_CENTER, e.category.name(lang), 14.0, Weight::SemiBold, p.text_sub);
    draw_text(&painter, pos2(card.center().x, card.top() + 74.0), Align2::CENTER_CENTER, &fmt_taka(e.amount_minor, lang), 28.0, Weight::Bold, p.text);
    let info = format!("{}, {}", fmt_date(e.date, lang), e.time_label(lang));
    draw_text(&painter, pos2(card.center().x, card.top() + 108.0), Align2::CENTER_CENTER, &info, 12.0, Weight::Regular, p.text_muted);
    if !e.note.trim().is_empty() {
        draw_text_clipped(&painter, pos2(card.center().x, card.top() + 132.0), Align2::CENTER_CENTER, &e.note, 13.0, Weight::Medium, p.text, cw - 36.0);
    }

    let bw = (cw - 38.0) * 0.5;
    let by = card.bottom() - 56.0;
    let eb = Rect::from_min_size(pos2(card.left() + 14.0, by), vec2(bw, 42.0));
    painter.rect_filled(eb, CornerRadius::same(12), p.accent_soft);
    draw_text(&painter, eb.center(), Align2::CENTER_CENTER, tr(lang, "এডিট", "Edit"), 13.5, Weight::Bold, p.accent);
    if ui.interact(eb, ui.id().with("dt_edit"), Sense::click()).clicked() {
        app.draft = Draft::from_expense(&e);
        app.selected_id = None;
        app.add_open = true;
    }

    let db = Rect::from_min_size(pos2(eb.right() + 10.0, by), vec2(bw, 42.0));
    painter.rect_filled(db, CornerRadius::same(12), p.danger_soft);
    draw_text(&painter, db.center(), Align2::CENTER_CENTER, tr(lang, "মুছুন", "Delete"), 13.5, Weight::Bold, p.danger);
    if ui.interact(db, ui.id().with("dt_del"), Sense::click()).clicked() {
        app.data.expenses.retain(|x| x.id != e.id);
        app.selected_id = None;
        app.save();
        app.show_toast(tr(lang, "মুছে ফেলা হয়েছে", "Deleted"), Some(e));
    }
}

fn draw_calendar_dialog(app: &mut KhorochApp, ui: &mut Ui, full: Rect, target: CalTarget, p: &Palette) {
    let lang = app.data.lang;
    let painter = ui.painter().clone();
    painter.rect_filled(full, CornerRadius::ZERO, p.scrim);
    let cw = (full.width() - 32.0).min(360.0);
    let card = Rect::from_center_size(full.center(), vec2(cw, 356.0));
    let _ = ui.interact(card, ui.id().with("cm_bg"), Sense::click());
    painter.rect_filled(card, CornerRadius::same(22), p.card);

    let prev = Rect::from_center_size(pos2(card.left() + 28.0, card.top() + 30.0), vec2(34.0, 34.0));
    let next = Rect::from_center_size(pos2(card.right() - 28.0, card.top() + 30.0), vec2(34.0, 34.0));
    painter.rect_filled(prev, CornerRadius::same(10), p.card_alt);
    painter.rect_filled(next, CornerRadius::same(10), p.card_alt);
    draw_chevron(&painter, prev.center(), 13.0, p.accent, -1);
    draw_chevron(&painter, next.center(), 13.0, p.accent, 1);
    draw_text(&painter, pos2(card.center().x, card.top() + 30.0), Align2::CENTER_CENTER, &localize_digits(&format!("{} {}", month_short(app.cal_month, lang), app.cal_year), lang == Lang::Bn), 15.5, Weight::Bold, p.text);
    if ui.interact(prev, ui.id().with("cp"), Sense::click()).clicked() {
        let d = add_months(NaiveDate::from_ymd_opt(app.cal_year, app.cal_month, 1).unwrap(), -1);
        app.cal_year = d.year();
        app.cal_month = d.month();
    }
    if ui.interact(next, ui.id().with("cn"), Sense::click()).clicked() {
        let d = add_months(NaiveDate::from_ymd_opt(app.cal_year, app.cal_month, 1).unwrap(), 1);
        app.cal_year = d.year();
        app.cal_month = d.month();
    }

    let mut days_with_data = HashSet::new();
    for e in &app.data.expenses {
        if e.date.year() == app.cal_year && e.date.month() == app.cal_month {
            days_with_data.insert(e.date.day());
        }
    }

    let sel_d = if target == CalTarget::AddDate { app.draft.date } else { app.rep_date };
    let today = app.cache.today_date;
    let gx = card.left() + 10.0;
    let gw = cw - 20.0;
    let cell_w = gw / 7.0;
    let hdr_y = card.top() + 66.0;
    let hdrs = if lang == Lang::Bn { ["শ", "র", "সো", "ম", "বু", "বৃ", "শু"] } else { ["Sa", "Su", "Mo", "Tu", "We", "Th", "Fr"] };
    for (i, h) in hdrs.iter().enumerate() {
        draw_text(&painter, pos2(gx + (i as f32 + 0.5) * cell_w, hdr_y), Align2::CENTER_CENTER, h, 11.5, Weight::SemiBold, p.text_muted);
    }

    let first = NaiveDate::from_ymd_opt(app.cal_year, app.cal_month, 1).unwrap();
    let start_col = sat_first_weekday(first);
    let dim = days_in_month(app.cal_year, app.cal_month);
    let cell_h = 36.0;
    for d in 1..=dim {
        let idx = start_col + (d as usize - 1);
        let col = (idx % 7) as f32;
        let row = (idx / 7) as f32;
        let date = NaiveDate::from_ymd_opt(app.cal_year, app.cal_month, d).unwrap();
        let cell = Rect::from_min_size(pos2(gx + col * cell_w, hdr_y + 16.0 + row * cell_h), vec2(cell_w, cell_h));
        let is_sel = date == sel_d;
        if is_sel {
            painter.rect_filled(cell.shrink(3.0), CornerRadius::same(10), p.accent);
        } else if date == today {
            painter.rect_stroke(cell.shrink(3.0), CornerRadius::same(10), Stroke::new(1.2_f32, p.accent), egui::StrokeKind::Inside);
        }
        draw_text(&painter, cell.center() + vec2(0.0, if days_with_data.contains(&d) { -2.5 } else { 0.0 }), Align2::CENTER_CENTER, &fmt_num(d, lang), 12.5, if is_sel { Weight::Bold } else { Weight::Medium }, if is_sel { p.accent_fg } else { p.text });
        if days_with_data.contains(&d) {
            painter.circle_filled(cell.center() + vec2(0.0, 9.0), 2.2, if is_sel { p.accent_fg } else { p.danger });
        }
        if ui.interact(cell, ui.id().with(("cd", d)), Sense::click()).clicked() {
            match target {
                CalTarget::AddDate => app.draft.date = date,
                CalTarget::ReportDate => {
                    app.rep_date = date;
                    app.rep_year = date.year();
                    app.rep_month = date.month();
                    app.report_mode = ReportMode::Day;
                }
            }
            app.cal_target = None;
            haptic(HapticKind::Tick);
        }
    }

    let cls = Rect::from_center_size(pos2(card.center().x, card.bottom() - 26.0), vec2(cw - 40.0, 36.0));
    painter.rect_filled(cls, CornerRadius::same(11), p.card_alt);
    draw_text(&painter, cls.center(), Align2::CENTER_CENTER, tr(lang, "বন্ধ করুন", "Close"), 13.0, Weight::SemiBold, p.text_sub);
    if ui.interact(cls, ui.id().with("cm_cls"), Sense::click()).clicked() {
        app.cal_target = None;
    }
}
