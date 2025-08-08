# MockEx Engine

A real-time market data simulation engine built in Rust that streams realistic stock price movements over WebSocket connections. Perfect for testing trading applications, backtesting strategies, or educational purposes without using live market data.

## Features

- 🚀 **Real-time WebSocket streaming** of simulated market data
- 📈 **Yahoo Finance integration** for historical data as baseline
- 🎛️ **Configurable parameters** for volatility, noise, and update intervals
- 🔄 **Realistic price movements** based on historical candle data
- 🐳 **Docker support** for easy deployment
- ⚡ **High performance** async Rust implementation

## How It Works

1. **Prepare Phase**: Fetch historical market data from Yahoo Finance and configure simulation parameters
2. **Stream Phase**: Generate realistic tick-by-tick price movements based on the historical data with configurable noise and volatility
3. **Real-time Delivery**: Stream price updates via WebSocket at specified intervals

The engine interpolates between OHLC (Open, High, Low, Close) candle data to create smooth price movements, adding configurable noise to simulate real market conditions.

## Quick Start

### Prerequisites

- Rust 1.88+ (or Docker)
- Internet connection (for fetching Yahoo Finance data)

### Running Locally

1. **Clone the repository**

   ```bash
   git clone https://github.com/nKumar2015/mockex-engine.git
   cd mockex-engine
   ```

2. **Build and run**

   ```bash
   cargo run
   ```

3. **Server starts on** `http://localhost:9001`

### Using Docker

#### Development Mode (with live reload)

```bash
make dev
# or
docker compose --profile dev up --build
```

#### Production Mode (optimized binary)

```bash
make prod
# or  
docker compose --profile prod up --build
```

### Using the Makefile

The project includes a convenient Makefile for common operations:

```bash
make help          # Show all available commands
make dev           # Run in development mode
make prod          # Run in production mode  
make test          # Run unit tests
make clean         # Clean containers and volumes
make logs          # View container logs
```

## API Reference

### Endpoints

#### `GET /prepare`

Prepares a market simulation session with historical data.

**Query Parameters:**
- `symbol` (required): Stock ticker symbol (e.g., "AAPL", "MSFT") 
- `update_interval` (required): Milliseconds between price updates (e.g., "100")
- `delay` (required): Artificial delay in milliseconds (typically "0")
- `volatility` (required): Volatility multiplier as float (e.g., "1.0")
- `noise` (required): Noise level as float (e.g., "0.5") 
- `length` (required): Session length in minutes (e.g., "60")

**Response:** Session UUID string for WebSocket connection

**Error Responses:**
- `400 Bad Request`: Invalid parameter values or missing required parameters
- `500 Internal Server Error`: Failed to fetch market data from Yahoo Finance

#### `GET /stream`

WebSocket endpoint for real-time price streaming.

**Query Parameters:**
- `key` (required): Session UUID from `/prepare` response

**WebSocket Messages:** Real-time price updates as text (e.g., "142.85")

**Error Responses:**
- `400 Bad Request`: Invalid or expired session key

### 1. Prepare a Session

First, prepare a simulation session by calling the `/prepare` endpoint:

```bash
curl "http://localhost:9001/prepare?symbol=AAPL&update_interval=100&delay=0&volatility=1.0&noise=0.5&length=60"
```

**Parameters:**

- `symbol`: Stock symbol (e.g., AAPL, MSFT, GOOGL)
- `update_interval`: Milliseconds between price updates (e.g., 100 = 10 updates/second)
- `delay`: Artificial delay in milliseconds (usually 0)
- `volatility`: Volatility multiplier (1.0 = normal, >1.0 = more volatile)
- `noise`: Random noise level added to prices (0.0-1.0 recommended)
- `length`: Session length in minutes

**Response:**

```json
"550e8400-e29b-41d4-a716-446655440000"
```

The UUID key for your session.

### 2. Connect to WebSocket Stream

Use the session key to connect to the streaming endpoint:

```websocket
ws://localhost:9001/stream?key=550e8400-e29b-41d4-a716-446655440000
```

**Price Updates:**

You'll receive real-time price updates as text messages:

```text
142.85
142.87
142.83
142.91
...
```

## Example Usage

### JavaScript Client

