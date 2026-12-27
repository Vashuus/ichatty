use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use utoipa::ToSchema;
use uuid::Uuid;

/// Default base URL for an OpenAI-compatible local AI server.
pub const DEFAULT_API_URL: &str = "http://192.168.1.9:8080/v1";
const LEGACY_DEFAULT_API_URL: &str = "http://localhost:8080/v1";
pub const DEFAULT_LIBRARY_PATH: &str = "~/Documents/AI_Library";
pub const MAX_CONTEXT_CHARS: usize = 12_000;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AppConfig {
    /// Local AI API base URL. Legacy `ps4_url` is accepted when loading older configs.
    #[serde(alias = "ps4_url")]
    pub api_url: String,
    pub library_path: String,
    pub system_profile: String,
    pub system_profiles: Vec<SystemProfile>,
    #[serde(default = "default_search_mode")]
    pub search_mode: String,
    #[serde(default = "default_multi_sources")]
    pub multi_sources: Vec<String>,
    /// Reasoning mode: "auto" (let the model decide), "off" (never), "on" (always force).
    #[serde(default = "default_reasoning_mode")]
    pub reasoning_mode: String,
}

fn default_search_mode() -> String {
    "auto".to_string()
}
fn default_multi_sources() -> Vec<String> {
    vec![
        "web".into(),
        "wikipedia".into(),
        "github".into(),
        "docs".into(),
    ]
}
fn default_reasoning_mode() -> String {
    "auto".to_string()
}

fn migrate_default_api_url(config: &mut AppConfig) -> bool {
    if config.api_url.trim_end_matches('/') == LEGACY_DEFAULT_API_URL {
        config.api_url = DEFAULT_API_URL.to_string();
        true
    } else {
        false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SystemProfile {
    pub name: String,
    pub prompt: String,
    /// Optional avatar (emoji, image URL, or small data:image URL) shown for this profile.
    #[serde(default)]
    pub avatar: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_API_URL.to_string(),
            library_path: DEFAULT_LIBRARY_PATH.to_string(),
            system_profile: "Coding".to_string(),
            system_profiles: vec![
                SystemProfile {
                    name: "Coding".to_string(),
                    prompt: "You are a coding assistant. Help write, debug, and explain code. Be precise and concrete.".to_string(),
                    avatar: None,
                },
                SystemProfile {
                    name: "Architecture".to_string(),
                    prompt: "You are an architecture designer. Design systems, propose structures, and explain trade-offs.".to_string(),
                    avatar: None,
                },
                SystemProfile {
                    name: "Research".to_string(),
                    prompt: "You are a research assistant. Find and summarize information from sources. Cite only provided sources.".to_string(),
                    avatar: None,
                },
            ],
            search_mode: default_search_mode(),
            multi_sources: default_multi_sources(),
            reasoning_mode: default_reasoning_mode(),
        }
    }
}

impl AppConfig {
    pub fn active_prompt(&self) -> String {
        self.system_profiles
            .iter()
            .find(|p| p.name == self.system_profile)
            .map(|p| p.prompt.clone())
            .unwrap_or_else(|| {
                self.system_profiles
                    .first()
                    .map(|p| p.prompt.clone())
                    .unwrap_or_else(|| "You are a helpful assistant.".to_string())
            })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_custom: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub messages: Vec<ChatMessage>,
}

impl Conversation {
    pub fn new() -> Self {
        let now = now_ts();
        Self {
            id: Uuid::new_v4().to_string(),
            title: "New chat".to_string(),
            title_custom: false,
            created_at: now,
            updated_at: now,
            messages: Vec::new(),
        }
    }
}

impl Default for Conversation {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storage {
    pub config: AppConfig,
    pub conversations: Vec<Conversation>,
    #[serde(default)]
    pub active_conversation_id: Option<String>,
}

impl Default for Storage {
    fn default() -> Self {
        let conv = Conversation::new();
        Self {
            config: AppConfig::default(),
            active_conversation_id: Some(conv.id.clone()),
            conversations: vec![conv],
        }
    }
}

impl Storage {
    pub fn data_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ps4-ai")
    }

    pub fn data_path() -> PathBuf {
        Self::data_dir().join("storage.json")
    }

    /// Workspace folder for a conversation (used by /create).
    pub fn workspace_dir(chat_id: &str) -> Option<PathBuf> {
        Uuid::parse_str(chat_id)
            .ok()
            .map(|id| Self::data_dir().join("workspaces").join(id.to_string()))
    }

