//! "Run on: Ymir pool": companions' model turns on the user's [Ymir](https://github.com/WeirdBrains/ymir)
//! model cloud, through `weirdnet-agent`'s [`PoolModel`] and [`PoolWatch`].
//!
//! Ymir's inference nodes are linked devices in the same roster as Morph's, so they are reached
//! the same way as any linked device: through the panel's [`NodeRouter`] ([`RouterDialer`]).
//! Which linked devices are inference nodes is learned by asking them for the pool catalog
//! (catalog/1): Morph devices don't serve it, so turns only ever go to the nodes that answered.
//!
//! A pool that belongs to *another* Weirdnet identity is reached through a share link instead
//! ([`crate::ymir_share`], [`YmirPool::set_share`]): its nodes are not in this profile's roster,
//! so they are dialled by peer id with the link's addresses, presenting this profile's own user
//! key and device cert as a guest ([`DeviceCaller::shared_pool`]). The owner's grant decides; a
//! guest gets the catalog and chat only. A profile that is itself in the pool's identity ignores
//! a share (the roster path is the one that works for it).
//!
//! One [`YmirPool`] per profile ([`for_profile`]), shared by the Companion panel (turns) and
//! Settings > Agents (the model picker). It follows the catalog on a small runtime of its own
//! once something asks for it, so the picker's state stays live between turns. [`YmirPool::check`]
//! asks the nodes again now and says, without blocking, whether the pool answered.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use morph_ai::NodeRouter;
use weirdnet_agent::Modalities;
use weirdnet_agent::pool::PoolShare;
use weirdnet_agent::remote::catalog::ModelState;
use weirdnet_agent::remote::pool::{NodeSource, Pool, PoolOptions};
use weirdnet_agent::remote::pool_model::{CatalogNodes, PoolModel, PoolStatus, PoolWatch};
use weirdnet_agent::remote::{Channel, Dialer, RemoteError};

use crate::device_calls::{DeviceCallError, DeviceCaller};

use crate::node_router::protocols::RouterDialer;
use crate::routed_models::RouterSlot;

/// How long a turn waits for the first catalog before it counts the pool as unreachable.
pub const FIRST_CATALOG: Duration = Duration::from_secs(5);

/// The routers of the profile's open panels; the first that has one is used.
#[derive(Clone, Default)]
struct Routers(Arc<Mutex<Vec<RouterSlot>>>);

impl Routers {
    fn get(&self) -> Option<Arc<dyn NodeRouter>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).iter().find_map(RouterSlot::router)
    }
}

/// Linked devices that may be inference nodes: the other online ones that don't serve Morph's
/// own models (those are Morph desktops).
struct Candidates(Routers);

impl Candidates {
    fn filter(nodes: Vec<morph_ai::LinkedNode>) -> Vec<String> {
        nodes.into_iter().filter(|n| !n.this_device && n.online && !n.serves_models).map(|n| n.peer_id).collect()
    }
}

#[async_trait]
impl NodeSource for Candidates {
    async fn nodes(&self) -> Vec<String> {
        let Some(router) = self.0.get() else { return Vec::new() };
        Self::filter(router.nodes())
    }
}

/// Dials through whichever panel router is up.
struct Dial(Routers);

#[async_trait]
impl Dialer for Dial {
    async fn open(&self, node: &str, protocol: &str) -> Result<Channel, RemoteError> {
        match self.0.get() {
            Some(router) => RouterDialer(router).open(node, protocol).await,
            None => Err(RemoteError::Unreachable { message: "this profile's sync node is not running".into() }),
        }
    }
}

/// Where a pool's nodes are found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// Linked devices of this profile's own identity (the pool shares it).
    Roster,
    /// A pool another identity shared through a link, as a guest.
    Share,
}

/// The profile's caller on its sync node, asked for each time (a node that restarted or a profile
/// that locked in between is noticed).
type CallerFn = Arc<dyn Fn() -> Result<DeviceCaller, DeviceCallError> + Send + Sync>;

/// Dials a shared pool's nodes with this profile's sync node.
struct SharedDial {
    caller: CallerFn,
    share: PoolShare,
}

#[async_trait]
impl Dialer for SharedDial {
    async fn open(&self, node: &str, protocol: &str) -> Result<Channel, RemoteError> {
        let caller = (self.caller)().map_err(unreachable)?;
        let shared = caller.shared_pool(&self.share).map_err(unreachable)?;
        shared.dialer.open(node, protocol).await
    }
}