```javascript
// Prepare session
const response = await fetch(
  'http://localhost:9001/prepare?symbol=AAPL&update_interval=100&delay=0&volatility=1.0&noise=0.5&length=60'
);
const sessionKey = await response.text();

// Connect to WebSocket
const ws = new WebSocket(`ws://localhost:9001/stream?key=${sessionKey}`);

ws.onmessage = (event) => {
  const price = parseFloat(event.data);
  console.log(`Current price: $${price.toFixed(2)}`);
  // Update your UI, charts, trading logic, etc.
};

ws.onclose = () => {
  console.log('Session ended');
};
```

### Python Client

```python
import asyncio
import websockets
import requests

# Prepare session
response = requests.get(
    'http://localhost:9001/prepare',
    params={
        'symbol': 'AAPL',
        'update_interval': '100',
        'delay': '0',
        'volatility': '1.0',
        'noise': '0.5',
        'length': '60'
    }
)
session_key = response.text

# Connect to WebSocket
async def stream_prices():
    uri = f"ws://localhost:9001/stream?key={session_key}"
    async with websockets.connect(uri) as websocket:
        async for message in websocket:
            price = float(message)
            print(f"Current price: ${price:.2f}")

asyncio.run(stream_prices())
```

## Configuration

### Environment Variables

- `PORT`: Server port (default: 9001)
- `RUST_LOG`: Log level (info, debug, warn, error)

Example:

```bash
PORT=8080 RUST_LOG=debug cargo run
```

## Troubleshooting

### Common Issues

**"Error Retrieving market data"**
- Check internet connection
- Verify the stock symbol exists (try with major symbols like AAPL, MSFT)
- Yahoo Finance API might be temporarily unavailable

**WebSocket connection fails**
- Ensure you're using the correct session key from `/prepare`
- Check that the session hasn't expired or completed
- Verify WebSocket URL format: `ws://localhost:9001/stream?key=YOUR_KEY`

**High CPU usage**
- Reduce `update_interval` (increase the number, e.g., 500ms instead of 50ms)
- Lower session length for testing

**Docker build fails**
- Ensure Docker has sufficient memory (recommended: 4GB+)
- Try cleaning Docker cache: `docker system prune -a`

## Build from Source

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Check code formatting
cargo fmt --check

# Lint code
cargo clippy
```

## Docker Development

The project includes multi-stage Docker builds:

- **Development**: Includes cargo-watch for live reloading
- **Production**: Optimized binary with minimal runtime

```bash
# Development with live reload
docker-compose --profile dev up

# Production deployment
docker-compose --profile prod up -d
```

## Architecture

- **Axum**: Modern async web framework for HTTP and WebSocket
- **Tokio**: Async runtime for concurrent connections  
- **Reqwest**: HTTP client for Yahoo Finance API
- **Serde**: JSON serialization/deserialization
- **Rand**: Random number generation for noise simulation

### Project Structure

```text
mockex-engine/
├── src/
│   ├── main.rs          # Main server and API endpoints
│   └── structs.rs       # Data structures and Yahoo Finance API models
├── Cargo.toml           # Rust dependencies
├── Dockerfile           # Multi-stage Docker build
├── docker-compose.yml   # Development and production profiles
├── Makefile            # Convenient build and run commands
└── README.md
```

### Data Flow

1. **Yahoo Finance API**: Real historical OHLC data (1-minute intervals, 1-day range)
2. **Price Interpolation**: Smooth transitions between candle open/close prices
3. **Noise Generation**: Configurable random fluctuations using normal distribution
4. **WebSocket Streaming**: Real-time delivery at specified intervals

### Session Management

- Sessions are stored in memory with UUID keys
- Each session contains historical data and configuration parameters
- Sessions automatically end when historical data is exhausted
- Multiple concurrent sessions supported

## Use Cases

- **Trading Bot Testing**: Test your trading algorithms with realistic market data
- **Educational Tools**: Teach trading concepts with controllable market conditions
- **Strategy Backtesting**: Validate strategies against simulated real-time feeds
- **UI Development**: Build trading interfaces without live market data dependencies
- **Load Testing**: Test your trading infrastructure with high-frequency data

## Limitations

- Historical data limited to Yahoo Finance availability
- Maximum session length of 24 hours (based on 1-minute candles)
- Price movements are interpolated, not actual tick data
- No support for level 2/order book data

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Disclaimer

This software is for educational and testing purposes only. It simulates market data and should not be used for actual trading decisions. Past performance does not indicate future results.
