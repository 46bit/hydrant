# Hydrant

Synthetic data generator for testing data systems. It produces realistic but
deliberately messy event streams — skewed, late, and out of order — so you can
exercise a data system against the kind of input it finds hardest.

Each kind of synthetic data lives in its own module under `src/`. Today there is one:
HTTP request analytics.

The library is also consumed directly by the [weir](../weir) stream-processing engine
as a source of test data.

## HTTP Requests

A firehose of synthetic HTTP requests — each event a single request, with a timestamp,
hostname, country, method, status code, and request/response sizes.

It works in two steps: generate a *shapefile* (the fixed, skewed traffic shape), then
stream events shaped by it.

### Generating

Generate a shapefile:

```
cargo run -- http-request shapefile --domains 5000 --output shapefile.json
```

Stream events over SSE (served at `http://localhost:8080/events`, one JSON object per event):

```
cargo run -- http-request sse --shapefile shapefile.json --rate 10000
```

...or to stdout (one `<age_seconds> <json>` line per event):

```
cargo run -- http-request stdout --shapefile shapefile.json --rate 10000
```

### Distribution model

Each event is sampled from a set of independent distributions, chosen to look roughly
like real web traffic:

- **Domain** — Pareto-weighted (`Pareto(0.8)`). Traffic is highly skewed: a handful of
  domains receive most requests, with a long tail of quiet ones. This is the one part
  fixed up front, in the shapefile.
- **Country** — weighted toward a few large markets (US, DE, GB, …), with a long tail.
- **Status code** — mostly `200`, with realistic shares of `304`, `404`, other `3xx`,
  and the occasional `5xx`.
- **Method** — GET-heavy, then POST, with smaller shares of HEAD/PUT/DELETE/OPTIONS/PATCH.
- **Request size** — depends on method: small for GET/HEAD, larger for POST/PUT/PATCH.
- **Response size** — log-normal, clamped to a sane range.
- **Timestamp** — each event is *aged* backwards by an exponential delay plus uniform
  jitter, so events arrive late and out of order rather than in neat timestamp order.

### Not modelled

- Traffic that evolves over time (diurnal patterns, growth, spikes). All domains have static weights.
- Per-domain country/status distributions. All domains share the same global distributions.
- Correlated fields (e.g. higher error rates for specific domains, larger responses for specific paths).
- Realistic request timing (bursty arrivals, correlated requests within sessions).
- Domain lifecycle events (new domains appearing, existing domains disappearing).

### Code

- `src/http_request/event.rs` — the `HttpRequestEvent` type.
- `src/http_request/generator.rs` — the event generator and the timestamp ager (the
  field distributions above live here).
- `src/http_request/shapefile.rs` — the domain shapefile, hostname generation, and
  weighted domain sampling.
- `src/bin/hydrant/` — the `hydrant` CLI. `main.rs` dispatches subcommands to the
  handlers in `http_request/{shapefile,sse,stdout}.rs` (the `Pareto(0.8)` weighting
  lives in `shapefile.rs`).