fn unreachable(e: DeviceCallError) -> RemoteError {
    let message = match e {
        DeviceCallError::Locked => "this profile is locked".to_string(),
        DeviceCallError::NotSyncing => "this profile's sync node is not running".to_string(),
        // The share itself can't be used (expired, invalid): another node would say the same.
        DeviceCallError::Failed(message) => return RemoteError::BadRequest { message },
        other => other.to_string(),
    };
    RemoteError::Unreachable { message }
}

/// How turns reach the pool, once the catalog is followed: the dialer and options the watch
/// uses, so a turn goes where the watch found a node.
struct Base {
    dialer: Arc<dyn Dialer>,
    options: PoolOptions,
}

struct Running {
    watch: PoolWatch,
    base: Base,
    via: Via,
    /// For a shared pool, how many nodes the link names.
    shared_nodes: usize,
    /// Keeps the runtime's thread going; dropped with the pool.
    _stop: tokio::sync::oneshot::Sender<()>,
}

/// What is known about the profile, and what the pool follows now.
#[derive(Default)]
struct State {
    /// `None`: not read yet (or locked when it was tried).
    share: Option<Option<PoolShare>>,
    running: Option<Arc<Running>>,
}

struct Shared {
    routers: Routers,
    /// The profile (home, id) this pool is for; none in tests that don't need a share.
    profile: Mutex<Option<(PathBuf, String)>>,
    /// Where a share's sync node comes from when it isn't the profile's own (tests).
    caller: Mutex<Option<CallerFn>>,
    state: Mutex<State>,
}

/// The profile's Ymir pool. Cheap to clone.
#[derive(Clone)]
pub struct YmirPool(Arc<Shared>);

impl Default for YmirPool {
    fn default() -> Self {
        Self(Arc::new(Shared {
            routers: Routers::default(),
            profile: Mutex::new(None),
            caller: Mutex::new(None),
            state: Mutex::new(State::default()),
        }))
    }
}

impl YmirPool {
    /// Reach the pool through this panel's router too.
    pub fn attach(&self, slot: RouterSlot) {
        self.0.routers.0.lock().unwrap_or_else(|p| p.into_inner()).push(slot);
    }

    fn profile(&self) -> Option<(PathBuf, String)> {
        self.0.profile.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// The profile's sync node, as asked for when a share is dialled.
    fn caller_fn(&self) -> Option<CallerFn> {
        if let Some(c) = self.0.caller.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            return Some(c);
        }
        let (home, profile) = self.profile()?;
        Some(Arc::new(move || DeviceCaller::for_profile(&home, &profile)))
    }

    /// A pool for tests: `caller` is the profile's sync node, so no profile directory is needed.
    #[cfg(test)]
    pub(crate) fn with_caller(caller: DeviceCaller) -> Self {
        let pool = Self::default();
        *pool.0.caller.lock().unwrap() = Some(Arc::new(move || Ok(caller.clone())));
        pool
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn options() -> PoolOptions {
        // Ymir's inference nodes speak infer/2; infer/1 would only reach Morph devices.
        PoolOptions::default().with_infer_v1_fallback(false)
    }

    /// The share the profile has saved (read once; read again if it was locked then).
    pub fn share(&self) -> Option<PoolShare> {
        let mut st = self.state();
        self.share_in(&mut st)
    }

    fn share_in(&self, st: &mut State) -> Option<PoolShare> {
        if st.share.is_none()
            && let Some((home, profile)) = self.profile()
        {
            // A locked or damaged file reads as no share for now; the card says why (`share_error`).
            st.share = crate::ymir_share::load(&home, &profile).ok();
        }
        st.share.clone().flatten()
    }

    /// Why the saved share can't be read (locked, damaged), when it can't.
    pub fn share_error(&self) -> Option<String> {
        let (home, profile) = self.profile()?;
        crate::ymir_share::load(&home, &profile).err()
    }

    /// Keeps `share` for the profile (`None` forgets it) and follows the pool it names from now
    /// on. Turns already running finish where they are.
    pub fn set_share(&self, share: Option<PoolShare>) -> Result<(), String> {
        if let Some((home, profile)) = self.profile() {
            crate::ymir_share::save(&home, &profile, share.as_ref())?;
        }
        let mut st = self.state();
        st.share = Some(share);
        st.running = None;
        Ok(())
    }

    /// Whether the pool is reached through the roster or a share, now: a share is used unless the
    /// profile's own identity is the one that owns it.
    pub fn via(&self) -> Via {
        let mut st = self.state();
        self.via_in(&mut st).0
    }

    fn via_in(&self, st: &mut State) -> (Via, Option<PoolShare>) {
        let Some(share) = self.share_in(st) else { return (Via::Roster, None) };
        let own = match self.0.caller.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            Some(c) => c().ok().map(|c| c.user_id()),
            None => self.profile().and_then(|(home, profile)| {
                morph_identity::profile_identity::load(&morph_core::profiles::profile_dir(&home, &profile)).ok().flatten().map(|i| i.user_id)
            }),
        };
        match own {
            // A profile without an identity has no user key to present as a guest.
            None => (Via::Roster, None),
            Some(own) if own == share.owner => (Via::Roster, None),
            Some(_) => (Via::Share, Some(share)),
        }
    }

