//! Compute lookahead for demand mode (`LARP_LAZY_PIPELINES=demand`).
//!
//! A title thread cannot record past a dispatch whose pipeline is missing,
//! so with every compute pipeline left to its first dispatch the world's load
//! asked for one at a time: a third of a second each, one worker busy and the
//! others idle, no frame for minutes. Selective mode avoids that by making
//! all of the title's 2,682 before it goes on. Demand mode instead has idle
//! workers make, with nothing waiting for them:
//!
//! 1. those a dispatch asked for in an earlier run ([`FILE`]) or in the runs
//!    [`STARTER`] was recorded from, the largest first: the end of a cold load
//!    was some 70 programs of 60 KB, 3 to 5 s each, one after another;
//! 2. while no world is drawn or a title thread waits, guesses from what it
//!    has just asked for ([`Ahead::guess`]). A pass's permutations are created
//!    together and asked for close to each other.
//!
//! What a draw or dispatch asks for always goes first, and worker zero takes
//! nothing from here. These are never counted in `WAITING`: the render-phase
//! fence and the startup hold do not see them.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;

use super::*;

/// The compute shaders dispatches asked for, a container hash a line.
const FILE: &str = "used-compute.txt";
/// The same, recorded from a first load of build 1.0.2.1. Hashes of another
/// build's shaders match nothing and cost nothing.
const STARTER: &str = include_str!("used_compute.txt");
/// The title creates 2,682; the bounds only keep a damaged file harmless.
const FILE_MOST: u64 = 1 << 20;
/// How far from an asked one its neighbours are taken, nearest first.
const RADIUS: usize = 8;
/// How many of the last asked ones have their neighbours taken.
const RECENT: usize = 64;
/// Larger ones take the driver seconds each.
const LARGE_BYTES: usize = 40 << 10;

struct Ahead {
    /// In creation order.
    order: Vec<Arc<Pending>>,
    /// By the pending's address, which `order` keeps alive.
    at: HashMap<usize, usize>,
    used: HashSet<String>,
    likely: VecDeque<usize>,
    recent: VecDeque<usize>,
    /// Asked for in this run and not in the file yet.
    fresh: Vec<String>,
}

impl Ahead {
    fn new(used: HashSet<String>) -> Self {
        Self {
            order: Vec::new(),
            at: HashMap::new(),
            used,
            likely: VecDeque::new(),
            recent: VecDeque::new(),
            fresh: Vec::new(),
        }
    }

    fn created(&mut self, p: &Arc<Pending>) {
        let index = self.order.len();
        if let std::collections::hash_map::Entry::Vacant(v) = self.at.entry(Arc::as_ptr(p) as usize) {
            v.insert(index);
            self.order.push(p.clone());
            if self.used.contains(&p.shaders[0].hash) {
                let bytes = p.largest_stage();
                let place = self.likely.partition_point(|&i| self.order[i].largest_stage() >= bytes);
                self.likely.insert(place, index);
            }
        }
    }

    fn asked(&mut self, p: &Arc<Pending>) {
        let hash = &p.shaders[0].hash;
        if self.used.insert(hash.clone()) {
            self.fresh.push(hash.clone());
        }
        if let Some(&index) = self.at.get(&(Arc::as_ptr(p) as usize)) {
            self.recent.push_front(index);
            self.recent.truncate(RECENT);
        }
    }

    /// The next to make. Under the queue's lock, where claims are made.
    fn pick(&mut self, guess: bool) -> Option<Arc<Pending>> {
        while let Some(index) = self.likely.pop_front() {
            if untouched(&self.order[index]) {
                return Some(self.order[index].clone());
            }
        }
        if guess { self.guess() } else { None }
    }

    /// The title creates many passes as a small program and then two large
    /// permutations of it. It asks for the small one well before the smaller
    /// of the two, and for the other after that. So a permutation first, then
    /// the small ones nearby, nearest first. No other large one: a wrong guess
    /// takes seconds of the driver from what the title stands waiting for
    /// (its waits went from 3.5 to 7 s each with all large ones nearby made).
    fn guess(&self) -> Option<Arc<Pending>> {
        let large = |p: &Pending| p.largest_stage() > LARGE_BYTES;
        let permutation = self.recent.iter().find_map(|&at| {
            let after = self.order[at + 1..].iter().take_while(|p| large(p));
            if large(&self.order[at]) {
                after.take(1).find(|p| untouched(p))
            } else {
                after.take(2).min_by_key(|p| p.largest_stage()).filter(|p| untouched(p))
            }
        });
        permutation.or_else(|| self.near(RADIUS, |p| !large(p))).cloned()
    }

