use crate::model::{AppData, Expense, Lang};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DATA_FILE: &str = "khoroch_simple_v2.json";
const BACKUP_FILE: &str = "khoroch_simple_v2.bak";
const TMP_FILE: &str = "khoroch_simple_v2.tmp";

pub struct Storage {
    dir: PathBuf,
}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { dir }
    }

    pub fn data_path(&self) -> PathBuf {
        self.dir.join(DATA_FILE)
    }

    pub fn backup_path(&self) -> PathBuf {
        self.dir.join(BACKUP_FILE)
    }

    pub fn load(&self) -> AppData {
        read_json(&self.data_path())
            .or_else(|| read_json(&self.backup_path()))
            .unwrap_or_default()
    }

    pub fn save(&self, data: &AppData) -> Result<(), String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_vec(data).map_err(|e| e.to_string())?;
        let tmp = self.dir.join(TMP_FILE);
        {
            let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
            f.write_all(&json).map_err(|e| e.to_string())?;
            let _ = f.sync_all();
        }
        let primary = self.data_path();
        if primary.exists() {
            let _ = fs::copy(&primary, self.backup_path());
        }
        fs::rename(&tmp, &primary).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn read_json(path: &Path) -> Option<AppData> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn export_csv(expenses: &[Expense], lang: Lang) -> String {
    let mut out = String::with_capacity(expenses.len() * 56 + 64);
    out.push_str("Date,Time,Category,Amount(BDT),Note\n");
    for e in expenses {
        let amt = format!("{:.2}", e.amount_minor as f64 / 100.0);
        let note = if e.note.contains(',') || e.note.contains('"') || e.note.contains('\n') {
            format!("\"{}\"", e.note.replace('"', "\"\""))
        } else {
            e.note.clone()
        };
        out.push_str(&format!("{},{},{},{},{}\n", e.date, e.time_label(Lang::En), e.category.name(lang), amt, note));
    }
    out
}