    /// Starts following the catalog (once per share). `Err` says why it can't yet: the
    /// profile's sync node is not running (a share needs it), or no runtime.
    fn running(&self) -> Result<Arc<Running>, RemoteError> {
        let mut st = self.state();
        if let Some(r) = &st.running {
            return Ok(r.clone());
        }
        let (via, share) = self.via_in(&mut st);
        let (probe, base, shared_nodes) = match (via, share, self.caller_fn()) {
            (Via::Share, Some(share), Some(caller)) => {
                // The guest credential is read now, from the live roster: the sync node has to be up.
                let shared = caller().map_err(unreachable)?.shared_pool(&share).map_err(unreachable)?;
                let options = Self::options().with_cert(Some(shared.credential));
                let nodes = share.nodes.len();
                let dialer: Arc<dyn Dialer> = Arc::new(SharedDial { caller, share: share.clone() });
                (Pool::new(dialer.clone(), share.node_ids()).with_options(options.clone()), Base { dialer, options }, nodes)
            }
            _ => {
                let dialer: Arc<dyn Dialer> = Arc::new(Dial(self.0.routers.clone()));
                let probe = Pool::new(dialer.clone(), Candidates(self.0.routers.clone())).with_options(Self::options());
                (probe, Base { dialer, options: Self::options() }, 0)
            }
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .map_err(|e| RemoteError::Failed { message: format!("no runtime for the pool: {e}") })?;
        let watch = {
            let _in = rt.enter();
            PoolWatch::spawn(probe)
        };
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        std::thread::Builder::new()
            .name("morph-ymir-pool".into())
            .spawn(move || {
                let _ = rt.block_on(stopped);
            })
            .map_err(|e| RemoteError::Failed { message: format!("no thread for the pool: {e}") })?;
        let running = Arc::new(Running { watch, base, via, shared_nodes, _stop: stop });
        st.running = Some(running.clone());
        Ok(running)
    }

    /// The pool as the picker shows it now (starts following it on first use).
    pub fn status(&self) -> PoolStatus {
        match self.running() {
            Ok(r) => r.watch.status(),
            Err(error) => PoolStatus::Unreachable { error, last: None },
        }
    }

    /// How many nodes the pool has to ask: the Ymir devices linked to this profile that are online,
    /// or the nodes a share link names.
    pub fn node_count(&self) -> usize {
        match self.running() {
            Ok(r) if r.via == Via::Share => r.shared_nodes,
            _ => self.0.routers.get().map(|r| Candidates::filter(r.nodes()).len()).unwrap_or(0),
        }
    }

    /// Waits up to `wait` for an answer from the pool before a turn: the first catalog after
    /// start, or, when the pool was unreachable, one more round asked now (not after the backoff),
    /// so a turn right after the inference node came back goes there instead of falling back.
    pub async fn settled(&self, wait: Duration) {
        let Ok(running) = self.running() else { return };
        let mut rx = running.watch.receiver();
        let unreachable = matches!(&*rx.borrow_and_update(), PoolStatus::Unreachable { .. });
        if unreachable {
            running.watch.retry();
            let _ = tokio::time::timeout(wait, rx.changed()).await;
            return;
        }
        let _ = tokio::time::timeout(wait, rx.wait_for(|s| !matches!(s, PoolStatus::Searching { last: None }))).await;
    }

    /// A model for one turn on the pool: `model` (a catalog id) or the pool's choice.
    pub fn model(&self, model: Option<&str>) -> PoolModel {
        let pool = match self.running() {
            Ok(r) => Pool::new(r.base.dialer.clone(), r.watch.nodes()).with_options(r.base.options.clone()),
            Err(_) => Pool::new(Arc::new(Dial(self.0.routers.clone())), CatalogNodes::default()).with_options(Self::options()),
        };
        let m = PoolModel::new(pool);
        match model {
            Some(id) => m.with_model(id),
            None => m,
        }
    }

    /// The label of a pool node (a peer id), for notices: a linked device's name, or for a shared
    /// pool the link's name for it.
    pub fn label(&self, peer: &str) -> String {
        if let Some(label) = self.0.routers.get().and_then(|r| r.nodes().into_iter().find(|n| n.peer_id == peer).map(|n| n.label)) {
            return label;
        }
        match self.share() {
            Some(share) if share.nodes.iter().any(|n| n.peer_id == peer) => share.name.unwrap_or_else(|| "the shared pool".into()),
            _ => "another node".into(),
        }
    }

    /// Asks the pool's nodes again now instead of when the backoff ends, and returns what to
    /// follow for the answer ([`Check::state`]). It never waits.
    pub fn check(&self) -> Check {
        let at = Instant::now();
        match self.running() {
            Ok(r) => {
                let mut rx = r.watch.receiver();
                rx.borrow_and_update();
                r.watch.retry();
                Check { at, via: r.via, rx: Some(rx), nodes: self.node_count(), failed: None }
            }
            Err(e) => Check { at, via: self.via(), rx: None, nodes: 0, failed: Some(e) },
        }
    }
}

/// How long a check waits for an answer before it says none came: longer than a node gets to accept.
pub const CHECK_PATIENCE: Duration = Duration::from_secs(15);

/// What a check says now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    /// The nodes were asked again; no answer yet.
    Checking,
    /// A node answered with its catalog.
    Connected {
        via: Via,
        /// Nodes the pool has to ask (online Ymir devices, or the share's nodes).
        nodes: usize,
        /// Chat models in the catalog, and how many are ready now.
        models: usize,
        ready: usize,
    },
    /// Nothing answered, in plain words.
    Failed { reason: String },
}

