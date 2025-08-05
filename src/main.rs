mod structs;

use std::{collections::HashMap, env, sync::{Arc, RwLock}};
use axum::http::StatusCode;
#[allow(unused_imports)]
use axum::{
    routing::any,
    extract::{Query, Json, State},
    extract::ws::{WebSocketUpgrade, WebSocket},
    response::{IntoResponse, Response},
    Router,
};

#[allow(unused_imports)]
use serde_json::{Value, json};
use uuid::Uuid;
#[allow(unused_imports)]
use std::net::SocketAddr;

use crate::structs::*;

#[tokio::main]
async fn main() {
    // Grab port specified in env, default to 9001
    let port = env::var("PORT").unwrap_or_else(|_| "9001".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let shared_state: SharedState = Arc::new(RwLock::new(AppState { request_values: HashMap::new() }));

    // Build the router
    let app = Router::new()
        .route("/prepare", any(prepare))
        .route("/stream", any(ws_handler))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Server listening on {}", &addr);
    axum::serve(listener, app).await.expect("Axum server failed");
}

async fn ws_handler(ws: WebSocketUpgrade, 
                Query(params): Query<HashMap<String, String>>,
                State(state): State<SharedState>) -> Response {
                    
    if let Some(session_params) = state.read().unwrap().request_values.get(&params["key"]) {
        let session_params = session_params.clone();
        ws.on_upgrade(move |ws| stream(ws, session_params))
    } else {
        return (StatusCode::BAD_REQUEST, "Invalid key provided").into_response()
    }
}

async fn prepare(Query(params): Query<HashMap<String, String>>, 
                 State(state): State<SharedState>) -> Result<String, (StatusCode, String)> {
    println!("Recived Params: {:?}", params);

    let id = Uuid::new_v4();
    
    let data_points =  match get_market_data(params["symbol"].clone(), "1d".to_string(), "1m".to_string()).await {
        Ok(v) => v,
        Err(_) => return Err((StatusCode::INTERNAL_SERVER_ERROR, "Error Retriving market data".into()))
    };

    let session_params = SessionParams {
        stock_ticker: params["symbol"].clone(),
        update_interval_ms: params["update_interval"].parse::<u32>().map_err(|_| (StatusCode::BAD_REQUEST, "Invalid update_interval".into()))?,
        artificial_delay_ms: params["delay"].parse::<u32>().map_err(|_| (StatusCode::BAD_REQUEST, "Invalid delay".into()))?,
        volatility: params["volatility"].parse::<f32>().map_err(|_| (StatusCode::BAD_REQUEST, "Invalid volatility".into()))?,
        noise_level: params["noise"].parse::<f32>().map_err(|_| (StatusCode::BAD_REQUEST, "Invalid noise".into()))?,
        session_length_min: params["length"].parse::<u64>().map_err(|_| (StatusCode::BAD_REQUEST, "Invalid noise".into()))?,
        // start_time: time, | Consider if we want to support this
        session_id: id.to_string(),
        market_data: data_points
    };

    state.write().unwrap().request_values.insert(id.to_string(), session_params);
    Ok(id.to_string())
}

async fn get_market_data(symbol: String, range: String, interval: String) -> Result<Vec<QuoteInstance>, reqwest::Error> {
    
    let url = format!("https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?range={range}&interval={interval}");

    let resp: YahooChart = reqwest::get(url)
        .await?
        .json()
        .await?;

    let mut quote_instances: Vec<QuoteInstance> = vec!();

    for (i, ts) in resp.chart.result[0].timestamp.iter().enumerate() {
        let data_point = &resp.chart.result[0].indicators.quote[0];

        if let (Some(open), Some(high), Some(low), Some(close), Some(volume)) = (
            data_point.open[i],
            data_point.high[i],
            data_point.low[i],
            data_point.close[i],
            data_point.volume[i]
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


async fn stream(ws: WebSocket, session_params: SessionParams) -> () {
    todo!();
}