    fn near(&self, radius: usize, wanted: impl Fn(&Pending) -> bool) -> Option<&Arc<Pending>> {
        (1..=radius)
            .flat_map(|d| self.recent.iter().flat_map(move |&at| [at.checked_sub(d), at.checked_add(d)]))
            .flatten()
            .filter_map(|index| self.order.get(index))
            .find(|p| wanted(p) && untouched(p))
    }
}

fn untouched(p: &Pending) -> bool {
    p.queue_state.load(Ordering::Relaxed) == NOT_QUEUED
        && p.asked.load(Ordering::Relaxed) == u64::MAX
        && p.made.get().is_none()
        && super::super::skipped_shader(&p.shaders).is_none()
}

/// Lock order: the queue's lock, then this one.
static AHEAD: Mutex<Option<Ahead>> = Mutex::new(None);
/// Taken by idle workers in this run, and how many the last line said.
static TAKEN: AtomicU64 = AtomicU64::new(0);
static TOLD: AtomicU64 = AtomicU64::new(0);

fn with<R>(f: impl FnOnce(&mut Ahead) -> R) -> R {
    let mut ahead = AHEAD.lock().unwrap_or_else(|e| e.into_inner());
    f(ahead.get_or_insert_with(|| {
        let mut used = super::super::blobs::dir().map(|dir| read(&dir.join(FILE))).unwrap_or_default();
        used.extend(hashes(STARTER));
        tracing::info!(used = used.len(), "pipelines: demand mode makes the compute pipelines earlier runs used ahead");
        Ahead::new(used)
    }))
}

/// `LARP_DEMAND_LOOKAHEAD` (default on; `0`/`off`: every compute pipeline is
/// left to its first dispatch).
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        startup_policy() == StartupPolicy::Demand
            && switch_on(std::env::var("LARP_DEMAND_LOOKAHEAD").ok().as_deref())
    })
}

pub(super) fn created(p: &Arc<Pending>) {
    if on() && p.computes() {
        with(|a| a.created(p));
    }
}

/// The first ask for `p`.
pub(super) fn asked(p: &Arc<Pending>) {
    if on() && p.computes() {
        with(|a| a.asked(p));
    }
}

/// What idle worker `worker` makes ahead, if anything. The caller holds the
/// queue's lock and claims it there.
pub(super) fn pick(worker: usize, in_world: bool) -> Option<Arc<Pending>> {
    if worker == 0 || !on() {
        return None;
    }
    let waited_for = IN_WAIT.load(Ordering::Relaxed) != 0;
    let p = with(|a| a.pick(!in_world || waited_for))?;
    TAKEN.fetch_add(1, Ordering::Relaxed);
    Some(p)
}

/// From the progress thread: starts the workers before the first ask, wakes
/// idle ones, and appends what was asked for to the file.
pub(super) fn tick() {
    if !on() {
        return;
    }
    let (work, fresh) = with(|a| {
        (!a.likely.is_empty() || !a.recent.is_empty(), std::mem::take(&mut a.fresh))
    });
    if work && workers() {
        Work::Any.signal().notify_all();
    }
    let taken = TAKEN.load(Ordering::Relaxed);
    if taken >= TOLD.load(Ordering::Relaxed) + 50 {
        TOLD.store(taken, Ordering::Relaxed);
        let (used, likely) = with(|a| (a.used.len(), a.likely.len()));
        tracing::info!(taken, likely_left = likely, used, "pipelines: demand mode, compute made ahead of its first dispatch");
    }
    if !fresh.is_empty()
        && let Some(dir) = super::super::blobs::dir()
        && let Err(e) = append(&dir.join(FILE), &fresh)
    {
        tracing::debug!(error = %e, "pipelines: the used compute shaders could not be written");
        with(|a| a.fresh.extend(fresh));
    }
}

fn read(path: &Path) -> HashSet<String> {
    let mut text = Vec::new();
    if let Ok(file) = std::fs::File::open(path) {
        let _ = file.take(FILE_MOST).read_to_end(&mut text);
    }
    hashes(&String::from_utf8_lossy(&text)).collect()
}