/// One press of Check connection: follow it with [`Check::state`].
pub struct Check {
    at: Instant,
    via: Via,
    rx: Option<tokio::sync::watch::Receiver<PoolStatus>>,
    nodes: usize,
    failed: Option<RemoteError>,
}

impl Check {
    /// Where the check is at `now`.
    pub fn state(&self, now: Instant) -> Connection {
        let waited = now.saturating_duration_since(self.at);
        if let Some(e) = &self.failed {
            return Connection::Failed { reason: plain_reason(e, self.via) };
        }
        let Some(rx) = &self.rx else { return Connection::Checking };
        let status = rx.borrow().clone();
        judge(&status, rx.has_changed().unwrap_or(true), waited, self.via, self.nodes)
    }
}

/// The check's rule, apart from the clock and the channel: a live catalog is an answer; a
/// failure counts once the nodes were asked again after the press (`refreshed`) or the patience
/// is out; until then it is still checking.
pub fn judge(status: &PoolStatus, refreshed: bool, waited: Duration, via: Via, nodes: usize) -> Connection {
    match status {
        PoolStatus::Live { .. } => {
            let models = status.chat_models(Modalities::TEXT);
            let ready = models.iter().filter(|m| m.state == ModelState::Warm).count();
            Connection::Connected { via, nodes, models: models.len(), ready }
        }
        PoolStatus::Unreachable { error, .. } if refreshed || waited >= CHECK_PATIENCE => Connection::Failed { reason: plain_reason(error, via) },
        _ if waited >= CHECK_PATIENCE => Connection::Failed { reason: format!("No node answered in {} seconds.", CHECK_PATIENCE.as_secs()) },
        _ => Connection::Checking,
    }
}

