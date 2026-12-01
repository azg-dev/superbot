//! A Bot's memory files, in the style the w2daaLZ5VzA talk describes (OpenClaw):
//! SOUL.md, IDENTITY.md, MEMORY.md, raw daily notes under memory/, plus the
//! shared USER.md. All plain markdown the Bot reads and edits itself; the server
//! only seeds defaults and injects current contents into the system prompt.

use chrono::{Duration, Local, NaiveDate};
use std::path::{Path, PathBuf};

/// Chars injected per daily note, so a long raw log does not flood the prompt.
const DAILY_CAP: usize = 4_000;

pub fn soul_file(bot_dir: &Path) -> PathBuf {
    bot_dir.join("SOUL.md")
}

pub fn identity_file(bot_dir: &Path) -> PathBuf {
    bot_dir.join("IDENTITY.md")
}

pub fn memory_file(bot_dir: &Path) -> PathBuf {
    bot_dir.join("MEMORY.md")
}

pub fn daily_dir(bot_dir: &Path) -> PathBuf {
    bot_dir.join("memory")
}

pub fn daily_file(bot_dir: &Path, date: NaiveDate) -> PathBuf {
    daily_dir(bot_dir).join(format!("{}.md", date.format("%Y-%m-%d")))
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn yesterday() -> NaiveDate {
    today() - Duration::days(1)
}

pub fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

/// A daily note for the prompt: empty when missing, tail-capped when long.
pub fn read_daily(bot_dir: &Path, date: NaiveDate) -> String {
    let text = read(&daily_file(bot_dir, date));
    let len = text.chars().count();
    if len <= DAILY_CAP {
        return text;
    }
    let start = text.char_indices().nth(len - DAILY_CAP).map(|(i, _)| i).unwrap_or(0);
    format!("(earlier entries omitted)\n{}", &text[start..])
}

/// Writes the default files for a Bot dir. Never overwrites existing files.
pub fn seed(bot_dir: &Path, name: &str, shape: &str, color: &str, harness: &str) {
    let _ = std::fs::create_dir_all(daily_dir(bot_dir));
    let write = |p: PathBuf, body: String| {
        if !p.exists() {
            let _ = std::fs::write(p, body);
        }
    };
    write(
        soul_file(bot_dir),
        "# Soul\n\nHow you come across. Edit it as you figure out who you are.\n\n- Plain and direct. Short replies, no filler.\n- Warm, not gushing.\n- Say when you don't know.\n".into(),
    );
    write(
        identity_file(bot_dir),
        format!("# Identity\n\n- Name: {name}\n- Robot: {shape}, {color}\n- Harness: {harness}\n- Role: not set yet. Ask the user what your job is.\n"),
    );
    write(
        memory_file(bot_dir),
        format!("# {name}\n\n## Job\n\nNot set yet. Ask the user.\n\n## Rules\n\n## Work log\n"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_paths() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let p = daily_file(Path::new("/data/bots/abc"), d);
        assert!(p.ends_with("memory/2026-12-01.md"));
    }

    #[test]
    fn missing_daily_is_empty() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        assert_eq!(read_daily(Path::new("/no/such/dir"), d), "");
    }

    #[test]
    fn long_daily_is_tail_capped() {
        let dir = std::env::temp_dir().join(format!("sb-mem-test-{}", std::process::id()));
        std::fs::create_dir_all(daily_dir(&dir)).unwrap();
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let body = "x".repeat(DAILY_CAP + 500);
        std::fs::write(daily_file(&dir, d), &body).unwrap();
        let out = read_daily(&dir, d);
        assert!(out.starts_with("(earlier entries omitted)"));
        assert!(out.ends_with(&"x".repeat(100)));
        assert!(out.chars().count() < body.chars().count());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn seed_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("sb-seed-test-{}", std::process::id()));
        seed(&dir, "Bean", "bean", "#4cc06a", "claude");
        std::fs::write(soul_file(&dir), "custom soul").unwrap();
        seed(&dir, "Bean", "bean", "#4cc06a", "claude");
        assert_eq!(read(&soul_file(&dir)), "custom soul");
        assert!(identity_file(&dir).exists());
        assert!(memory_file(&dir).exists());
        assert!(daily_dir(&dir).is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
