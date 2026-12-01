//! Profile management behind the profiles panel, free of GPUI so it is
//! tested here: list, create, rename, delete and switch, and which profile
//! a launch opens (the last one used).

use std::path::{Path, PathBuf};

use morph_core::profiles::{self, Profile};
use morph_core::session::WindowSession;

/// One row of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub profile: Profile,
    pub current: bool,
    /// The profile asks for its password before it opens: it has an
    /// identity, the password is on, and it is not open in this process.
    pub locked: bool,
}

pub struct Profiles {
    home: PathBuf,
    /// The profile this window shows (the catalog's current one may move
    /// while editing; the window switches only on request).
    shown: String,
    pub error: Option<String>,
}

impl Profiles {
    pub fn new(home: &Path, shown: &str) -> Self {
        Self { home: home.to_path_buf(), shown: shown.to_string(), error: None }
    }

    #[cfg(test)]
    pub fn shown(&self) -> &str {
        &self.shown
    }

    pub fn shown_name(&self) -> String {
        self.entries().into_iter().find(|e| e.current).map(|e| e.profile.name).unwrap_or_default()
    }

    pub fn entries(&self) -> Vec<Entry> {
        profiles::list(&self.home)
            .unwrap_or_default()
            .into_iter()
            .map(|profile| Entry { current: profile.id == self.shown, locked: shows_locked(&self.home, &profile.id), profile })
            .collect()
    }

    fn result<T>(&mut self, r: Result<T, impl std::fmt::Display>) -> Option<T> {
        match r {
            Ok(v) => {
                self.error = None;
                Some(v)
            }
            Err(e) => {
                self.error = Some(e.to_string());
                None
            }
        }
    }

    /// A new profile. Returns its id; the window switches to it separately.
    pub fn create(&mut self, name: &str) -> Option<String> {
        let created = profiles::create(&self.home, name);
        let id = self.result(created)?.id;
        // `create` makes it current in the catalog; the window decides.
        let _ = profiles::set_current(&self.home, &self.shown);
        Some(id)
    }

    pub fn rename(&mut self, id: &str, name: &str) {
        let r = profiles::rename(&self.home, id, name);
        self.result(r);
    }

    /// Delete a profile other than the one shown.
    pub fn delete(&mut self, id: &str) {
        if id == self.shown {
            self.error = Some("Switch to another profile before deleting this one.".into());
            return;
        }
        let r = morph_services::profiles::delete(&self.home, id);
        self.result(r);
    }

    /// Make `id` current; the caller rebuilds the window's components.
    pub fn switch(&mut self, id: &str) -> bool {
        let r = profiles::set_current(&self.home, id);
        if self.result(r).is_some() {
            self.shown = id.to_string();
            true
        } else {
            false
        }
    }
}

/// Remember `id` as the profile used last (the catalog's current one), so
/// the next launch opens it. A window coming to the front or switching
/// profiles calls this; nothing is written when `id` is current already.
/// An unknown id (a profile deleted meanwhile) is ignored.
pub fn remember_last_used(home: &Path, id: &str) -> bool {
    if profiles::current(home).is_ok_and(|p| p.id == id) {
        return false;
    }
    match profiles::set_current(home, id) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("morph: could not remember profile {id} as the last one used: {e}");
            false
        }
    }
}

/// The windows a launch opens, in order, from each profile's saved windows
/// (`saved`, in catalog order): the other profiles' first, then those of
/// `last_used` (the profile used last), so its window opens last and is the
/// one in front. `None` is a window with the start page: `last_used` always
/// gets a window, even when it kept none or its windows cannot be read yet
/// (a locked profile reads as no windows; its window shows the lock screen
/// and brings its tabs back once unlocked).
pub fn launch_windows(last_used: &str, saved: Vec<(String, Vec<WindowSession>)>) -> Vec<(String, Option<WindowSession>)> {
    let mut others = Vec::new();
    let mut own = Vec::new();
    for (id, windows) in saved {
        let into = if id == last_used { &mut own } else { &mut others };
        into.extend(windows.into_iter().map(|w| (id.clone(), Some(w))));
    }
    if own.is_empty() {
        own.push((last_used.to_string(), None));
    }
    others.extend(own);
    others
}