/// Why the pool didn't answer, for a person: what happened and what to do about it.
pub fn plain_reason(error: &RemoteError, via: Via) -> String {
    match error {
        RemoteError::Refused { message } => {
            let m = message.as_str();
            let has = |w: &str| m.contains(w);
            if via == Via::Share && has("not-shared") {
                "The pool's owner hasn't shared it with this profile's identity yet. They run `ymirctl pool share` with the Identity shown here."
                    .into()
            } else if has("unshared") || has("guest-revoked") {
                "The pool's owner has stopped sharing it with this profile.".into()
            } else if has("share-expired") {
                "The owner's share has expired; ask for a new one.".into()
            } else if has("guest-peer-not-pinned") {
                "The owner shared the pool with other devices only. Ask them to add this device (or share without pinning).".into()
            } else if has("guest-scope") {
                "The owner's share doesn't include the model catalog.".into()
            } else if via == Via::Share && has("wrong-user") {
                "That node doesn't take guests (it is on an older Ymir, or isn't a pool node).".into()
            } else if via == Via::Roster {
                format!("The Ymir node doesn't accept this device ({m}). Link it into the node's identity, or open a share link.")
            } else {
                format!("The pool refused this device: {m}.")
            }
        }
        RemoteError::Unreachable { message } if message.contains("sync node is not running") || message.contains("locked") => {
            format!("This profile can't dial yet: {message}.")
        }
        RemoteError::Unreachable { .. } | RemoteError::Timeout | RemoteError::Closed => match via {
            Via::Roster => "No linked Ymir node answered. Check that ymird is running and the node is online.".into(),
            Via::Share => "None of the shared pool's nodes answered. Check that one is online; if they moved, ask the owner for a fresh link.".into(),
        },
        RemoteError::BadRequest { message } => message.clone(),
        RemoteError::Unsupported { .. } => "The node doesn't serve the model catalog. It needs Ymir 0.23 or newer.".into(),
        other => format!("The pool answered with an error: {other}."),
    }
}

static POOLS: Mutex<Vec<(PathBuf, String, YmirPool)>> = Mutex::new(Vec::new());

