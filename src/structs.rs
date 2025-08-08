use std::{collections::HashMap, sync::{Arc, RwLock}};
use serde::Deserialize;
use serde_json::Value;

pub type SharedState = Arc<RwLock<AppState>>;

#[derive(Clone)]
pub struct SessionParams {
    pub stock_ticker: String,
    pub update_interval_ms: u32,
    pub artificial_delay_ms: u32,
    pub volatility: f32,
    pub noise_level: f32,
    pub session_length_min: u64,
    pub session_id: String,
    pub market_data: Vec<QuoteInstance>
}

pub struct AppState {
    pub request_values: HashMap<String, SessionParams>
}

#[derive(Debug, Deserialize)]
pub struct YahooChart {
    pub chart: Chart,
}

#[derive(Debug, Deserialize)]
pub struct Chart {
    pub result: Option<Vec<ChartResult>>,
    #[serde(default)]
    pub error: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct ChartResult {
    #[serde(default)]
    pub meta: Option<Value>,           // Ignored fields are kept as JSON Value
    #[serde(default)]
    pub timestamp: Option<Vec<i64>>,
    #[serde(default)]
    pub indicators: Option<Indicators>,
}

#[derive(Debug, Deserialize)]
pub struct Indicators {
    #[serde(default)]
    pub quote: Option<Vec<Quote>>,
    #[serde(default)]
    pub adjclose: Option<Vec<AdjClose>>,
}

#[derive(Debug, Deserialize)]
pub struct AdjClose {
    #[serde(default)]
    pub adjclose: Option<Vec<Option<f64>>>,
}

#[derive(Debug, Deserialize)]
pub struct Quote {
    #[serde(default)]
    pub open: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub high: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub low: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub close: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub volume: Option<Vec<Option<u64>>>,
}

#[derive(Clone)]
pub struct QuoteInstance {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64, 
    pub close: f64,
    pub volume: u64,
}