fn hashes(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .map(str::trim)
        .filter(|l| l.len() == 16 && l.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .map(str::to_owned)
}

fn append(path: &Path, hashes: &[String]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Begin with a line end: a kill can have cut the last line short.
    let text = format!("\n{}\n", hashes.join("\n"));
    std::fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::super::tests::test_shader;
    use super::*;

    fn compute(n: usize) -> Arc<Pending> {
        sized(n, 0)
    }

    fn sized(n: usize, bytes: usize) -> Arc<Pending> {
        let mut shader = test_shader("compute", &format!("{n:016x}"));
        Arc::get_mut(&mut shader).unwrap().container = vec![0; bytes];
        Arc::new(Pending::new(vec![shader], None))
    }

    fn ahead(used: &[usize]) -> (Ahead, Vec<Arc<Pending>>) {
        let mut a = Ahead::new(used.iter().map(|n| format!("{n:016x}")).collect());
        let all: Vec<_> = (0..40).map(compute).collect();
        for p in &all {
            a.created(p);
            a.created(p);
        }
        assert_eq!(a.order.len(), 40);
        (a, all)
    }

    fn take(a: &mut Ahead, all: &[Arc<Pending>], guess: bool) -> Option<usize> {
        let p = a.pick(guess)?;
        p.queue_state.store(MAKING, Ordering::Relaxed);
        all.iter().position(|q| Arc::ptr_eq(q, &p))
    }

    #[test]
    fn nothing_is_made_before_the_title_asks_without_history() {
        let (mut a, all) = ahead(&[]);
        assert_eq!(take(&mut a, &all, true), None);
    }

    #[test]
    fn earlier_runs_come_first_then_the_nearest_neighbours() {
        let (mut a, all) = ahead(&[30, 5]);
        all[20].queue_state.store(REQUESTED, Ordering::Relaxed);
        a.asked(&all[20]);
        let got: Vec<_> = std::iter::from_fn(|| take(&mut a, &all, true)).collect();
        assert_eq!(got[..6], [5, 30, 19, 21, 18, 22]);
        // The neighbourhood ends: demand mode never makes the whole set.
        assert_eq!(got.len(), 2 + 2 * RADIUS);
        assert_eq!(a.fresh, [format!("{:016x}", 20)]);
    }

    #[test]
    fn the_smaller_large_permutation_is_guessed_and_known_large_ones_lead() {
        let mut a = Ahead::new(HashSet::from([format!("{:016x}", 0), format!("{:016x}", 5)]));
        let all: Vec<_> = [1 << 10, 1 << 10, 65 << 10, 62 << 10, 66 << 10, 60 << 10]
            .into_iter().enumerate().map(|(n, bytes)| sized(n, bytes)).collect();
        for p in &all {
            a.created(p);
        }
        assert_eq!(take(&mut a, &all, true), Some(5));
        assert_eq!(take(&mut a, &all, true), Some(0));
        all[1].queue_state.store(REQUESTED, Ordering::Relaxed);
        a.asked(&all[1]);
        assert_eq!(take(&mut a, &all, true), Some(3));
        // The next large one only once the title asks for the one before it.
        assert_eq!(take(&mut a, &all, true), None);
        a.asked(&all[3]);
        assert_eq!(take(&mut a, &all, true), Some(4));
        assert_eq!(take(&mut a, &all, true), None);
    }

    #[test]
    fn the_starter_list_is_whole() {
        let lines = STARTER.lines().filter(|l| !l.trim().is_empty()).count();
        assert!(lines > 500);
        assert_eq!(hashes(STARTER).collect::<HashSet<_>>().len(), lines);
    }

    #[test]
    fn a_drawn_world_gets_no_guesses() {
        let (mut a, all) = ahead(&[3]);
        a.asked(&all[20]);
        assert_eq!(take(&mut a, &all, false), Some(3));
        assert_eq!(take(&mut a, &all, false), None);
    }

    #[test]
    fn requested_ones_are_never_picked() {
        let (mut a, all) = ahead(&[7]);
        all[7].queue_state.store(REQUESTED, Ordering::Relaxed);
        assert_eq!(take(&mut a, &all, true), None);
    }

    #[test]
    fn the_file_survives_a_torn_line() {
        let path = std::env::temp_dir().join(format!("moonshine-used-compute-{}.txt", std::process::id()));
        std::fs::write(&path, "00112233445566").unwrap();
        append(&path, &["0123456789abcdef".into(), "fedcba9876543210".into()]).unwrap();
        let got = read(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(got, HashSet::from(["0123456789abcdef".to_owned(), "fedcba9876543210".to_owned()]));
    }
}
