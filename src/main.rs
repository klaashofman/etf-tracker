//! # ETF Tracker Application
//!
//! This application fetches real-time and historical data for Exchange-Traded Funds (ETFs)
//! from the Yahoo Finance API. It displays current prices and calculates moving averages
//! over various time periods.
//!
//! ## Features
//! - Fetches current price and basic information for a specified ETF
//! - Calculates simple moving averages (SMA) over multiple time periods
//! - Displays data in a formatted, color-coded terminal output
//!
//! ## Supported Time Periods
//! - 1 Day
//! - 1 Week (5 trading days)
//! - 1 Month (approx. 22 trading days)
//! - 3 Months (approx. 66 trading days)
//! - 1 Year (approx. 252 trading days)
//!
//! ## Yahoo Finance API
//! The application uses Yahoo Finance's public API endpoints:
//! - Quote endpoint: For current price and basic info
//! - Chart endpoint: For historical price data
//!
//! Note: Yahoo Finance API is unofficial and subject to change.

use anyhow::{Context, Result};
use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Configuration structure for ETF data loaded from JSON
#[derive(Debug, Deserialize, Serialize)]
struct EtfConfig {
    etfs: Vec<EtfEntry>,
}

/// Individual ETF entry with ISIN and metadata
#[derive(Debug, Deserialize, Serialize, Clone)]
struct EtfEntry {
    isin: String,
    name: String,
    description: String,
}

/// Request structure for OpenFIGI API
#[derive(Debug, Serialize)]
struct FigiRequest {
    #[serde(rename = "idType")]
    id_type: String,
    #[serde(rename = "idValue")]
    id_value: String,
}

/// Response structure from OpenFIGI API
#[derive(Debug, Deserialize)]
struct FigiResponse {
    data: Option<Vec<FigiData>>,
}

/// Individual security data from OpenFIGI
#[derive(Debug, Deserialize)]
struct FigiData {
    ticker: Option<String>,
    #[serde(rename = "exchCode")]
    exch_code: Option<String>,
    name: Option<String>,
}

/// Response structure from Yahoo Finance Chart API
#[derive(Debug, Deserialize)]
struct ChartResponse {
    chart: ChartData,
}

/// Container for chart data from the API
#[derive(Debug, Deserialize)]
struct ChartData {
    result: Vec<ChartResult>,
}

/// Individual chart result containing timestamps and price indicators
#[derive(Debug, Deserialize)]
struct ChartResult {
    /// Metadata about the ETF/stock
    meta: ChartMeta,
    /// Price indicators (open, high, low, close, volume)
    indicators: Indicators,
}

/// Metadata about the financial instrument
#[derive(Debug, Deserialize)]
struct ChartMeta {
    /// Trading symbol (e.g., "VWCE.DE" for the ISIN IE00B1YZSC51)
    symbol: String,
    /// Current/regular market price
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: Option<f64>,
    /// Previous closing price
    #[serde(rename = "previousClose")]
    previous_close: Option<f64>,
    /// Currency of the prices (e.g., "EUR", "USD")
    currency: String,
}

/// Container for price indicators
#[derive(Debug, Deserialize)]
struct Indicators {
    /// Quote data including open, high, low, close, volume
    quote: Vec<QuoteData>,
}

/// Detailed quote data for each timestamp
#[derive(Debug, Deserialize)]
struct QuoteData {
    /// Closing prices for each timestamp
    close: Vec<Option<f64>>,
}

/// Configuration for fetching ETF data
struct EtfTracker {
    /// HTTP client for making API requests
    client: reqwest::Client,
    /// Trading symbol to track (Yahoo Finance format)
    symbol: String,
    /// ETF metadata
    etf_entry: Option<EtfEntry>,
}

