# ETF Tracker - Quick Reference

## Code Structure

### Main Components

1. **Data Structures** (`src/main.rs` lines 31-88)
   - `ChartResponse` - Top-level API response
   - `ChartMeta` - ETF metadata (symbol, price, currency)
   - `QuoteData` - Historical price data

2. **EtfTracker Implementation** (`src/main.rs` lines 90-356)
   - `new()` - Constructor
   - `fetch_historical_data()` - API calls to Yahoo Finance
   - `calculate_sma()` - Simple Moving Average calculation
   - `extract_prices()` - Data parsing and cleaning
   - `display_current_info()` - Formatted price display
   - `display_moving_averages()` - Calculate and display SMAs
   - `run()` - Main orchestration

3. **Main Function** (`src/main.rs` lines 358-391)
   - Sets up the tracker with VWCE.DE symbol
   - Executes the tracker

## Key Algorithms

### Simple Moving Average (SMA)

```rust
// Formula: SMA = (Sum of N recent prices) / N
let recent_prices = &prices[prices.len() - period..];
let sum: f64 = recent_prices.iter().sum();
let sma = sum / period as f64;
```

### Percentage Change

```rust
// Formula: ((Current - Previous) / Previous) * 100
let change_percent = ((current_price - sma) / sma) * 100.0;
```

## Yahoo Finance API

### Endpoint
```
https://query1.finance.yahoo.com/v8/finance/chart/{SYMBOL}
```

### Parameters
- `range`: Time period (1d, 5d, 1mo, 3mo, 1y, etc.)
- `interval`: Data granularity (1d, 1h, 1m, etc.)

### Example Request
```
https://query1.finance.yahoo.com/v8/finance/chart/VWCE.DE?range=1y&interval=1d
```

## Customization Examples

### 1. Change the Tracked ETF

```rust
// In main() function
let symbol = "SPY".to_string();  // S&P 500 ETF
// or
let symbol = "VWRL.L".to_string();  // Same ETF, London listing
```

### 2. Add More Moving Average Periods

```rust
// In display_moving_averages() function
let periods = vec![
    ("1 Day", 1),
    ("5 Days (1 Week)", 5),
    ("10 Days (2 Weeks)", 10),    // Add this
    ("22 Days (1 Month)", 22),
    ("66 Days (3 Months)", 66),
    ("126 Days (6 Months)", 126),  // Add this
    ("252 Days (1 Year)", 252),
];
```

### 3. Change Color Theme

```rust
// Example: Make current price blue instead of green
format!("{:.2}", current_price).bright_blue().bold()

// Available colors:
// black, red, green, yellow, blue, magenta, cyan, white
// bright_black, bright_red, bright_green, bright_yellow,
// bright_blue, bright_magenta, bright_cyan, bright_white
```

### 4. Add Previous Close to Output

Already included! The app shows:
- Current Price
- Previous Close
- Absolute Change
- Percentage Change

### 5. Export Data to JSON

Add this dependency to `Cargo.toml`:
```toml
serde_json = "1.0"
```

Add export function:
```rust
use std::fs::File;
use std::io::Write;

async fn export_to_json(&self, prices: &[f64]) -> Result<()> {
    let json = serde_json::json!({
        "symbol": self.symbol,
        "prices": prices,
        "timestamp": chrono::Utc::now().to_rfc3339()
    });
    
    let mut file = File::create("etf_data.json")?;
    file.write_all(serde_json::to_string_pretty(&json)?.as_bytes())?;
    Ok(())
}
```

## Trading Days Reference

| Period | Approximate Trading Days |
|--------|-------------------------|
| 1 Week | 5 days |
| 1 Month | 22 days |
| 3 Months | 66 days |
| 6 Months | 126 days |
| 1 Year | 252 days |
| 2 Years | 504 days |

*Note: Actual trading days vary by market holidays*

## Troubleshooting

### Issue: "400 Bad Request" Error
**Solution**: The symbol might not exist or might be delisted. Verify the symbol on finance.yahoo.com

### Issue: "Insufficient data" for long periods
**Solution**: The ETF might be newly listed. Reduce the period in `fetch_historical_data()`

### Issue: Network timeout
**Solution**: Check internet connection or increase timeout:
```rust
let client = reqwest::Client::builder()
    .timeout(std::time::Duration::from_secs(30))
    .build()?;
```

### Issue: Rate limiting
**Solution**: Add delays between requests:
```rust
tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
```

## Dependencies Explained

| Crate | Purpose | Version |
|-------|---------|---------|
| `tokio` | Async runtime | 1.35 |
| `reqwest` | HTTP client | 0.11 |
| `serde` | JSON parsing | 1.0 |
| `anyhow` | Error handling | 1.0 |
| `chrono` | Date/time | 0.4 |
| `colored` | Terminal colors | 2.1 |

## Build Commands

```bash
# Development build (fast compilation, slow runtime)
cargo build

# Release build (slow compilation, fast runtime)
cargo build --release

# Run in development mode
cargo run

# Run optimized version
cargo run --release

# Check for errors without building
cargo check

# Run with verbose output
cargo run -- --verbose  # (if you add CLI args)

# Clean build artifacts
cargo clean
```

## ISIN to Symbol Mapping

The ISIN IE00B1YZSC51 (Vanguard FTSE All-World) trades under multiple symbols:

| Exchange | Symbol | Currency |
|----------|--------|----------|
| Xetra (Frankfurt) | VWCE.DE | EUR |
| London | VWRL.L | GBP |
| Amsterdam | VWRL.AS | EUR |
| Milan | VWCE.MI | EUR |

This app uses `VWCE.DE` for EUR pricing.
