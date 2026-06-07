use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::routing::get;
use axum::Router;
use hydrant::http_request::{DomainSelector, EventAger, HttpRequestEventGenerator, Shapefile};
use rand::rngs::StdRng;
use rand::SeedableRng;
use tokio_stream::Stream;

#[derive(clap::Args)]
pub struct Args {
    /// Path to the shapefile
    #[arg(long, default_value = "shapefile.json")]
    pub shapefile: PathBuf,

    /// Target events per second
    #[arg(long, default_value_t = 10000)]
    pub rate: u64,

    /// Listen address
    #[arg(long, default_value = "0.0.0.0:8080")]
    pub bind: String,

    /// Events per batch (for rate control granularity)
    #[arg(long, default_value_t = 100)]
    pub batch_size: u64,
}

struct AppState {
    domain_selector: Arc<DomainSelector>,
    rate: u64,
    batch_size: u64,
}

pub fn run(args: Args) {
    let rt = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    rt.block_on(serve(args));
}

async fn serve(args: Args) {
    let shapefile_json =
        std::fs::read_to_string(&args.shapefile).expect("failed to read shapefile");
    let shapefile: Arc<Shapefile> =
        Arc::new(serde_json::from_str(&shapefile_json).expect("failed to parse shapefile"));

    eprintln!("Loaded shapefile: {} domains", shapefile.domains.len());
    eprintln!("Target rate: {} events/s", args.rate);
    eprintln!("Batch size: {} events", args.batch_size);
    eprintln!("Listening on {}", args.bind);

    let domain_selector = Arc::new(DomainSelector::new(shapefile));

    let state = Arc::new(AppState {
        domain_selector,
        rate: args.rate,
        batch_size: args.batch_size,
    });

    let app = Router::new()
        .route("/events", get(sse_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&args.bind)
        .await
        .expect("failed to bind");

    eprintln!("SSE endpoint ready at http://{}/events", args.bind);

    axum::serve(listener, app).await.expect("server error");
}

async fn sse_handler(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> Sse<impl Stream<Item = Result<SseEvent, Infallible>>> {
    eprintln!("Client connected");

    let stream = async_stream::stream! {
        let mut rng = StdRng::from_os_rng();
        let sampler = HttpRequestEventGenerator::new();
        let ager = EventAger::default();

        let batch_size = state.batch_size;
        let batch_interval = Duration::from_secs_f64(batch_size as f64 / state.rate as f64);

        loop {
            let batch_start = tokio::time::Instant::now();

            for _ in 0..batch_size {
                let domain = state.domain_selector.select(&mut rng);
                let mut event = sampler.sample_event(&mut rng, domain);
                ager.age_event(&mut rng, &mut event);

                let json = serde_json::to_string(&event).unwrap();
                yield Ok(SseEvent::default().data(json));
            }

            // Rate control: sleep for the remainder of the batch interval
            let elapsed = batch_start.elapsed();
            if elapsed < batch_interval {
                tokio::time::sleep(batch_interval - elapsed).await;
            }
        }
    };

    Sse::new(stream).keep_alive(KeepAlive::default())
}