impl EtfTracker {
    /// Creates a new ETF tracker instance
    ///
    /// # Arguments
    /// * `symbol` - The Yahoo Finance symbol (e.g., "VWCE.DE" for IE00B1YZSC51)
    /// * `etf_entry` - Optional ETF metadata
    ///
    /// # Returns
    /// A new `EtfTracker` instance with an initialized HTTP client
    fn new(symbol: String, etf_entry: Option<EtfEntry>) -> Self {
        Self {
            client: reqwest::Client::new(),
            symbol,
            etf_entry,
        }
    }

    /// Translates an ISIN to a trading symbol using OpenFIGI API
    ///
    /// # Arguments
    /// * `isin` - International Securities Identification Number
    ///
    /// # Returns
    /// * `Result<String>` - The trading symbol or an error
    ///
    /// # OpenFIGI API
    /// OpenFIGI is a free service provided by Bloomberg for security identification.
    /// The API maps various identifiers (ISIN, CUSIP, etc.) to trading symbols.
    /// No API key required for basic usage.
    async fn isin_to_symbol(client: &reqwest::Client, isin: &str) -> Result<String> {
        println!(
            "{} {}",
            "Looking up symbol for ISIN:".bright_cyan(),
            isin.bright_white()
        );

        let request_body = vec![FigiRequest {
            id_type: "ID_ISIN".to_string(),
            id_value: isin.to_string(),
        }];

        let response = client
            .post("https://api.openfigi.com/v3/mapping")
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await
            .context("Failed to send request to OpenFIGI API")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "OpenFIGI API returned error status: {}",
                response.status()
            );
        }

        let figi_responses: Vec<FigiResponse> = response
            .json()
            .await
            .context("Failed to parse OpenFIGI response")?;

        let figi_response = figi_responses
            .first()
            .context("No response from OpenFIGI")?;

        let data = figi_response
            .data
            .as_ref()
            .context("No data in OpenFIGI response")?;

        // Prefer exchanges in this order: XETRA (GER), LONDON, AMSTERDAM
        let preferred_exchanges = ["GER", "LN", "AS"];

        // First try to find a preferred exchange
        for exchange in &preferred_exchanges {
            if let Some(entry) = data.iter().find(|d| {
                d.exch_code
                    .as_ref()
                    .map(|code| code.contains(exchange))
                    .unwrap_or(false)
            }) {
                if let (Some(ticker), Some(exch)) = (&entry.ticker, &entry.exch_code) {
                    let symbol = format_symbol(ticker, exch);
                    println!(
                        "{} {} ({})",
                        "Found symbol:".bright_green(),
                        symbol.bright_white().bold(),
                        entry.name.as_deref().unwrap_or("Unknown").bright_white()
                    );
                    return Ok(symbol);
                }
            }
        }

        // Fall back to first available ticker
        if let Some(entry) = data.first() {
            if let (Some(ticker), Some(exch)) = (&entry.ticker, &entry.exch_code) {
                let symbol = format_symbol(ticker, exch);
                println!(
                    "{} {} ({})",
                    "Found symbol:".bright_green(),
                    symbol.bright_white().bold(),
                    entry.name.as_deref().unwrap_or("Unknown").bright_white()
                );
                return Ok(symbol);
            }
        }

        anyhow::bail!("No valid ticker found for ISIN: {}", isin)
    }

    /// Fetches historical price data from Yahoo Finance
    ///
    /// # Arguments
    /// * `period` - Time period to fetch (e.g., "1d", "1mo", "1y")
    /// * `interval` - Data point interval (e.g., "1d" for daily, "1h" for hourly)
    ///
    /// # Returns
    /// * `Result<ChartResponse>` - The parsed chart data or an error
    ///
    /// # Yahoo Finance API Parameters
    /// - `period`: Valid values include "1d", "5d", "1mo", "3mo", "6mo", "1y", "2y", "5y", "10y", "ytd", "max"
    /// - `interval`: Valid values include "1m", "2m", "5m", "15m", "30m", "60m", "90m", "1h", "1d", "5d", "1wk", "1mo", "3mo"
    async fn fetch_historical_data(&self, period: &str, interval: &str) -> Result<ChartResponse> {
        let url = format!(
            "https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}&interval={}",
            self.symbol, period, interval
        );

        let response = self
            .client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .await
            .context("Failed to send request to Yahoo Finance")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Yahoo Finance API returned error status: {}",
                response.status()
            );
        }

        let chart_response: ChartResponse = response
            .json()
            .await
            .context("Failed to parse Yahoo Finance response")?;

        Ok(chart_response)
    }

    /// Calculates the Simple Moving Average (SMA) from a list of prices
    ///
    /// # Arguments
    /// * `prices` - A vector of closing prices
    /// * `period` - Number of most recent prices to include in the average
    ///
    /// # Returns
    /// * `Option<f64>` - The calculated SMA, or None if insufficient data
    ///
    /// # Algorithm
    /// SMA = (Sum of closing prices over N periods) / N
    ///
    /// # Example
    /// If prices = [100, 102, 101, 103, 105] and period = 3:
    /// SMA = (101 + 103 + 105) / 3 = 103.0
    fn calculate_sma(&self, prices: &[f64], period: usize) -> Option<f64> {
        if prices.len() < period {
            return None;
        }

        // Take the most recent 'period' prices
        let recent_prices = &prices[prices.len() - period..];
        let sum: f64 = recent_prices.iter().sum();
        Some(sum / period as f64)
    }

    /// Extracts valid closing prices from the chart data
    ///
    /// # Arguments
    /// * `chart_response` - The response from Yahoo Finance API
    ///
    /// # Returns
    /// * `Result<Vec<f64>>` - A vector of valid closing prices
    ///
    /// # Data Cleaning
    /// This function filters out None values which can occur due to:
    /// - Market holidays
    /// - Trading halts
    /// - Data gaps in Yahoo Finance's database
    fn extract_prices(&self, chart_response: &ChartResponse) -> Result<Vec<f64>> {
        let result = chart_response
            .chart
            .result
            .first()
            .context("No chart result available")?;

        let quote_data = result
            .indicators
            .quote
            .first()
            .context("No quote data available")?;

        // Filter out None values and collect valid prices
        let prices: Vec<f64> = quote_data
            .close
            .iter()
            .filter_map(|&price| price)
            .collect();

        if prices.is_empty() {
            anyhow::bail!("No valid price data found");
        }

        Ok(prices)
    }

    /// Displays the current price and metadata for the ETF
    ///
    /// # Arguments
    /// * `chart_response` - The response from Yahoo Finance API
    ///
    /// # Output Format
    /// Prints colored, formatted information including:
    /// - Symbol
    /// - Current price
    /// - Previous close
    /// - Price change (absolute and percentage)
    /// - Currency
    async fn display_current_info(&self, chart_response: &ChartResponse) -> Result<()> {
        let result = chart_response
            .chart
            .result
            .first()
            .context("No chart result available")?;

        let meta = &result.meta;

        println!("\n{}", "=".repeat(60).bright_blue());
        println!(
            "{} {}",
            "ETF Tracker:".bright_yellow().bold(),
            meta.symbol.bright_white().bold()
        );
        
        if let Some(ref entry) = self.etf_entry {
            println!(
                "{} {}",
                "ISIN:".bright_cyan(),
                entry.isin.bright_white()
            );
            println!(
                "{} {}",
                "Name:".bright_cyan(),
                entry.name.bright_white()
            );
        }
        
        println!("{}", "=".repeat(60).bright_blue());

        if let Some(current_price) = meta.regular_market_price {
            println!(
                "\n{} {} {}",
                "Current Price:".bright_cyan(),
                format!("{:.2}", current_price).bright_green().bold(),
                meta.currency.bright_white()
            );

            if let Some(prev_close) = meta.previous_close {
                let change = current_price - prev_close;
                let change_percent = (change / prev_close) * 100.0;

                let (change_str, percent_str) = if change >= 0.0 {
                    (
                        format!("+{:.2}", change).bright_green(),
                        format!("+{:.2}%", change_percent).bright_green(),
                    )
                } else {
                    (
                        format!("{:.2}", change).bright_red(),
                        format!("{:.2}%", change_percent).bright_red(),
                    )
                };

                println!(
                    "{} {} {}",
                    "Previous Close:".bright_cyan(),
                    format!("{:.2}", prev_close).bright_white(),
                    meta.currency.bright_white()
                );
                println!(
                    "{} {} {} ({})",
                    "Change:".bright_cyan(),
                    change_str,
                    meta.currency.bright_white(),
                    percent_str
                );
            }
        }

        Ok(())
    }

    /// Calculates and displays moving averages for multiple time periods
    ///
    /// # Time Periods Analyzed
    /// - 1 Day (most recent closing price)
    /// - 5 Days (1 week of trading)
    /// - 22 Days (approximately 1 month)
    /// - 66 Days (approximately 3 months)
    /// - 252 Days (approximately 1 year)
    ///
    /// # Algorithm
    /// For each period, calculates the Simple Moving Average (SMA) using
    /// the most recent N trading days.
    ///
    /// # Output Format
    /// Displays each SMA with:
    /// - Period description
    /// - Average price
    /// - Percentage difference from current price
    async fn display_moving_averages(&self) -> Result<()> {
        println!("\n{}", "Moving Averages".bright_yellow().bold());
        println!("{}", "-".repeat(60).bright_blue());

        // Fetch data for different periods
        // Using 1y period to have enough data for all calculations
        let chart_response = self.fetch_historical_data("1y", "1d").await?;
        let prices = self.extract_prices(&chart_response)?;

        if prices.is_empty() {
            anyhow::bail!("No price data available for moving averages");
        }

        let current_price = prices.last().copied().unwrap_or(0.0);

        // Define the periods for moving averages
        // (display name, number of trading days)
        let periods = vec![
            ("1 Day", 1),
            ("5 Days (1 Week)", 5),
            ("22 Days (1 Month)", 22),
            ("66 Days (3 Months)", 66),
            ("252 Days (1 Year)", 252),
        ];

        for (label, period) in periods {
            if let Some(sma) = self.calculate_sma(&prices, period) {
                let diff_percent = ((current_price - sma) / sma) * 100.0;

                let diff_str = if diff_percent >= 0.0 {
                    format!("(+{:.2}%)", diff_percent).bright_green()
                } else {
                    format!("({:.2}%)", diff_percent).bright_red()
                };

                println!(
                    "{:25} {} {}",
                    format!("{}:", label).bright_cyan(),
                    format!("{:.2}", sma).bright_white(),
                    diff_str
                );
            } else {
                println!(
                    "{:25} {}",
                    format!("{}:", label).bright_cyan(),
                    "Insufficient data".bright_black()
                );
            }
        }

        Ok(())
    }

    /// Main execution function that orchestrates data fetching and display
    ///
    /// # Execution Flow
    /// 1. Fetches recent historical data (5 days)
    /// 2. Displays current price and basic information
    /// 3. Calculates and displays moving averages
    ///
    /// # Error Handling
    /// Returns detailed error messages if:
    /// - Network request fails
    /// - Yahoo Finance API returns an error
    /// - Response parsing fails
    /// - Insufficient data for calculations
    async fn run(&self) -> Result<()> {
        // Fetch recent data to get current price
        let current_data = self
            .fetch_historical_data("5d", "1d")
            .await
            .context("Failed to fetch current ETF data")?;

        // Display current information
        self.display_current_info(&current_data)
            .await
            .context("Failed to display current information")?;

        // Display moving averages
        self.display_moving_averages()
            .await
            .context("Failed to calculate moving averages")?;

        println!("\n{}", "=".repeat(60).bright_blue());
        println!();

        Ok(())
    }
}

