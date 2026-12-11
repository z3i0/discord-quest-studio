use std::num::NonZeroU32;

use discord_sdk::activity::{ActivityBuilder, Button, PartyPrivacy};

use crate::rpc::{self, Client};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct ActivityButtonParam {
    pub label: String,
    pub url: String,
}

#[derive(Deserialize, Debug)]
pub struct ActivityParams {
    pub app_id: String,
    pub details: Option<String>,
    pub state: Option<String>,
    #[serde(rename = "largeImageKey", alias = "large_image_key")]
    pub large_image_key: Option<String>,
    #[serde(rename = "largeImageText", alias = "large_image_text")]
    pub large_image_text: Option<String>,
    #[serde(rename = "smallImageKey", alias = "small_image_key")]
    pub small_image_key: Option<String>,
    #[serde(rename = "smallImageText", alias = "small_image_text")]
    pub small_image_text: Option<String>,
    pub timestamp: Option<i64>,
    #[serde(rename = "startTimestamp", alias = "start_timestamp")]
    pub start_timestamp: Option<i64>,
    #[serde(rename = "endTimestamp", alias = "end_timestamp")]
    pub end_timestamp: Option<i64>,
    pub activity_kind: Option<i32>,
    #[serde(rename = "partyId", alias = "party_id")]
    pub party_id: Option<String>,
    #[serde(rename = "partySize", alias = "party_size")]
    pub party_size: Option<u32>,
    #[serde(rename = "partyMax", alias = "party_max")]
    pub party_max: Option<u32>,
    #[serde(rename = "partyPrivacy", alias = "party_privacy")]
    pub party_privacy: Option<u8>,
    pub buttons: Option<Vec<ActivityButtonParam>>,
    pub instance: Option<bool>,
}

pub struct CreateActivityResult {
    pub activity: ActivityBuilder,
    pub app_id: u64,
}

fn to_app_id(app_id: &str) -> Result<u64, std::num::ParseIntError> {
    app_id.trim().parse::<u64>().map_err(|e| {
        eprintln!("Failed to parse app_id: {}", e);
        e
    })
}

pub fn parse_activity_json(activity_json: &str) -> Result<ActivityParams, String> {
    serde_json::from_str(activity_json).map_err(|e| {
        eprintln!("Failed to parse activity JSON: {}", e);
        format!("Failed to parse activity JSON: {}", e)
    })
}

pub fn create_activity(activity_json: String) -> Result<CreateActivityResult, String> {
    let activity: ActivityParams = parse_activity_json(&activity_json)?;

    let app_id: u64 = to_app_id(&activity.app_id)
        .map_err(|e| format!("Invalid Discord Application ID '{}': {}", activity.app_id, e))?;

    let details = activity.details.unwrap_or_default();
    let state = activity.state.unwrap_or_default();
    let start_ts = activity.start_timestamp.or(activity.timestamp);
    let end_ts = activity.end_timestamp;
    let activity_kind = activity.activity_kind.unwrap_or(0);

    let mut rp: ActivityBuilder = ActivityBuilder::default();

    rp = match activity_kind {
        2 => rp.kind(rpc::ds::activity::ActivityKind::Listening),
        3 => rp.kind(rpc::ds::activity::ActivityKind::Watching),
        5 => rp.kind(rpc::ds::activity::ActivityKind::Competing),
        _ => rp.kind(rpc::ds::activity::ActivityKind::Playing),
    };

    if !details.trim().is_empty() {
        rp = rp.details(details.trim().to_string());
    }

    if !state.trim().is_empty() {
        rp = rp.state(state.trim().to_string());
    }

    if let Some(ts) = start_ts {
        rp = rp.start_timestamp(ts);
    }

    if let Some(ts) = end_ts {
        if start_ts.map(|s| ts > s).unwrap_or(true) {
            rp = rp.end_timestamp(ts);
        }
    }

    let mut assets = rpc::ds::activity::Assets::default();
    let mut has_assets = false;

    if let Some(ref key) = activity.large_image_key {
        let trimmed_key = key.trim();
        if !trimmed_key.is_empty() {
            let text = activity
                .large_image_text
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string);
            assets = assets.large(trimmed_key, text);
            has_assets = true;
        }
    }

    if let Some(ref key) = activity.small_image_key {
        let trimmed_key = key.trim();
        if !trimmed_key.is_empty() {
            let text = activity
                .small_image_text
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string);
            assets = assets.small(trimmed_key, text);
            has_assets = true;
        }
    }

    if has_assets {
        rp = rp.assets(assets);
    }

    if let (Some(cur), Some(max)) = (activity.party_size, activity.party_max) {
        if cur > 0 && max >= cur {
            let party_id = activity
                .party_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("dqc-party-session")
                .to_string();
            let privacy = match activity.party_privacy {
                Some(1) => PartyPrivacy::Public,
                _ => PartyPrivacy::Private,
            };
            rp = rp.party(party_id, NonZeroU32::new(cur), NonZeroU32::new(max), privacy);
        }
    }

    if let Some(buttons) = activity.buttons {
        for btn in buttons.into_iter().take(2) {
            let label = btn.label.trim();
            let url = btn.url.trim();
            if !label.is_empty() && (url.starts_with("http://") || url.starts_with("https://")) {
                rp = rp.button(Button {
                    label: label.to_string(),
                    url: url.to_string(),
                });
            }
        }
    }

    if let Some(is_instance) = activity.instance {
        rp = rp.instance(is_instance);
    }

    Ok(CreateActivityResult {
        activity: rp,
        app_id,
    })
}

pub async fn set_activity(activity_json: String) -> Result<Client, String> {
    let activity_result: CreateActivityResult = create_activity(activity_json)?;
    let app_id: i64 = activity_result.app_id as i64;
    let activity_builder = activity_result.activity;

    let client = rpc::make_client(app_id, rpc::ds::Subscriptions::ACTIVITY).await?;
    client
        .discord
        .update_activity(activity_builder)
        .await
        .map_err(|e| format!("Failed to update activity: {}", e))?;

    Ok(client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_full_custom_activity() {
        let payload = serde_json::json!({
            "app_id": "1361728268088381706",
            "details": "Building Quest Completer",
            "state": "In Workspace",
            "activity_kind": 0,
            "largeImageKey": "https://example.com/large.png",
            "largeImageText": "Large tooltip",
            "smallImageKey": "https://example.com/small.png",
            "smallImageText": "Small tooltip",
            "startTimestamp": 1700000000,
            "partySize": 2,
            "partyMax": 5,
            "partyPrivacy": 1,
            "buttons": [
                { "label": "GitHub", "url": "https://github.com" },
                { "label": "Website", "url": "https://example.com" }
            ],
            "instance": true
        })
        .to_string();

        let result = create_activity(payload).expect("should build valid activity");
        assert_eq!(result.app_id, 1361728268088381706);
    }

    #[test]
    fn rejects_invalid_app_id() {
        let payload = serde_json::json!({
            "app_id": "not-a-number",
            "details": "Test"
        })
        .to_string();

        assert!(create_activity(payload).is_err());
    }
}
