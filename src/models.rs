use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, fmt};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoIndex {
    pub mods: Vec<RepoMod>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoMod {
    pub name: String,
    pub author: String,
    pub version: String,
    pub compatibility: String,
    pub description: String,
    #[serde(rename = "imageURL")]
    pub image_url: String,
    #[serde(rename = "readmeURL")]
    pub readme_url: String,
    pub files: RepoModFiles,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoModFiles {
    pub exmodz: Option<String>,
    pub pak: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryFolder {
    pub path: String,
    pub label: String,
    pub content_id: Option<String>,
    pub totalsize: String,
    pub update_clean_bytes_tally: String,
    pub time_last_update_verified: String,
    pub apps: HashMap<String, String>, // appid -> ??? (depot? manifest? idk)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExMod {
    pub name: String,
    pub author: String,
    pub version: String,
    pub week: Option<String>,
    pub file_name: String,

    #[serde(rename = "imageURL")]
    pub image_url: String,

    #[serde(rename = "readmeURL")]
    pub readme_url: String,

    pub description: String,

    #[serde(rename = "Level2")]
    pub level_2: String,

    #[serde(rename = "Rows")]
    pub rows: Vec<ExModRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExModRow {
    #[serde(rename = "CurrentFile")]
    pub current_file: String,

    #[serde(default)]
    #[serde(rename = "File_Items")]
    pub file_items: Vec<RowStructRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowStruct {
    #[serde(rename = "Rows")]
    pub rows: Vec<RowStructRow>,

    // All the other values
    #[serde(flatten)]
    pub values: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowStructRow {
    #[serde(rename = "Name")]
    pub name: String,

    // All the other values
    #[serde(flatten)]
    pub values: HashMap<String, Value>,
}

impl fmt::Display for RepoMod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let author = if self.author.is_empty() {
            String::new()
        } else {
            format!(" - {}", self.author)
        };

        let desc = if self.description.is_empty() {
            String::new()
        } else {
            format!("\n      {}", self.description)
        };

        write!(f, "{}{author}{desc}", self.name)
    }
}
