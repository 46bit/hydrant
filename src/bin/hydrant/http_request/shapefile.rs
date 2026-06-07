use std::fs;
use std::path::PathBuf;

use hydrant::http_request::{Domain, HostnamePool, Shapefile};
use rand_distr::{Distribution, Pareto};

/// Pareto alpha for domain traffic weights. Lower = more skewed (hotter top domains).
const TRAFFIC_ALPHA: f64 = 0.8;

#[derive(clap::Args)]
pub struct Args {
    /// Total number of domains
    #[arg(long, default_value_t = 5000)]
    pub domains: usize,

    /// Output file path
    #[arg(long, default_value = "shapefile.json")]
    pub output: PathBuf,
}

pub fn run(args: Args) {
    let mut rng = rand::rng();

    let traffic_dist = Pareto::new(1.0, TRAFFIC_ALPHA).unwrap();
    let mut hostnames = HostnamePool::new(&mut rng);

    let mut domains: Vec<Domain> = (0..args.domains)
        .map(|_| Domain {
            hostname: hostnames.next(&mut rng),
            weight: traffic_dist.sample(&mut rng),
        })
        .collect();

    // Normalize weights to sum to 1.0
    let total_weight: f64 = domains.iter().map(|d| d.weight).sum();
    for d in &mut domains {
        d.weight /= total_weight;
    }

    // Sort by weight descending (hottest domains first)
    domains.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap());

    let shapefile = Shapefile { domains };
    let json = serde_json::to_string_pretty(&shapefile).expect("failed to serialize shapefile");
    fs::write(&args.output, &json).expect("failed to write shapefile");

    let num_domains = shapefile.domains.len();
    let top_10_weight: f64 = shapefile.domains.iter().take(10).map(|d| d.weight).sum();
    let top_50_weight: f64 = shapefile.domains.iter().take(50).map(|d| d.weight).sum();
    let top_200_weight: f64 = shapefile.domains.iter().take(200).map(|d| d.weight).sum();

    eprintln!("Shapefile written to {}", args.output.display());
    eprintln!();
    eprintln!("  Domains: {}", num_domains);
    eprintln!();
    eprintln!("  Traffic concentration:");
    eprintln!("    Top 10 domains:  {:.1}%", top_10_weight * 100.0);
    eprintln!("    Top 50 domains:  {:.1}%", top_50_weight * 100.0);
    eprintln!("    Top 200 domains: {:.1}%", top_200_weight * 100.0);
}