/// Formats a ticker symbol with exchange suffix for Yahoo Finance
///
/// # Arguments
/// * `ticker` - The base ticker symbol
/// * `exch_code` - The exchange code from OpenFIGI
///
/// # Returns
/// Formatted symbol for Yahoo Finance (e.g., "VWCE.DE", "VWRL.L")
fn format_symbol(ticker: &str, exch_code: &str) -> String {
    // Map exchange codes to Yahoo Finance suffixes
    let suffix = if exch_code.contains("GER") || exch_code.contains("XETRA") {
        ".DE" // German exchanges
    } else if exch_code.contains("LN") || exch_code.contains("LONDON") {
        ".L" // London Stock Exchange
    } else if exch_code.contains("AS") || exch_code.contains("AMSTERDAM") {
        ".AS" // Euronext Amsterdam
    } else if exch_code.contains("US") || exch_code.contains("NYSE") || exch_code.contains("NASDAQ") {
        "" // US exchanges don't need suffix
    } else {
        "" // Default: no suffix
    };

    format!("{}{}", ticker, suffix)
}

/// Loads ETF configuration from JSON file
///
/// # Arguments
/// * `path` - Path to the JSON configuration file
///
/// # Returns
/// * `Result<EtfConfig>` - Parsed configuration or an error
fn load_etf_config<P: AsRef<Path>>(path: P) -> Result<EtfConfig> {
    let content = fs::read_to_string(path)
        .context("Failed to read ETF configuration file")?;
    
    let config: EtfConfig = serde_json::from_str(&content)
        .context("Failed to parse ETF configuration JSON")?;
    
    Ok(config)
}