/// Whether the picker shows `id` as locked: opening it would ask for its
/// password. A profile without an identity, one whose password is off (it
/// opens from the keystore) and one already open here are not.
pub fn shows_locked(home: &Path, id: &str) -> bool {
    morph_core::profile_lock::has_identity(home, id)
        && morph_core::profile_lock::requires_password(home, id)
        && morph_services::profile_lock::is_locked(home, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph_identity::profile_identity::SecretString;

    #[test]
    fn locked_profiles_show_as_locked() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("h");
        profiles::load_catalog(&home).unwrap();
        let mut p = Profiles::new(&home, profiles::DEFAULT_PROFILE_ID);
        let work = p.create("Work").unwrap();
        let locked = |p: &Profiles, id: &str| p.entries().into_iter().find(|e| e.profile.id == id).unwrap().locked;
        assert!(!locked(&p, &work), "no identity: never locked");
        let password = SecretString::from("profile password".to_string());
        morph_services::identity::create(&home, &work, &password).unwrap();
        assert!(!locked(&p, &work), "open right after onboarding");
        morph_services::profile_lock::lock(&home, &work);
        assert!(locked(&p, &work), "locked after a lock");
        assert!(!locked(&p, profiles::DEFAULT_PROFILE_ID));
        morph_services::library::unlock(&home, &work, &password).unwrap();
        assert!(!locked(&p, &work), "open again after the unlock");
        morph_services::profile_lock::set_require_password(&home, &work, &password, false).unwrap();
        morph_services::profile_lock::lock(&home, &work);
        assert!(!locked(&p, &work), "password off: opens without a prompt");
    }

    fn w(url: &str) -> WindowSession {
        WindowSession { tabs: vec![url.to_string()], active: 0 }
    }

    #[test]
    fn the_last_profile_used_opens_last_so_it_is_in_front() {
        let saved = vec![
            ("default".to_string(), vec![w("https://d.example/")]),
            ("p1".to_string(), vec![w("https://a.example/"), w("https://b.example/")]),
            ("p3".to_string(), vec![w("https://x.example/")]),
        ];
        let order: Vec<_> = launch_windows("p1", saved).into_iter().map(|(id, w)| (id, w.map(|w| w.tabs[0].clone()))).collect();
        assert_eq!(
            order,
            vec![
                ("default".to_string(), Some("https://d.example/".to_string())),
                ("p3".to_string(), Some("https://x.example/".to_string())),
                ("p1".to_string(), Some("https://a.example/".to_string())),
                ("p1".to_string(), Some("https://b.example/".to_string())),
            ]
        );
    }

    #[test]
    fn the_last_profile_used_gets_a_window_even_with_none_saved_or_locked() {
        // A locked profile's sealed tabs read as no windows: it still opens
        // (on its lock screen), in front of the other profiles' windows.
        let saved = vec![("default".to_string(), vec![w("https://d.example/")]), ("p1".to_string(), Vec::new())];
        let order = launch_windows("p1", saved);
        assert_eq!(order.len(), 2);
        assert_eq!(order[0].0, "default");
        assert_eq!(order[1], ("p1".to_string(), None));
        // Nothing saved anywhere: one window of the last profile.
        assert_eq!(launch_windows("p2", vec![("p2".to_string(), Vec::new())]), vec![("p2".to_string(), None)]);
    }

    #[test]
    fn the_profile_used_last_is_remembered_and_opened_next() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("h");
        profiles::load_catalog(&home).unwrap();
        let mut p = Profiles::new(&home, profiles::DEFAULT_PROFILE_ID);
        let work = p.create("Work").unwrap();
        assert!(!remember_last_used(&home, profiles::DEFAULT_PROFILE_ID), "current already: nothing written");
        assert!(remember_last_used(&home, &work));
        assert_eq!(profiles::load_catalog(&home).unwrap().current, work, "a launch opens it");
        assert!(!remember_last_used(&home, "p9"), "an unknown profile is ignored");
        assert_eq!(profiles::current(&home).unwrap().id, work);
        // Deleted: the launch falls back to the default profile as before.
        assert!(remember_last_used(&home, profiles::DEFAULT_PROFILE_ID));
        assert!(remember_last_used(&home, &work));
        morph_core::profiles::delete(&home, &work).unwrap();
        assert_eq!(profiles::load_catalog(&home).unwrap().current, profiles::DEFAULT_PROFILE_ID);
    }

    #[test]
    fn create_rename_switch_and_delete() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("h");
        profiles::load_catalog(&home).unwrap();
        let mut p = Profiles::new(&home, profiles::DEFAULT_PROFILE_ID);
        assert_eq!(p.entries().len(), 1);
        assert!(p.entries()[0].current);

        let work = p.create("Work").unwrap();
        assert_eq!(p.entries().len(), 2);
        assert_eq!(profiles::current(&home).unwrap().id, profiles::DEFAULT_PROFILE_ID, "creating does not switch");
        assert!(p.create("   ").is_none());
        assert!(p.error.is_some());

        p.rename(&work, "Job");
        assert!(p.entries().iter().any(|e| e.profile.name == "Job"));

        assert!(p.switch(&work));
        assert_eq!(p.shown(), work);
        assert_eq!(p.shown_name(), "Job");
        assert_eq!(profiles::current(&home).unwrap().id, work);

        p.delete(&work);
        assert_eq!(p.error.as_deref(), Some("Switch to another profile before deleting this one."));
        assert!(p.switch(profiles::DEFAULT_PROFILE_ID));
        p.delete(&work);
        assert!(p.error.is_none());
        assert_eq!(p.entries().len(), 1);
        assert!(!p.switch("nope"));
    }
}
