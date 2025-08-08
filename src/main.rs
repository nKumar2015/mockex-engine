mod structs;

use axum::extract::ws::Message;
use axum::http::StatusCode;
use axum::{
    Router,
    extract::ws::{WebSocket, WebSocketUpgrade},
    extract::{Query, State},
    response::{IntoResponse, Response},
    routing::any,
};
use std::{
    collections::HashMap,
    env,
    sync::{Arc, RwLock},
};

use rand::{SeedableRng, rngs::StdRng};
use rand_distr::Distribution;
use tokio::time::{Duration, sleep};
use uuid::Uuid;
// use serde_json::{Value, json};

use crate::structs::*;

#[tokio::main]
async fn main() {
    // Grab port specified in env, default to 9001
    let port = env::var("PORT").unwrap_or_else(|_| "9001".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let shared_state: SharedState = Arc::new(RwLock::new(AppState {
        request_values: HashMap::new(),
    }));

    let app = Router::new()
        .route("/prepare", any(prepare))
        .route("/stream", any(ws_handler))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Server listening on {}", &addr);
    axum::serve(listener, app)
        .await
        .expect("Axum server failed");
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<SharedState>,
) -> Response {
    if let Some(session_params) = state.read().unwrap().request_values.get(&params["key"]) {
        let session_params = session_params.clone();
        ws.on_upgrade(move |ws| stream(ws, session_params))
    } else {
        return (StatusCode::BAD_REQUEST, "Invalid key provided").into_response();
    }
}

async fn prepare(
    Query(params): Query<HashMap<String, String>>,
    State(state): State<SharedState>,
) -> Result<String, (StatusCode, String)> {

    let id = Uuid::new_v4();

    let data_points =
        match get_market_data(params["symbol"].clone(), "1d".to_string(), "1m".to_string()).await {
            Ok(v) => v,
            Err(e) => {
                println!("{e}");
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error Retriving market data".into(),
                ));
            }
        };

    let session_params = SessionParams {
        stock_ticker: params["symbol"].clone(),
        update_interval_ms: params["update_interval"]
            .parse::<u32>()
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid update_interval".into()))?,
        artificial_delay_ms: params["delay"]
            .parse::<u32>()
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid delay".into()))?,
        volatility: params["volatility"]
            .parse::<f32>()
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid volatility".into()))?,
        noise_level: params["noise"]
            .parse::<f32>()
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid noise".into()))?,
        session_length_min: params["length"]
            .parse::<u64>()
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid noise".into()))?,
        // start_time: time, | Consider if we want to support this
        session_id: id.to_string(),
        market_data: data_points,
    };

    state
        .write()
        .unwrap()
        .request_values
        .insert(id.to_string(), session_params);
    Ok(id.to_string())
}

async fn get_market_data(
    symbol: String,
    range: String,
    interval: String,
) -> Result<Vec<QuoteInstance>, reqwest::Error> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?range={range}&interval={interval}"
    );

    let client = reqwest::Client::new();
    let resp: YahooChart = client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (compatible; MockEx/0.1)")
        .send()
        .await?
        .json()
        .await?;

    let result = resp
        .chart
        .result
        .and_then(|mut v| v.pop())
        .expect("Empty result array");

    let mut quote_instances: Vec<QuoteInstance> = vec![];

    let quotes = &result
        .indicators
        .expect("Err reading indicators")
        .quote
        .expect("Err reading quotes")[0];

    let timestamps = result.timestamp.expect("Err reading timestamps");

    for (i, ts) in timestamps.iter().enumerate() {
        if let (Some(open), Some(high), Some(low), Some(close), Some(volume)) = (
            quotes.open.clone().expect("Err reading open val")[i],
            quotes.high.clone().expect("Err reading high val")[i],
            quotes.low.clone().expect("Err reading low val")[i],
            quotes.close.clone().expect("Err reading close val")[i],
            quotes.volume.clone().expect("Err reading volume val")[i],
        ) {
            let quote = QuoteInstance {
                timestamp: *ts,
                open: open,
                high: high,
                low: low,
                close: close,
                volume: volume,
            };
            quote_instances.push(quote);
        } else {
            continue;
        }
    }

    return Ok(quote_instances);
}

async fn stream(mut ws: WebSocket, session_params: SessionParams) -> () {
    let start_time = std::time::Instant::now();
    let noise_dist = rand_distr::Normal::new(0.0, session_params.noise_level).unwrap();
    let mut rng = StdRng::seed_from_u64(rand::random());

    loop {
        let elapsed_ms = start_time.elapsed().as_millis() as u64;
        let minute_index = (elapsed_ms / 60_000) as usize;

        if minute_index >= session_params.market_data.len() {
            break;
        }

        let progress_in_min = (elapsed_ms % 60_000) as f64 / 60_000.0;
        let current_candle = &session_params.market_data[minute_index];

        let target_price =
            current_candle.open + (current_candle.close - current_candle.open) * progress_in_min;

        let noise = noise_dist.sample(&mut rng) as f64;

        let tick_price = (target_price + noise).clamp(current_candle.low, current_candle.high);

        if ws
            .send(Message::Text(tick_price.to_string()))
            .await
            .is_err()
        {
            // client disconnected
            return;
        }

        sleep(Duration::from_millis(
            session_params.update_interval_ms as u64,
        ))
        .await;
    }
}
