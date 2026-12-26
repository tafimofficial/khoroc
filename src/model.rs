use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Food,
    Grocery,
    Transport,
    Bills,
    Shopping,
    Health,
    Tea,
    Other,
}

impl Category {
    pub const ALL: &'static [Category] = &[
        Category::Food,
        Category::Grocery,
        Category::Transport,
        Category::Bills,
        Category::Shopping,
        Category::Health,
        Category::Tea,
        Category::Other,
    ];

    pub fn name(self, lang: Lang) -> &'static str {
        match (lang, self) {
            (Lang::Bn, Category::Food) => "খাবার",
            (Lang::Bn, Category::Grocery) => "বাজার",
            (Lang::Bn, Category::Transport) => "যাতায়াত",
            (Lang::Bn, Category::Bills) => "বিল",
            (Lang::Bn, Category::Shopping) => "কেনাকাটা",
            (Lang::Bn, Category::Health) => "স্বাস্থ্য",
            (Lang::Bn, Category::Tea) => "চা-নাস্তা",
            (Lang::Bn, Category::Other) => "অন্যান্য",
            (Lang::En, Category::Food) => "Food",
            (Lang::En, Category::Grocery) => "Grocery",
            (Lang::En, Category::Transport) => "Transport",
            (Lang::En, Category::Bills) => "Bills",
            (Lang::En, Category::Shopping) => "Shopping",
            (Lang::En, Category::Health) => "Health",
            (Lang::En, Category::Tea) => "Tea & Snacks",
            (Lang::En, Category::Other) => "Other",
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            Category::Food => [244, 114, 132],
            Category::Grocery => [52, 211, 153],
            Category::Transport => [56, 189, 248],
            Category::Bills => [251, 191, 36],
            Category::Shopping => [192, 132, 252],
            Category::Health => [244, 114, 182],
            Category::Tea => [217, 155, 98],
            Category::Other => [148, 163, 184],
        }
    }

    pub fn icon(self) -> crate::icons::SimpleIcon {
        use crate::icons::SimpleIcon;
        match self {
            Category::Food => SimpleIcon::Food,
            Category::Grocery => SimpleIcon::Grocery,
            Category::Transport => SimpleIcon::Transport,
            Category::Bills => SimpleIcon::Bills,
            Category::Shopping => SimpleIcon::Shopping,
            Category::Health => SimpleIcon::Health,
            Category::Tea => SimpleIcon::Tea,
            Category::Other => SimpleIcon::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    Bn,
    En,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::Bn
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Dark
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expense {
    pub id: u64,
    /// Stored in paisa (amount * 100), always positive.
    pub amount_minor: i64,
    pub category: Category,
    pub date: NaiveDate,
    pub time_secs: u32,
    pub note: String,
}

impl Expense {
    pub fn time_label(&self, lang: Lang) -> String {
        let h = (self.time_secs / 3600) % 24;
        let m = (self.time_secs % 3600) / 60;
        let (h12, ampm) = match h {
            0 => (12, if lang == Lang::Bn { "রাত" } else { "AM" }),
            1..=11 => (h, if lang == Lang::Bn { "সকাল" } else { "AM" }),
            12..=16 => (if h == 12 { 12 } else { h - 12 }, if lang == Lang::Bn { "দুপুর" } else { "PM" }),
            17..=19 => (h - 12, if lang == Lang::Bn { "সন্ধ্যা" } else { "PM" }),
            _ => (h - 12, if lang == Lang::Bn { "রাত" } else { "PM" }),
        };
        let raw = if lang == Lang::Bn {
            format!("{} {}:{:02}", ampm, h12, m)
        } else {
            format!("{}:{:02} {}", h12, m, ampm)
        };
        localize_digits(&raw, lang == Lang::Bn)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub next_id: u64,
    pub lang: Lang,
    pub theme: ThemeMode,
    pub expenses: Vec<Expense>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            next_id: 1,
            lang: Lang::Bn,
            theme: ThemeMode::Dark,
            expenses: Vec::new(),
        }
    }
}

impl AppData {
    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn add_expense(&mut self, amount_minor: i64, category: Category, date: NaiveDate, note: String) -> u64 {
        let id = self.alloc_id();
        self.expenses.push(Expense {
            id,
            amount_minor,
            category,
            date,
            time_secs: now_time_secs(),
            note,
        });
        id
    }
}

pub fn today_date() -> NaiveDate {
    Local::now().date_naive()
}

pub fn now_time_secs() -> u32 {
    Local::now().time().num_seconds_from_midnight()
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|d| d.pred_opt()).map(|d| d.day()).unwrap_or(30)
}