    pub fn create_workspace(chat_id: &str) -> Result<PathBuf> {
        let dir = Self::workspace_dir(chat_id)
            .ok_or_else(|| anyhow::anyhow!("Invalid conversation workspace id"))?;
        let parent = dir
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid workspace path"))?;
        fs::create_dir_all(Self::data_dir())?;
        match fs::symlink_metadata(parent) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                anyhow::bail!("Workspace directory must be a real directory")
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => fs::create_dir(parent)?,
            Err(error) => return Err(error.into()),
        }
        match fs::symlink_metadata(&dir) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                anyhow::bail!("Workspace must be a real directory")
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => fs::create_dir(&dir)?,
            Err(error) => return Err(error.into()),
        }
        Self::existing_workspace_dir(chat_id)
            .ok_or_else(|| anyhow::anyhow!("Could not resolve workspace directory"))
    }

    pub fn existing_workspace_dir(chat_id: &str) -> Option<PathBuf> {
        let dir = Self::workspace_dir(chat_id)?;
        let parent = dir.parent()?;
        let parent_metadata = fs::symlink_metadata(parent).ok()?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return None;
        }
        let canonical_parent = parent.canonicalize().ok()?;
        let metadata = fs::symlink_metadata(&dir).ok()?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return None;
        }
        let canonical_dir = dir.canonicalize().ok()?;
        (canonical_dir.parent() == Some(canonical_parent.as_path())).then_some(canonical_dir)
    }

    pub fn load() -> Result<Self> {
        let path = Self::data_path();
        if !path.exists() {
            let s = Self::default();
            s.save()?;
            return Ok(s);
        }
        let data = fs::read_to_string(path)?;
        let mut s: Storage = serde_json::from_str(&data).unwrap_or_default();
        let migrated_api_url = migrate_default_api_url(&mut s.config);
        if s.conversations.is_empty() {
            let conv = Conversation::new();
            s.active_conversation_id = Some(conv.id.clone());
            s.conversations.push(conv);
        }
        if s.active_conversation_id.is_none() {
            s.active_conversation_id = s.conversations.first().map(|c| c.id.clone());
        }
        // ensure config has default profiles if missing/empty
        if s.config.system_profiles.is_empty() {
            s.config.system_profiles = AppConfig::default().system_profiles;
        }
        if migrated_api_url {
            s.save()?;
        }
        Ok(s)
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::data_dir();
        fs::create_dir_all(&dir)?;
        let path = Self::data_path();
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, data)?;
        fs::rename(tmp, path)?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn active_conversation_mut(&mut self) -> &mut Conversation {
        if let Some(id) = self.active_conversation_id.clone() {
            if let Some(pos) = self.conversations.iter().position(|c| c.id == id) {
                return &mut self.conversations[pos];
            }
        }
        let conv = Conversation::new();
        self.active_conversation_id = Some(conv.id.clone());
        self.conversations.insert(0, conv);
        &mut self.conversations[0]
    }

    #[allow(dead_code)]
    pub fn active_conversation(&self) -> Option<&Conversation> {
        let id = self.active_conversation_id.as_ref()?;
        self.conversations.iter().find(|c| &c.id == id)
    }

    #[allow(dead_code)]
    pub fn ensure_active(&mut self) -> &Conversation {
        let _ = self.active_conversation_mut();
        // return immutable ref
        let id = self.active_conversation_id.clone().unwrap();
        self.conversations.iter().find(|c| c.id == id).unwrap()
    }

    pub fn new_conversation(&mut self) -> Conversation {
        let conv = Conversation::new();
        self.active_conversation_id = Some(conv.id.clone());
        self.conversations.insert(0, conv.clone());
        conv
    }

    pub fn get_conversation(&self, id: &str) -> Option<Conversation> {
        self.conversations.iter().find(|c| c.id == id).cloned()
    }

    pub fn delete_conversation(&mut self, id: &str) -> bool {
        let before = self.conversations.len();
        self.conversations.retain(|c| c.id != id);
        let removed = self.conversations.len() != before;
        if self.active_conversation_id.as_deref() == Some(id) {
            self.active_conversation_id = self.conversations.first().map(|c| c.id.clone());
        }
        if self.conversations.is_empty() {
            let conv = Conversation::new();
            self.active_conversation_id = Some(conv.id.clone());
            self.conversations.push(conv);
        }
        removed
    }

    pub fn upsert_conversation(&mut self, mut conv: Conversation) {
        conv.updated_at = now_ts();
        if let Some(pos) = self.conversations.iter().position(|c| c.id == conv.id) {
            self.conversations[pos] = conv.clone();
        } else {
            self.conversations.insert(0, conv.clone());
        }
        self.active_conversation_id = Some(conv.id);
    }
}

