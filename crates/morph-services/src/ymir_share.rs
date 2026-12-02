//! The Ymir pool another Weirdnet identity shared with this profile (Ymir's "pool sharing": the
//! owner runs `ymirctl pool share <this profile's identity>` and sends the link it prints).
//!
//! The link (`weirdnet-pool://share/…` or `wnet-pool1:…`) carries dial information only, no
//! secret: who gets in is the owner's grant for this profile's identity, checked on every
//! request. This module keeps one link per profile (`ymir-share.json` in the profile directory,
//! sealed at rest like the profile's other files once it has an identity) and reads what a pasted
//! text holds. [`crate::ymir_pool::YmirPool`] dials the share's nodes with the profile's own user
//! key and device cert when it is set and the profile is not in the pool's own roster.

use std::path::{Path, PathBuf};

use morph_core::profile_files;
use morph_core::profiles::{ProfileError, profile_dir};
use serde::{Deserialize, Serialize};
pub use weirdnet_agent::pool::PoolShare;

/// The file under the profile directory.
pub const FILE: &str = "ymir-share.json";

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    /// The link as the owner sent it (token form); `None` once removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link: Option<String>,
}

fn path(home: &Path, profile: &str) -> PathBuf {
    profile_dir(home, profile).join(FILE)
}

fn plain(e: ProfileError) -> String {
    match e {
        ProfileError::Locked => "Unlock this profile first.".into(),
        other => other.to_string(),
    }
}

/// The profile's saved share. `Ok(None)`: none. `Err`: locked or unreadable (the reason).
pub fn load(home: &Path, profile: &str) -> Result<Option<PoolShare>, String> {
    let Some(bytes) = profile_files::read(home, profile, &path(home, profile)).map_err(plain)? else { return Ok(None) };
    let saved: Saved = serde_json::from_slice(&bytes).map_err(|e| format!("the saved share link is damaged ({e})"))?;
    saved.link.map(|l| PoolShare::parse(&l).map_err(|e| format!("the saved share link is not usable ({e})"))).transpose()
}

/// Keeps `share` as the profile's (replacing any other), or forgets it with `None`.
pub fn save(home: &Path, profile: &str, share: Option<&PoolShare>) -> Result<(), String> {
    let link = share.map(|s| s.to_token().map_err(|e| e.to_string())).transpose()?;
    let bytes = serde_json::to_vec_pretty(&Saved { link }).map_err(|e| e.to_string())?;
    profile_files::write(home, profile, &path(home, profile), &bytes).map_err(plain)
}

/// The share a pasted text holds: a link or token anywhere in it (what `ymirctl pool share`
/// prints has both, with other lines around), or what to say instead.
pub fn from_pasted(text: &str) -> Result<PoolShare, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Paste the weirdnet-pool://share/… link (or the wnet-pool1:… token) the pool's owner got from `ymirctl pool share`.".into());
    }
    let words = text.split_whitespace().map(|w| w.trim_matches(|c: char| matches!(c, '\'' | '"' | '`' | '<' | '>' | '(' | ')' | ',')));
    let Some(found) = words.into_iter().find(|w| PoolShare::is_share(w)) else {
        return Err(if text.starts_with("weirdnet-ymir://") {
            "That is a Ymir node's device code, not a pool share link. Use Link Ymir node for it.".into()
        } else {
            "That is not a pool share link. It starts with weirdnet-pool://share/ (or wnet-pool1:); the pool's owner makes it with `ymirctl pool share`."
                .into()
        });
    };
    PoolShare::parse(found).map_err(|e| format!("That pool share link doesn't read: {e}."))
}

/// Now, in Unix ms (what a share's expiry is measured in).
pub fn now_ms() -> i64 {
    weirdnet_net::now_ms()
}

/// What the card says about a share.
pub fn describe(share: &PoolShare, now_ms: i64) -> String {
    let name = share.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or("a Ymir pool");
    let nodes = match share.nodes.len() {
        1 => "1 node".to_string(),
        n => format!("{n} nodes"),
    };
    let owner: String = share.owner.chars().take(8).collect();
    let expiry = match share.expires_at {
        Some(_) if share.is_expired(now_ms) => ", the link has expired".to_string(),
        Some(at) => format!(", link good for {}", span(at - now_ms)),
        None => String::new(),
    };
    format!("Shared pool: {name} (owner identity {owner}…), {nodes}{expiry}.")
}

