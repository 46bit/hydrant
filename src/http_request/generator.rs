//! Samples [`HttpRequestEvent`]s from a set of independent, roughly-realistic
//! distributions, and ages their timestamps so events arrive late and out of order.

use chrono::{Duration, Utc};
use rand::distr::{weighted::WeightedIndex, Distribution};
use rand::Rng;
use rand_distr::{Exp, LogNormal};

use super::event::HttpRequestEvent;
use super::shapefile::Domain;

pub struct HttpRequestEventGenerator {
    country_dist: WeightedIndex<f64>,
    country_codes: Vec<&'static str>,
    status_dist: WeightedIndex<f64>,
    status_codes: Vec<u16>,
    method_dist: WeightedIndex<f64>,
    method_names: Vec<&'static str>,
    response_bytes_dist: LogNormal<f64>,
}

impl HttpRequestEventGenerator {
    pub fn new() -> Self {
        let country_entries: Vec<(&str, f64)> = vec![
            ("US", 30.0), ("DE", 10.0), ("GB", 8.0), ("FR", 6.0), ("IN", 5.0),
            ("JP", 4.0), ("BR", 3.0), ("CA", 3.0), ("AU", 2.0), ("NL", 2.0),
            ("SG", 1.5), ("KR", 1.5), ("SE", 1.0), ("IT", 1.0), ("PL", 1.0),
            ("ES", 1.0), ("RU", 0.8), ("ZA", 0.7), ("TW", 0.5), ("TH", 0.5),
            ("ID", 0.4), ("MX", 0.4), ("AR", 0.3), ("CL", 0.3), ("CO", 0.3),
            ("IE", 0.3), ("CH", 0.3), ("AT", 0.3), ("NO", 0.2), ("FI", 0.2),
            ("DK", 0.2), ("BE", 0.2), ("CZ", 0.2), ("PT", 0.2), ("RO", 0.2),
            ("HU", 0.1), ("MY", 0.1), ("PH", 0.1), ("VN", 0.1), ("NG", 0.1),
            ("UA", 0.3), ("IL", 0.3), ("AE", 0.3), ("HK", 0.3), ("NZ", 0.2),
            ("EG", 0.1), ("KE", 0.1), ("PK", 0.1), ("BD", 0.1), ("PE", 0.1),
        ];
        let country_codes: Vec<&str> = country_entries.iter().map(|(c, _)| *c).collect();
        let country_weights: Vec<f64> = country_entries.iter().map(|(_, w)| *w).collect();
        let country_dist = WeightedIndex::new(&country_weights).unwrap();

        let status_entries: Vec<(u16, f64)> = vec![
            (200, 80.0), (304, 8.0), (404, 4.0), (301, 3.0), (403, 2.0),
            (500, 1.0), (502, 0.5), (503, 0.5), (429, 0.5), (405, 0.5),
        ];
        let status_codes: Vec<u16> = status_entries.iter().map(|(c, _)| *c).collect();
        let status_weights: Vec<f64> = status_entries.iter().map(|(_, w)| *w).collect();
        let status_dist = WeightedIndex::new(&status_weights).unwrap();

        let method_entries: Vec<(&str, f64)> = vec![
            ("GET", 70.0), ("POST", 15.0), ("HEAD", 5.0), ("PUT", 5.0),
            ("DELETE", 2.0), ("OPTIONS", 2.0), ("PATCH", 1.0),
        ];
        let method_names: Vec<&str> = method_entries.iter().map(|(m, _)| *m).collect();
        let method_weights: Vec<f64> = method_entries.iter().map(|(_, w)| *w).collect();
        let method_dist = WeightedIndex::new(&method_weights).unwrap();

        let response_bytes_dist = LogNormal::new(8.5, 1.5).unwrap();

        Self {
            country_dist, country_codes,
            status_dist, status_codes,
            method_dist, method_names,
            response_bytes_dist,
        }
    }

    pub fn sample_event(&self, rng: &mut impl Rng, domain: &Domain) -> HttpRequestEvent {
        let method = self.method_names[self.method_dist.sample(rng)];

        let request_bytes: u64 = match method {
            "GET" | "HEAD" | "DELETE" | "OPTIONS" => rng.random_range(200..=2000),
            "POST" | "PUT" | "PATCH" => rng.random_range(1000..=50000),
            _ => rng.random_range(200..=500),
        };

        let response_bytes_raw: f64 = self.response_bytes_dist.sample(rng);
        let response_bytes = (response_bytes_raw as u64).clamp(100, 2_000_000);

        HttpRequestEvent {
            timestamp: Utc::now(),
            hostname: domain.hostname.clone(),
            country: self.country_codes[self.country_dist.sample(rng)].to_string(),
            status_code: self.status_codes[self.status_dist.sample(rng)],
            request_bytes,
            response_bytes,
            method: method.to_string(),
        }
    }
}

impl Default for HttpRequestEventGenerator {
    fn default() -> Self {
        Self::new()
    }
}

// ── Event ager ─────────────────────────────────────────────────────────

/// Scatters event timestamps backwards in time (exponential delay + uniform jitter)
/// so the firehose emits late, out-of-order events.
pub struct EventAger {
    exp_dist: Exp<f64>,
    event_age_exp_mean: f64,
    event_age_jitter_mean: f64,
}

impl EventAger {
    pub fn new(exp_mean: f64, jitter_mean: f64) -> EventAger {
        EventAger {
            exp_dist: Exp::new(1.0).unwrap(),
            event_age_exp_mean: exp_mean,
            event_age_jitter_mean: jitter_mean,
        }
    }

    pub fn age_event(&self, rng: &mut impl Rng, e: &mut HttpRequestEvent) {
        let exp_part = self.exp_dist.sample(rng) * self.event_age_exp_mean;
        let jitter_part = if self.event_age_jitter_mean > 0.0 {
            rng.random_range(0.0..(2.0 * self.event_age_jitter_mean))
        } else {
            0.0
        };
        let total_seconds_ago = exp_part + jitter_part;
        let nanoseconds_ago = (total_seconds_ago * 1_000_000_000.0).round() as i64;
        e.timestamp -= Duration::nanoseconds(nanoseconds_ago);
    }
}

impl Default for EventAger {
    fn default() -> Self {
        Self::new(15.0, 15.0)
    }
}