pub fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    if path == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    PathBuf::from(path)
}

pub fn trim_to_chars(input: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in input.chars().enumerate() {
        if i >= max_chars {
            out.push_str("\n\n[... content truncated by context limit ...]");
            return out;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_loopback_default_is_migrated_without_overwriting_custom_urls() {
        let mut config = AppConfig {
            api_url: format!("{LEGACY_DEFAULT_API_URL}/"),
            ..Default::default()
        };
        assert!(migrate_default_api_url(&mut config));
        assert_eq!(config.api_url, DEFAULT_API_URL);

        config.api_url = "http://localhost:9000/v1".to_string();
        assert!(!migrate_default_api_url(&mut config));
        assert_eq!(config.api_url, "http://localhost:9000/v1");
    }

    #[test]
    fn existing_conversations_default_to_automatic_titles() {
        let legacy = serde_json::json!({
            "id": "chat-id",
            "title": "Existing chat",
            "created_at": 1,
            "updated_at": 1,
            "messages": []
        });
        let conversation: Conversation = serde_json::from_value(legacy).unwrap();
        assert!(!conversation.title_custom);
    }

    #[test]
    fn deleting_active_chat_keeps_other_conversations_intact() {
        let mut storage = Storage::default();
        let first = storage.new_conversation();
        let second = storage.new_conversation();
        let first_index = storage
            .conversations
            .iter()
            .position(|conversation| conversation.id == first.id)
            .unwrap();
        storage.conversations[first_index]
            .messages
            .push(ChatMessage {
                role: "user".to_string(),
                content: "Only in first".to_string(),
                reasoning: None,
                tool_context: None,
            });
        let second_index = storage
            .conversations
            .iter()
            .position(|conversation| conversation.id == second.id)
            .unwrap();
        storage.conversations[second_index]
            .messages
            .push(ChatMessage {
                role: "assistant".to_string(),
                content: "Only in second".to_string(),
                reasoning: None,
                tool_context: None,
            });
        storage.active_conversation_id = Some(first.id.clone());

        assert!(storage.delete_conversation(&first.id));
        assert!(storage.get_conversation(&first.id).is_none());
        let remaining = storage.get_conversation(&second.id).unwrap();
        assert_eq!(remaining.messages.len(), 1);
        assert_eq!(remaining.messages[0].content, "Only in second");
        assert_eq!(
            storage.active_conversation_id.as_deref(),
            Some(second.id.as_str())
        );
        assert_eq!(
            storage
                .active_conversation()
                .map(|conversation| conversation.id.as_str()),
            Some(second.id.as_str())
        );

        assert!(!storage.delete_conversation("missing-chat"));
        assert_eq!(
            storage.active_conversation_id.as_deref(),
            Some(second.id.as_str())
        );
    }

    #[test]
    fn upserting_a_chat_does_not_modify_other_conversations() {
        let mut storage = Storage::default();
        let first = storage.new_conversation();
        let second = storage.new_conversation();
        let second_before = storage.get_conversation(&second.id).unwrap();

        let mut updated = first.clone();
        updated.title = "Renamed first".to_string();
        updated.title_custom = true;
        updated.messages.push(ChatMessage {
            role: "user".to_string(),
            content: "Only in first".to_string(),
            reasoning: None,
            tool_context: None,
        });
        storage.upsert_conversation(updated);

        let first_after = storage.get_conversation(&first.id).unwrap();
        assert_eq!(first_after.title, "Renamed first");
        assert!(first_after.title_custom);
        assert_eq!(first_after.messages.len(), 1);
        assert_eq!(first_after.messages[0].content, "Only in first");

        let second_after = storage.get_conversation(&second.id).unwrap();
        assert_eq!(second_after.title, second_before.title);
        assert_eq!(second_after.messages.len(), second_before.messages.len());
        assert_eq!(second_after.created_at, second_before.created_at);
        assert_eq!(
            storage.active_conversation_id.as_deref(),
            Some(first.id.as_str())
        );
        assert_eq!(storage.conversations.len(), 3);
    }
}