fn span(ms: i64) -> String {
    let mins = (ms / 60_000).max(1);
    match mins {
        m if m < 60 => format!("{m} min"),
        m if m < 60 * 48 => format!("{} h", m / 60),
        m => format!("{} days", m / (60 * 24)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER: &str = "0a1b2c3daaaaaaaaaaaaaaaaaaaaaaaa";

    fn share() -> PoolShare {
        PoolShare::new(OWNER).with_name("Test pool").with_node("12D3KooWNode", vec!["/ip4/192.0.2.1/tcp/4001".into()])
    }

    #[test]
    fn a_share_is_kept_per_profile_and_can_be_forgotten() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(profile_dir(home.path(), "default")).unwrap();
        assert_eq!(load(home.path(), "default"), Ok(None));
        save(home.path(), "default", Some(&share())).unwrap();
        assert_eq!(load(home.path(), "default").unwrap(), Some(share()));
        assert_eq!(load(home.path(), "other"), Ok(None), "another profile has none");
        save(home.path(), "default", None).unwrap();
        assert_eq!(load(home.path(), "default"), Ok(None));
    }

    #[test]
    fn a_damaged_file_says_so_instead_of_pretending_there_is_no_share() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(profile_dir(home.path(), "default")).unwrap();
        std::fs::write(path(home.path(), "default"), b"{\"link\": \"wnet-pool1:nope\"}").unwrap();
        assert!(load(home.path(), "default").unwrap_err().contains("not usable"));
        std::fs::write(path(home.path(), "default"), b"not json").unwrap();
        assert!(load(home.path(), "default").unwrap_err().contains("damaged"));
    }

    #[test]
    fn a_pasted_link_is_found_among_the_other_text_ymirctl_prints() {
        let link = share().to_link().unwrap();
        let token = share().to_token().unwrap();
        assert_eq!(from_pasted(&format!("  {link}\n")).unwrap(), share());
        assert_eq!(from_pasted(&token).unwrap(), share());
        let printed = format!("Shared with m3talsmith\n  token: {token}\n  link:  {link}\n");
        assert_eq!(from_pasted(&printed).unwrap(), share());
        assert_eq!(from_pasted(&format!("'{link}'")).unwrap(), share(), "quoted from a shell line");
        let damaged = format!("weirdnet-pool://share/{}", link["weirdnet-pool://share/".len()..].to_uppercase());
        assert!(from_pasted(&damaged).is_err(), "a changed body is refused");
    }

    #[test]
    fn what_is_not_a_share_says_what_to_paste() {
        assert!(from_pasted("").unwrap_err().contains("ymirctl pool share"));
        assert!(from_pasted("https://example.com/").unwrap_err().contains("not a pool share link"));
        assert!(from_pasted("weirdnet-ymir://link/abc").unwrap_err().contains("Link Ymir node"));
        assert!(from_pasted("wnet-pool1:!!!").unwrap_err().contains("doesn't read"));
    }

    #[test]
    fn the_card_names_the_pool_its_nodes_and_when_the_link_ends() {
        let now = 1_000_000_000_000;
        assert_eq!(describe(&share(), now), "Shared pool: Test pool (owner identity 0a1b2c3d…), 1 node.");
        let two = share().with_node("12D3KooWTwo", vec![]).with_expires_at(now + 3 * 3_600_000);
        assert_eq!(describe(&two, now), "Shared pool: Test pool (owner identity 0a1b2c3d…), 2 nodes, link good for 3 h.");
        assert!(describe(&two, now + 4 * 3_600_000).contains("has expired"));
        let unnamed = PoolShare::new(OWNER).with_node("12D3KooWNode", vec![]);
        assert!(describe(&unnamed, now).starts_with("Shared pool: a Ymir pool ("));
    }
}