/// Application entry point
///
/// # ISIN to Symbol Mapping
/// The application automatically translates ISINs to trading symbols using
/// the OpenFIGI API. ISINs are loaded from a JSON configuration file.
///
/// # Configuration File
/// The application expects an "isins.json" file in the working directory
/// with the following structure:
/// ```json
/// {
///   "etfs": [
///     {
///       "isin": "IE00B1YZSC51",
///       "name": "Vanguard FTSE All-World UCITS ETF",
///       "description": "Global equity ETF"
///     }
///   ]
/// }
/// ```
///
/// # Error Handling
/// All errors are propagated up and displayed with context information
/// to help diagnose issues with network connectivity or API changes.
#[tokio::main]
async fn main() -> Result<()> {
    println!("\n{}", "ETF Tracker - Yahoo Finance API".bright_magenta().bold());
    println!("{}", "With Automatic ISIN to Symbol Translation".bright_magenta());

    // Load ETF configuration from JSON file
    let config = load_etf_config("isins.json")
        .context("Failed to load ISIN configuration. Make sure isins.json exists.")?;

    if config.etfs.is_empty() {
        anyhow::bail!("No ETFs found in configuration file");
    }

    println!(
        "\n{} {} ETFs from configuration file",
        "Loaded".bright_green(),
        config.etfs.len().to_string().bright_white().bold()
    );

    // Create HTTP client for ISIN lookup
    let client = reqwest::Client::new();

    // Track all ETFs
    for (index, etf) in config.etfs.iter().enumerate() {
        println!(
            "\n{} [{}/{}]",
            "=".repeat(60).bright_blue(),
            (index + 1).to_string().bright_white().bold(),
            config.etfs.len().to_string().bright_white().bold()
        );

        // Translate ISIN to symbol
        let symbol = match EtfTracker::isin_to_symbol(&client, &etf.isin).await {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "{} Failed to lookup symbol for ISIN {}: {:?}",
                    "Warning:".bright_yellow().bold(),
                    etf.isin.bright_white(),
                    e
                );
                println!("{} Skipping...\n", "→".bright_yellow());
                continue;
            }
        };

        // Create tracker with the resolved symbol
        let tracker = EtfTracker::new(symbol, Some(etf.clone()));

        // Run the tracker and handle any errors
        if let Err(e) = tracker.run().await {
            eprintln!(
                "{} Failed to fetch data for {}: {:?}",
                "Warning:".bright_yellow().bold(),
                etf.name.bright_white(),
                e
            );
            println!("{} Continuing with next ETF...\n", "→".bright_yellow());
        }
    }

    println!("\n{}", "All ETFs processed!".bright_green().bold());

    Ok(())
}
