use std::{collections::HashMap, sync::{Arc, RwLock}};
use serde::Deserialize;

pub type SharedState = Arc<RwLock<AppState>>;

#[derive(Clone)]
pub struct SessionParams {
    pub stock_ticker: String,
    pub update_interval_ms: u32,
    pub artificial_delay_ms: u32,
    pub volatility: f32,
    pub noise_level: f32,
    // start_time: UtcDateTime,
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
    pub result: Vec<ChartResult>,
}

#[derive(Debug, Deserialize)]
pub struct ChartResult {
    pub timestamp: Vec<i64>,
    pub indicators: Indicators,
}

#[derive(Debug, Deserialize)]
pub struct Indicators {
    pub quote: Vec<Quote>,
}

#[derive(Debug, Deserialize)]
pub struct Quote {
    pub open: Vec<Option<f64>>,
    pub high: Vec<Option<f64>>,
    pub low: Vec<Option<f64>>,
    pub close: Vec<Option<f64>>,
    pub volume: Vec<Option<u64>>,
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