pub fn add_months(date: NaiveDate, months: i32) -> NaiveDate {
    let total = date.year() * 12 + (date.month() as i32 - 1) + months;
    let y = total.div_euclid(12);
    let m = (total.rem_euclid(12) + 1) as u32;
    let d = date.day().min(days_in_month(y, m));
    NaiveDate::from_ymd_opt(y, m, d).unwrap_or(date)
}

pub fn sat_first_weekday(date: NaiveDate) -> usize {
    match date.weekday() {
        chrono::Weekday::Sat => 0,
        chrono::Weekday::Sun => 1,
        chrono::Weekday::Mon => 2,
        chrono::Weekday::Tue => 3,
        chrono::Weekday::Wed => 4,
        chrono::Weekday::Thu => 5,
        chrono::Weekday::Fri => 6,
    }
}

pub fn localize_digits(s: &str, bn: bool) -> String {
    if !bn {
        return s.to_string();
    }
    s.chars()
        .map(|c| match c {
            '0' => '০',
            '1' => '১',
            '2' => '২',
            '3' => '৩',
            '4' => '৪',
            '5' => '৫',
            '6' => '৬',
            '7' => '৭',
            '8' => '৮',
            '9' => '৯',
            o => o,
        })
        .collect()
}

pub fn fmt_num(n: impl std::fmt::Display, lang: Lang) -> String {
    localize_digits(&n.to_string(), lang == Lang::Bn)
}

pub fn fmt_taka(minor: i64, lang: Lang) -> String {
    let neg = minor < 0;
    let abs = minor.unsigned_abs();
    let whole = abs / 100;
    let frac = abs % 100;
    let grouped = group_bd(whole);
    let sign = if neg { "-" } else { "" };
    let raw = if lang == Lang::Bn {
        if frac == 0 {
            format!("{}{} টাকা", sign, grouped)
        } else {
            format!("{}{}.{:02} টাকা", sign, grouped, frac)
        }
    } else if frac == 0 {
        format!("{}Tk {}", sign, grouped)
    } else {
        format!("{}Tk {}.{:02}", sign, grouped, frac)
    };
    localize_digits(&raw, lang == Lang::Bn)
}

fn group_bd(n: u64) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let last3 = &s[len - 3..];
    let rest = &s[..len - 3];
    let rlen = rest.len();
    let mut out = String::with_capacity(len + len / 2);
    for (i, ch) in rest.chars().enumerate() {
        if i > 0 && (rlen - i) % 2 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.push(',');
    out.push_str(last3);
    out
}

pub fn month_short(m: u32, lang: Lang) -> &'static str {
    if lang == Lang::Bn {
        match m {
            1 => "জানুয়ারি",
            2 => "ফেব্রুয়ারি",
            3 => "মার্চ",
            4 => "এপ্রিল",
            5 => "মে",
            6 => "জুন",
            7 => "জুলাই",
            8 => "আগস্ট",
            9 => "সেপ্টেম্বর",
            10 => "অক্টোবর",
            11 => "নভেম্বর",
            12 => "ডিসেম্বর",
            _ => "-",
        }
    } else {
        match m {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "-",
        }
    }
}

pub fn month_compact(m: u32, lang: Lang) -> &'static str {
    if lang == Lang::Bn {
        ["জা", "ফে", "মা", "এ", "মে", "জুন", "জুল", "আগ", "সে", "অক", "নভ", "ডি"][(m.clamp(1, 12) - 1) as usize]
    } else {
        ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"][(m.clamp(1, 12) - 1) as usize]
    }
}

pub fn fmt_date(d: NaiveDate, lang: Lang) -> String {
    localize_digits(&format!("{} {} {}", d.day(), month_short(d.month(), lang), d.year()), lang == Lang::Bn)
}

pub fn fmt_date_group(d: NaiveDate, today: NaiveDate, lang: Lang) -> String {
    let ms = month_short(d.month(), lang);
    let raw = if lang == Lang::Bn {
        if d == today {
            format!("আজ, {} {}", d.day(), ms)
        } else if d == today - Duration::days(1) {
            format!("গতকাল, {} {}", d.day(), ms)
        } else {
            format!("{} {} {}", d.day(), ms, d.year())
        }
    } else if d == today {
        format!("Today, {} {}", d.day(), ms)
    } else if d == today - Duration::days(1) {
        format!("Yesterday, {} {}", d.day(), ms)
    } else {
        format!("{} {} {}", d.day(), ms, d.year())
    };
    localize_digits(&raw, lang == Lang::Bn)
}

pub fn tr(lang: Lang, bn: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Bn => bn,
        Lang::En => en,
    }
}
