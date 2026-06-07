use std::path::PathBuf;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use chrono::Utc;
use hydrant::http_request::{DomainSelector, EventAger, HttpRequestEventGenerator, Shapefile};
use rand::rngs::StdRng;
use rand::SeedableRng;

#[derive(clap::Args)]
pub struct Args {
    /// Path to the shapefile
    #[arg(long, default_value = "shapefile.json")]
    pub shapefile: PathBuf,

    /// Target events per second
    #[arg(long, default_value_t = 10000)]
    pub rate: u64,

    /// Events per batch (for rate control granularity)
    #[arg(long, default_value_t = 100)]
    pub batch_size: u64,
}

pub fn run(args: Args) {
    let shapefile_json =
        std::fs::read_to_string(&args.shapefile).expect("failed to read shapefile");
    let shapefile: Arc<Shapefile> =
        Arc::new(serde_json::from_str(&shapefile_json).expect("failed to parse shapefile"));

    eprintln!("Loaded shapefile: {} domains", shapefile.domains.len());
    eprintln!("Target rate: {} events/s", args.rate);
    eprintln!("Batch size: {} events", args.batch_size);

    let domain_selector = DomainSelector::new(shapefile);
    let mut rng = StdRng::from_os_rng();
    let sampler = HttpRequestEventGenerator::new();
    let ager = EventAger::default();

    let batch_interval = Duration::from_secs_f64(args.batch_size as f64 / args.rate as f64);

    loop {
        let batch_start = Instant::now();

        for _ in 0..args.batch_size {
            let domain = domain_selector.select(&mut rng);
            let mut event = sampler.sample_event(&mut rng, domain);
            ager.age_event(&mut rng, &mut event);

            let age = (Utc::now() - event.timestamp).num_seconds();
            let json = serde_json::to_string(&event).unwrap();
            println!("{} {}", age, json);
        }

        // Rate control: sleep for the remainder of the batch interval
        let elapsed = batch_start.elapsed();
        if elapsed < batch_interval {
            sleep(batch_interval - elapsed);
        }
    }
}
