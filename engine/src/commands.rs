use crate::catalog;
use crate::model::{Boot, Clip, Feed, Settings};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Engine {
    feed: Feed,
    settings: Settings,
    positions: HashMap<String, u64>,
    store: PathBuf,
}

impl Engine {
    pub fn new(store: PathBuf) -> Self {
        let positions = load_positions(&store);
        Engine {
            feed: catalog::demo_feed(),
            settings: catalog::default_settings(),
            positions,
            store,
        }
    }

    pub fn boot(&self) -> Boot {
        Boot {
            feed: self.feed.clone(),
            settings: self.settings.clone(),
        }
    }

    pub fn dispatch(&mut self, cmd: &str, payload: &str) -> String {
        match self.handle(cmd, payload) {
            Ok(data) => json!({ "ok": true, "data": data }).to_string(),
            Err(err) => json!({ "ok": false, "error": err }).to_string(),
        }
    }

    fn handle(&mut self, cmd: &str, payload: &str) -> Result<Value, String> {
        let args: Value = if payload.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str(payload).map_err(|err| format!("invalid payload: {err}"))?
        };

        match cmd {
            "boot" | "feed" => to_value(&self.boot()),
            "clip" => {
                let id = required_id(&args)?;
                let clip: &Clip = self
                    .find(id)
                    .ok_or_else(|| format!("clip not found: {id}"))?;
                to_value(clip)
            }
            "resume" => {
                let id = required_id(&args)?;
                if self.find(id).is_none() {
                    return Err(format!("clip not found: {id}"));
                }
                let position_ms = self.positions.get(id).copied().unwrap_or(0);
                Ok(json!({ "positionMs": position_ms }))
            }
            "record_progress" => {
                let id = required_id(&args)?;
                if self.find(id).is_none() {
                    return Err(format!("clip not found: {id}"));
                }
                let position_ms = args
                    .get("positionMs")
                    .and_then(Value::as_u64)
                    .ok_or("record_progress: missing positionMs")?;
                let duration_ms = args
                    .get("durationMs")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);

                if duration_ms > 0 && position_ms + 3_000 >= duration_ms {
                    self.positions.remove(id);
                } else {
                    self.positions.insert(id.to_string(), position_ms);
                }
                let persisted = self.persist();

                Ok(json!({ "positionMs": position_ms, "persisted": persisted }))
            }
            "history" => {
                let mut watched: Vec<Value> = self
                    .positions
                    .iter()
                    .filter_map(|(id, position_ms)| {
                        let clip = self.find(id)?;
                        Some(json!({
                            "id": clip.id,
                            "title": clip.title,
                            "channel": clip.channel,
                            "poster": clip.poster,
                            "positionMs": position_ms,
                            "durationSecs": clip.duration_secs,
                        }))
                    })
                    .collect();
                watched.sort_by(|a, b| {
                    b["positionMs"]
                        .as_u64()
                        .cmp(&a["positionMs"].as_u64())
                });
                Ok(Value::Array(watched))
            }
            other => Err(format!("unknown command: {other}")),
        }
    }

    fn find(&self, id: &str) -> Option<&Clip> {
        self.feed
            .shorts
            .iter()
            .chain(self.feed.home.iter())
            .find(|clip| clip.id == id)
    }

    fn persist(&self) -> bool {
        let Some(parent) = self.store.parent() else {
            return false;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
        match serde_json::to_vec(&self.positions) {
            Ok(bytes) => std::fs::write(&self.store, bytes).is_ok(),
            Err(_) => false,
        }
    }
}

fn required_id(args: &Value) -> Result<&str, String> {
    args.get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "missing clip id".to_string())
}

fn to_value<T: serde::Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|err| err.to_string())
}

