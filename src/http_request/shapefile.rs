//! The traffic "shape" for HTTP requests: a weighted population of domains, plus
//! the hostname generation and weighted sampling used to build and draw from it.

use std::sync::Arc;

use rand::distr::{weighted::WeightedIndex, Distribution};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    pub hostname: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shapefile {
    pub domains: Vec<Domain>,
}

// ── Hostname generation ────────────────────────────────────────────────

const ADJECTIVES: &[&str] = &[
    "swift", "bright", "calm", "clear", "cool", "crisp", "dark", "deep", "fair", "fast", "fine",
    "firm", "flat", "free", "fresh", "gold", "grand", "green", "grey", "hard", "high", "keen",
    "kind", "lean", "light", "live", "long", "loud", "low", "main", "mild", "near", "neat", "next",
    "nice", "odd", "old", "open", "pale", "past", "pink", "plain", "prime", "pure", "rare", "raw",
    "real", "red", "rich", "ripe", "safe", "sharp", "short", "shy", "slim", "slow", "smart",
    "soft", "solar", "solid", "south", "spare", "split", "stark", "still", "stone", "super",
    "sure", "tall", "tame", "thin", "tidy", "tiny", "true", "twin", "vast", "warm", "west", "wide",
    "wild", "wise", "young", "zero", "blue", "bold", "coral", "dawn", "dusk", "ember", "frost",
    "glow", "haze", "iron", "jade", "lunar", "maple", "nova", "oak", "peak", "quartz", "rust",
    "sage", "teal", "ultra", "vivid", "wave", "zinc",
];

const NOUNS: &[&str] = &[
    "tiger", "falcon", "river", "cloud", "storm", "ridge", "cedar", "delta", "flint", "grove",
    "haven", "pearl", "shore", "spark", "trail", "brook", "crane", "drift", "field", "forge",
    "frost", "grain", "heart", "isle", "jewel", "knoll", "lance", "marsh", "north", "orbit",
    "patch", "quest", "realm", "scope", "shard", "stone", "surge", "thorn", "vault", "watch",
    "bloom", "crest", "dune", "eagle", "flame", "glade", "heron", "inlet", "kelp", "ledge", "mesa",
    "nest", "olive", "petal", "quail", "robin", "slate", "spire", "terra", "unity", "vale",
    "wharf", "apex", "basin", "cliff", "dove", "ember", "fern", "gate", "hive", "ivory", "jetty",
    "kite", "lark", "mill", "node", "oasis", "pike", "reef", "seed", "tide", "umber", "vine",
    "wren", "arch", "beam", "coral", "drum", "echo", "fable", "guild", "helm", "index", "lotus",
    "mist", "nexus", "opus", "plume",
];

/// Pre-shuffled pool of `{adjective}-{noun}.hydrant.internal` hostnames.
/// Exhaustion triggers a new round with incrementing `-N` suffix.
pub struct HostnamePool {
    bases: Vec<String>,
    index: usize,
    suffix: u32,
}

impl HostnamePool {
    pub fn new(rng: &mut impl Rng) -> Self {
        let mut bases = Vec::with_capacity(ADJECTIVES.len() * NOUNS.len());
        for adj in ADJECTIVES {
            for noun in NOUNS {
                bases.push(format!("{adj}-{noun}"));
            }
        }
        bases.shuffle(rng);
        Self { bases, index: 0, suffix: 1 }
    }

    pub fn next(&mut self, rng: &mut impl Rng) -> String {
        if self.index < self.bases.len() {
            let base = &self.bases[self.index];
            self.index += 1;
            format!("{base}.hydrant.internal")
        } else {
            self.suffix += 1;
            self.bases.shuffle(rng);
            self.index = 1;
            format!("{}-{}.hydrant.internal", self.bases[0], self.suffix)
        }
    }
}

// ── Domain selector ────────────────────────────────────────────────────

/// Weighted domain selector for O(1) sampling.
#[derive(Clone)]
pub struct DomainSelector {
    shapefile: Arc<Shapefile>,
    dist: WeightedIndex<f64>,
}

impl DomainSelector {
    pub fn new(shapefile: Arc<Shapefile>) -> Self {
        let weights: Vec<f64> = shapefile.domains.iter().map(|d| d.weight).collect();
        let dist = WeightedIndex::new(&weights).expect("all domain weights must be positive");
        Self { shapefile, dist }
    }

    pub fn select(&self, rng: &mut impl Rng) -> &Domain {
        let idx = self.dist.sample(rng);
        &self.shapefile.domains[idx]
    }
}
