use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub bookmarks: Vec<Bookmark>,
    pub recent_urls: Vec<String>,
    pub last_url: Option<String>,
    pub open_last_on_start: bool,
    pub always_on_top: bool,
    pub opacity: u8,
    pub width: u32,
    pub height: u32,
    pub language: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            bookmarks: vec![
                Bookmark {
                    title: String::from("Localhost :3000"),
                    url: String::from("http://localhost:3000"),
                },
                Bookmark {
                    title: String::from("Localhost :5173"),
                    url: String::from("http://localhost:5173"),
                },
                Bookmark {
                    title: String::from("YouTube"),
                    url: String::from("https://www.youtube.com"),
                },
                Bookmark {
                    title: String::from("GitHub"),
                    url: String::from("https://github.com"),
                },
            ],
            recent_urls: Vec::new(),
            last_url: None,
            open_last_on_start: false,
            always_on_top: false,
            opacity: 100,
            width: 1180,
            height: 740,
            language: None,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("SoftAntler").join("WebInWindow")
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

impl AppConfig {
    pub fn load() -> Self {
        let path = config_file_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        let cleaned = raw.trim_start_matches('\u{feff}');
        let mut cfg = serde_json::from_str::<AppConfig>(cleaned).unwrap_or_default();
        cfg.opacity = cfg.opacity.clamp(30, 100);
        cfg.width = cfg.width.clamp(360, 3840);
        cfg.height = cfg.height.clamp(260, 2160);
        cfg
    }

    pub fn save(&self) {
        let path = config_file_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn record_recent(&mut self, url: &str) {
        let trimmed = url.trim();
        if trimmed.is_empty() || trimmed == "about:blank" {
            return;
        }
        self.last_url = Some(trimmed.to_string());
        self.recent_urls.retain(|u| u != trimmed);
        self.recent_urls.insert(0, trimmed.to_string());
        self.recent_urls.truncate(8);
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return false;
        }
        if let Some(idx) = self.bookmarks.iter().position(|b| b.url == trimmed) {
            self.bookmarks.remove(idx);
            false
        } else {
            let clean_title = if title.trim().is_empty() {
                host_label(trimmed)
            } else {
                title.trim().to_string()
            };
            self.bookmarks.push(Bookmark {
                title: clean_title,
                url: trimmed.to_string(),
            });
            true
        }
    }

    pub fn add_bookmark(&mut self, title: &str, url: &str) {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return;
        }
        let clean_title = if title.trim().is_empty() {
            host_label(trimmed)
        } else {
            title.trim().to_string()
        };
        if let Some(existing) = self.bookmarks.iter_mut().find(|b| b.url == trimmed) {
            existing.title = clean_title;
        } else {
            self.bookmarks.push(Bookmark {
                title: clean_title,
                url: trimmed.to_string(),
            });
        }
    }

    pub fn remove_bookmark(&mut self, url: &str) {
        self.bookmarks.retain(|b| b.url != url);
    }
}

pub fn host_label(url: &str) -> String {
    let without_scheme = url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(url);
    let host = without_scheme
        .split('/')
        .next()
        .unwrap_or(without_scheme)
        .trim_start_matches("www.");
    if host.is_empty() {
        url.to_string()
    } else {
        host.to_string()
    }
}