fn load_positions(store: &Path) -> HashMap<String, u64> {
    std::fs::read(store)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

pub fn dispatch(cmd: &str, payload: &str) -> String {
    let mut guard = ENGINE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let engine = guard.get_or_insert_with(|| Engine::new(default_store()));
    engine.dispatch(cmd, payload)
}

pub fn boot_json() -> String {
    dispatch("boot", "{}")
}

fn default_store() -> PathBuf {
    if let Ok(dir) = std::env::var("SHORTS_ENGINE_DATA") {
        return PathBuf::from(dir).join("progress.json");
    }
    #[cfg(windows)]
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    #[cfg(not(windows))]
    let base = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".local/share");
    base.join("shorts-engine").join("progress.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        let store = std::env::temp_dir()
            .join(format!("shorts-engine-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&store);
        Engine::new(store)
    }

    fn data(response: &str) -> Value {
        let parsed: Value = serde_json::from_str(response).expect("valid json envelope");
        assert_eq!(parsed["ok"], json!(true), "unexpected error: {response}");
        parsed["data"].clone()
    }

    #[test]
    fn boot_returns_shorts_and_home_feed() {
        let boot = data(&engine().dispatch("boot", "{}"));
        let shorts = boot["feed"]["shorts"].as_array().expect("shorts array");
        let home = boot["feed"]["home"].as_array().expect("home array");
        assert!(shorts.len() >= 3, "expected a shorts feed");
        assert!(home.len() >= 3, "expected a home feed");
        for clip in shorts.iter().chain(home.iter()) {
            let aspect = clip["aspect"].as_str().expect("aspect");
            assert!(
                aspect == "vertical" || aspect == "landscape",
                "unexpected aspect {aspect}"
            );
            assert!(
                !clip["streams"].as_array().unwrap().is_empty(),
                "every clip needs a playable stream"
            );
        }
    }

    #[test]
    fn vertical_clips_are_in_the_shorts_feed() {
        let boot = data(&engine().dispatch("feed", "{}"));
        for clip in boot["feed"]["shorts"].as_array().unwrap() {
            assert_eq!(clip["aspect"], json!("vertical"), "{}", clip["id"]);
        }
    }

    #[test]
    fn clip_lookup_returns_the_requested_clip() {
        let mut engine = engine();
        let feed = data(&engine.dispatch("feed", "{}"));
        let id = feed["feed"]["home"][0]["id"].as_str().unwrap().to_string();
        let clip = data(&engine.dispatch("clip", &json!({ "id": id }).to_string()));
        assert_eq!(clip["id"], json!(id));
    }

    #[test]
    fn unknown_clip_is_an_error() {
        let response: Value =
            serde_json::from_str(&engine().dispatch("clip", r#"{"id":"nope"}"#)).unwrap();
        assert_eq!(response["ok"], json!(false));
        assert!(response["error"].as_str().unwrap().contains("nope"));
    }

    #[test]
    fn progress_round_trips_and_clears_near_the_end() {
        let mut engine = engine();
        let feed = data(&engine.dispatch("feed", "{}"));
        let id = feed["feed"]["home"][0]["id"].as_str().unwrap().to_string();
        let duration_ms = feed["feed"]["home"][0]["durationSecs"].as_u64().unwrap() * 1_000;

        data(&engine.dispatch(
            "record_progress",
            &json!({ "id": id, "positionMs": 12_345, "durationMs": duration_ms }).to_string(),
        ));
        let resume = data(&engine.dispatch("resume", &json!({ "id": id }).to_string()));
        assert_eq!(resume["positionMs"], json!(12_345));

        data(&engine.dispatch(
            "record_progress",
            &json!({ "id": id, "positionMs": duration_ms - 500, "durationMs": duration_ms })
                .to_string(),
        ));
        let resume = data(&engine.dispatch("resume", &json!({ "id": id }).to_string()));
        assert_eq!(resume["positionMs"], json!(0), "finished clip restarts");
    }

    #[test]
    fn unknown_command_is_an_error() {
        let response: Value = serde_json::from_str(&engine().dispatch("nope", "{}")).unwrap();
        assert_eq!(response["ok"], json!(false));
    }
}
