//! Bounded safety model. Assumes a linearizable majority store, durable
//! receiver dedupe and immutable input. Does not model Raft internals.
use std::collections::{HashSet, VecDeque};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
struct State {
    epoch: u8,
    owner: u8,
    observed: [Option<(u8, u8)>; 3],
    paid: bool,
    acked: bool,
}
#[derive(Clone, Copy, Debug)]
enum Op {
    Read,
    Crash,
    Claim,
    Pay,
    Ack,
}
const OPS: [Op; 5] = [Op::Read, Op::Crash, Op::Claim, Op::Pay, Op::Ack];
impl State {
    fn step(mut self, i: usize, op: Op, guarded: bool) -> Self {
        let old = self;
        let current = self.observed[i] == Some((self.epoch, self.owner));
        match op {
            Op::Read => self.observed[i] = Some((self.epoch, self.owner)),
            Op::Crash => self.observed[i] = None,
            Op::Claim
                if self.epoch < 4
                    && !self.acked
                    && i != self.owner as usize
                    && self.observed[i].is_some()
                    && (current || !guarded) =>
            {
                self.epoch += 1;
                self.owner = i as u8;
                self.observed[i] = Some((self.epoch, self.owner));
            }
            Op::Pay if current && i == self.owner as usize => self.paid = true,
            Op::Ack if current && i == self.owner as usize && self.paid => self.acked = true,
            _ => {}
        }
        assert!(!self.acked || self.paid);
        assert!(!old.acked || self.acked);
        assert!(!old.paid || self.paid);
        if self.owner != old.owner {
            assert!(current, "stale takeover");
            assert_eq!(self.epoch, old.epoch + 1);
        }
        self
    }
}
#[test]
fn explore() {
    let mut seen = HashSet::from([State::default()]);
    let mut queue = VecDeque::from([State::default()]);
    while let Some(s) = queue.pop_front() {
        for i in 0..3 {
            for op in OPS {
                let next = s.step(i, op, true);
                if seen.insert(next) {
                    queue.push_back(next)
                }
            }
        }
    }
    assert!(seen.iter().any(|s| s.epoch == 4 && s.acked));
    println!("{} states", seen.len());
}
#[test]
#[should_panic(expected = "stale takeover")]
fn missing_guard_counterexample() {
    State::default()
        .step(1, Op::Read, true)
        .step(2, Op::Read, true)
        .step(1, Op::Claim, true)
        .step(2, Op::Claim, false);
}
fn random(x: &mut u64) -> usize {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    (*x >> 32) as usize
}
#[test]
fn directed_faults() {
    let mut counts = [0usize; 5];
    for seed in 1..=4096 {
        let mut rng = seed;
        let mut s = State::default();
        let mut pending = Vec::new();
        for tick in 0..128 {
            let i = random(&mut rng) % 3;
            let op = OPS[random(&mut rng) % OPS.len()];
            let links = random(&mut rng);
            if matches!(op, Op::Crash) {
                s = s.step(i, op, true);
                counts[0] += 1;
                continue;
            }
            let reach = |j: usize, k: usize| links & (1 << (3 * j + k)) != 0;
            if !(0..3).any(|j| j != i && reach(i, j) && reach(j, i)) {
                counts[1] += 1;
                continue;
            }
            if random(&mut rng) % 7 == 0 {
                counts[2] += 1;
                continue;
            }
            let packet = (tick + random(&mut rng) % 8, i, op, s.observed[i]);
            pending.push(packet);
            if random(&mut rng) % 5 == 0 {
                pending.push(packet);
                counts[3] += 1
            }
            while let Some(pos) = pending.iter().rposition(|p| p.0 <= tick) {
                if pos > 0 {
                    counts[4] += 1
                }
                let (_, node, cmd, guard) = pending.remove(pos);
                let local = s.observed[node];
                if !matches!(cmd, Op::Read) {
                    s.observed[node] = guard
                }
                let epoch = s.epoch;
                s = s.step(node, cmd, true);
                if !matches!(cmd, Op::Read) && epoch == s.epoch {
                    s.observed[node] = local
                }
            }
        }
        // Drop outstanding transport work and retry from a fresh authoritative read.
        let node = s.owner as usize;
        s = s
            .step(node, Op::Read, true)
            .step(node, Op::Pay, true)
            .step(node, Op::Ack, true);
        assert!(s.acked, "seed {seed}");
    }
    assert!(counts.iter().all(|n| *n > 1000));
    println!("crashes, partitions, drops, duplicates, reordered deliveries {counts:?}");
}