/// The Ymir pool of profile `profile` under `home` (one per process).
pub fn for_profile(home: &Path, profile: &str) -> YmirPool {
    let mut pools = POOLS.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((_, _, p)) = pools.iter().find(|(h, id, _)| h == home && id == profile) {
        return p.clone();
    }
    let pool = YmirPool::default();
    *pool.0.profile.lock().unwrap_or_else(|p| p.into_inner()) = Some((home.to_path_buf(), profile.to_string()));
    pools.push((home.to_path_buf(), profile.to_string(), pool.clone()));
    pool
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use weirdnet_agent::remote::catalog::{Catalog, CatalogFeed, CatalogModel, ModelState, Purpose};
    use weirdnet_agent::remote::{Authorize, Caller};
    use weirdnet_agent::serve::{Guest, GuestAuth, GuestPolicy, GuestScope, Server, Serving};
    use weirdnet_net::profile::WEIRDNET;
    use weirdnet_net::{Keypair, Node};
    use weirdnet_sync::{Roster, SyncState, node_config, start_node};

    fn live(models: &[(&str, ModelState)]) -> PoolStatus {
        let models = models.iter().map(|(id, s)| CatalogModel::new(*id, Purpose::Chat, *s)).collect();
        PoolStatus::Live { node: "12D3KooWNode".into(), catalog: Catalog::new(1, models) }
    }

    fn unreachable_status(e: RemoteError) -> PoolStatus {
        PoolStatus::Unreachable { error: e, last: None }
    }

    const SOON: Duration = Duration::from_secs(1);

    #[test]
    fn a_live_catalog_is_an_answer_whether_or_not_it_was_asked_again() {
        let s = live(&[("a", ModelState::Warm), ("b", ModelState::Loadable)]);
        for refreshed in [false, true] {
            assert_eq!(judge(&s, refreshed, SOON, Via::Roster, 2), Connection::Connected { via: Via::Roster, nodes: 2, models: 2, ready: 1 });
        }
        assert_eq!(judge(&live(&[]), false, SOON, Via::Share, 1), Connection::Connected { via: Via::Share, nodes: 1, models: 0, ready: 0 });
    }

    #[test]
    fn a_failure_is_reported_once_the_nodes_were_asked_again_and_not_before() {
        let down = unreachable_status(RemoteError::Timeout);
        // The status that was there when the button was pressed is not the answer to it.
        assert_eq!(judge(&down, false, SOON, Via::Roster, 1), Connection::Checking);
        assert_eq!(judge(&PoolStatus::Searching { last: None }, false, SOON, Via::Roster, 1), Connection::Checking);
        // The round after the press ended.
        match judge(&down, true, SOON, Via::Roster, 1) {
            Connection::Failed { reason } => assert!(reason.contains("ymird is running"), "{reason}"),
            other => panic!("{other:?}"),
        }
        // Nothing came at all: the patience runs out, whatever the status was.
        match judge(&down, false, CHECK_PATIENCE, Via::Share, 1) {
            Connection::Failed { reason } => assert!(reason.contains("shared pool's nodes"), "{reason}"),
            other => panic!("{other:?}"),
        }
        match judge(&PoolStatus::Searching { last: None }, false, CHECK_PATIENCE, Via::Roster, 1) {
            Connection::Failed { reason } => assert!(reason.contains("15 seconds"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_reasons_say_what_to_do() {
        let refused = |m: &str| RemoteError::Refused { message: m.into() };
        let r = |m: &str, via| plain_reason(&refused(m), via);
        assert!(r("not-shared", Via::Share).contains("hasn't shared it"));
        assert!(r("unshared", Via::Share).contains("stopped sharing"));
        assert!(r("share-expired", Via::Share).contains("expired"));
        assert!(r("guest-peer-not-pinned", Via::Share).contains("other devices only"));
        assert!(r("guest-scope", Via::Share).contains("catalog"));
        assert!(r("wrong-user", Via::Share).contains("doesn't take guests"));
        assert!(r("unknown-device", Via::Roster).contains("Link it into the node's identity"));
        assert!(r("something-new", Via::Share).contains("something-new"));
        let down = |m: &str| plain_reason(&RemoteError::Unreachable { message: m.into() }, Via::Share);
        assert!(down("this profile's sync node is not running").contains("can't dial yet"));
        assert!(down("this profile is locked").contains("locked"));
        assert!(down("no route").contains("None of the shared pool's nodes answered"));
        assert!(plain_reason(&RemoteError::Unsupported { message: "x".into() }, Via::Roster).contains("Ymir 0.23"));
        for e in [RemoteError::Timeout, RemoteError::Closed] {
            assert!(plain_reason(&e, Via::Roster).contains("No linked Ymir node answered"));
        }
    }

    // ---- a guest and an owner, two identities, in one process over a real sync node each ----

    struct Dev {
        key: Keypair,
        user: Keypair,
        cert: weirdnet_net::user::NodeCert,
    }

    fn dev(label: &str) -> Dev {
        let user = Keypair::generate_ed25519();
        let key = Keypair::generate_ed25519();
        let cert = Roster::self_certify(&WEIRDNET, &user, &key.public().to_peer_id().to_string(), label, 1).unwrap();
        Dev { key, user, cert }
    }

    type SyncNodeT = Node<Vec<u8>, Vec<u8>>;

    fn up(d: &Dev) -> (Arc<SyncNodeT>, Arc<Mutex<SyncState>>) {
        let mut st = SyncState::new(vec![9; 32], d.user.public(), d.cert.clone(), Some(&d.key), vec!["bookmarks".into()]).unwrap();
        st.auto_first_rotation = false;
        let st = Arc::new(Mutex::new(st));
        (Arc::new(start_node(d.key.clone(), node_config(true), st.clone()).unwrap()), st)
    }

    struct World {
        _rt: tokio::runtime::Runtime,
        _server: Server,
        _owner: Arc<SyncNodeT>,
        feed: CatalogFeed,
        granted: Arc<AtomicBool>,
        guest: DeviceCaller,
        owner_user: String,
        share: PoolShare,
    }

    fn world() -> World {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let (owner, guest) = (dev("Ymir on rack"), dev("Morph on desk"));
        let (owner_node, _owner_state) = up(&owner);
        let (guest_node, guest_state) = up(&guest);
        let granted = Arc::new(AtomicBool::new(false));
        let (g, guest_id) = (granted.clone(), weirdnet_net::user::user_id(&guest.user.public()));
        let policy: GuestPolicy = Arc::new(move |guest: &Guest, scope: GuestScope| {
            if scope != GuestScope::Catalog || guest.user_id != guest_id {
                return Err(RemoteError::refused("guest-scope"));
            }
            g.load(Ordering::SeqCst).then_some(()).ok_or_else(|| RemoteError::refused("not-shared"))
        });
        let auth = Arc::new(GuestAuth::new(&WEIRDNET, &owner.user.public(), policy));
        let authorize: Arc<dyn Authorize> = Arc::new(move |c: &Caller| auth.admit(c, GuestScope::Catalog).map(|_| ()));
        let feed = CatalogFeed::new(authorize).rechecking();
        feed.publish(vec![
            CatalogModel::new("qwen3-8b", Purpose::Chat, ModelState::Warm),
            CatalogModel::new("llama", Purpose::Chat, ModelState::Loadable),
        ]);
        let server = {
            let _in = rt.enter();
            Server::start(&owner_node, Serving { infer: None, catalog: Some(Arc::new(feed.clone())), announce: false }).unwrap()
        };
        let mut addrs = Vec::new();
        for _ in 0..200 {
            addrs = owner_node.status().listening.clone();
            if !addrs.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!addrs.is_empty(), "the owner's node never listened");
        let peer = owner.key.public().to_peer_id().to_string();
        let share = PoolShare::new(weirdnet_net::user::user_id(&owner.user.public()))
            .with_name("Test pool")
            .with_node(&peer, addrs.iter().map(|a| format!("{a}/p2p/{peer}")).collect());
        let guest = DeviceCaller::new(guest_node, guest_state, |_| Vec::new());
        World { _rt: rt, _server: server, _owner: owner_node, feed, granted, guest, owner_user: share.owner.clone(), share }
    }

    /// Follows a check to its end.
    fn finish(check: &Check) -> Connection {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let s = check.state(Instant::now());
            if s != Connection::Checking || Instant::now() > end {
                return s;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn a_guest_follows_the_owners_pool_through_a_share_until_it_is_unshared() {
        let w = world();
        let pool = YmirPool::with_caller(w.guest.clone());
        assert_eq!(pool.via(), Via::Roster, "no share yet: the roster path");
        assert_ne!(w.guest.user_id(), w.owner_user, "two identities");

        pool.set_share(Some(w.share.clone())).unwrap();
        assert_eq!(pool.via(), Via::Share);
        assert_eq!(pool.share().as_ref(), Some(&w.share));

        // Not granted: the owner's node refuses the guest, and the check says what to do.
        match finish(&pool.check()) {
            Connection::Failed { reason } => assert!(reason.contains("hasn't shared it"), "{reason}"),
            other => panic!("expected a refusal, got {other:?}"),
        }
        assert!(!pool.status().is_live());

        // Granted: the next check asks again at once and sees the catalog.
        w.granted.store(true, Ordering::SeqCst);
        let check = pool.check();
        assert_eq!(finish(&check), Connection::Connected { via: Via::Share, nodes: 1, models: 2, ready: 1 });
        assert!(pool.status().is_live());
        assert_eq!(pool.status().catalog().map(|c| c.models.len()), Some(2));
        assert_eq!(pool.node_count(), 1);
        assert_eq!(pool.label(&w.share.nodes[0].peer_id), "Test pool");

        // The catalog it follows is live: a model the owner adds shows up.
        w.feed.publish(vec![CatalogModel::new("qwen3-8b", Purpose::Chat, ModelState::Warm)]);
        let end = Instant::now() + Duration::from_secs(10);
        while pool.status().catalog().map(|c| c.models.len()) != Some(1) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(pool.status().catalog().map(|c| c.models.len()), Some(1));

        // Unshared: the live subscription closes within the owner's recheck, then the check says so.
        w.granted.store(false, Ordering::SeqCst);
        let end = Instant::now() + Duration::from_secs(30);
        while pool.status().is_live() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!pool.status().is_live(), "the guest was not cut off");
        match finish(&pool.check()) {
            Connection::Failed { reason } => assert!(reason.contains("hasn't shared it"), "{reason}"),
            other => panic!("{other:?}"),
        }

        // Removing the share goes back to the roster path.
        pool.set_share(None).unwrap();
        assert_eq!(pool.via(), Via::Roster);
        assert_eq!(pool.share(), None);
    }

    #[test]
    fn a_share_for_the_profiles_own_identity_is_not_used() {
        let w = world();
        let pool = YmirPool::with_caller(w.guest.clone());
        let mine = PoolShare::new(w.guest.user_id()).with_node("12D3KooWNode", vec![]);
        pool.set_share(Some(mine)).unwrap();
        assert_eq!(pool.via(), Via::Roster, "a profile in the pool's identity uses the roster path");
    }

    #[test]
    fn an_expired_share_is_refused_before_anything_is_dialled() {
        let w = world();
        let pool = YmirPool::with_caller(w.guest.clone());
        let expired = w.share.clone().with_expires_at(1);
        pool.set_share(Some(expired)).unwrap();
        match pool.check().state(Instant::now()) {
            Connection::Failed { reason } => assert!(reason.contains("expired"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }
}
