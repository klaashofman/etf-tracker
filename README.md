# ETF Tracker

A Rust-based command-line application that fetches real-time and historical data for Exchange-Traded Funds (ETFs) from Yahoo Finance. The application automatically translates ISINs to trading symbols and displays current prices, calculates moving averages, and provides insights into ETF performance.

## Features

- **Automatic ISIN to Symbol Translation**: Uses OpenFIGI API to automatically convert ISINs to trading symbols
- **JSON Configuration**: Load multiple ETFs from a configuration file
- **Real-Time Price Data**: Fetches current market prices for specified ETFs
- **Moving Averages**: Calculates Simple Moving Averages (SMA) over multiple time periods:
  - 1 Day
  - 1 Week (5 trading days)
  - 1 Month (approx. 22 trading days)
  - 3 Months (approx. 66 trading days)
  - 1 Year (approx. 252 trading days)
- **Color-Coded Output**: Uses colored terminal output for better readability
- **Price Change Indicators**: Shows absolute and percentage changes from previous close
- **Batch Processing**: Track multiple ETFs in a single run

## Prerequisites

- Rust 1.70 or later
- Internet connection (for API access)

## Installation

1. Clone the repository
2. Build the project:
```bash
cargo build --release
```

## Configuration

Create an `isins.json` file in the project root with your ETFs:

```json
{
  "etfs": [
    {
      "isin": "IE00B1YZSC51",
      "name": "Vanguard FTSE All-World UCITS ETF",
      "description": "Global equity ETF tracking developed and emerging markets"
    },
    {
      "isin": "IE00B4L5Y983",
      "name": "iShares Core MSCI World UCITS ETF",
      "description": "Global equity ETF tracking developed markets"
    },
    {
      "isin": "IE00B3RBWM25",
      "name": "Vanguard FTSE Developed World UCITS ETF",
      "description": "Developed markets equity ETF"
    }
  ]
}
```

### Configuration Fields

- `isin`: International Securities Identification Number (required)
- `name`: Display name for the ETF (required)
- `description`: Brief description of the ETF (required)

## Usage

Run the application:
```bash
cargo run
```

The application will:
1. Load all ETFs from `isins.json`
2. For each ISIN, automatically look up the trading symbol using OpenFIGI API
3. Fetch current prices and historical data from Yahoo Finance
4. Display formatted results with moving averages

## ISIN to Symbol Translation

The application uses the free **OpenFIGI API** (provided by Bloomberg) to translate ISINs to trading symbols. The API maps various security identifiers to trading symbols across global exchanges.

### Exchange Preference

When multiple listings are available, the application prefers exchanges in this order:
1. **XETRA** (German exchange) - Suffix: `.DE`
2. **London Stock Exchange** - Suffix: `.L`
3. **Euronext Amsterdam** - Suffix: `.AS`
4. **US Exchanges** (NYSE, NASDAQ) - No suffix

This preference can be customized in the `isin_to_symbol` function in [src/main.rs](src/main.rs).

## APIs Used

### OpenFIGI API
- **Purpose**: ISIN to trading symbol translation
- **Endpoint**: `https://api.openfigi.com/v3/mapping`
- **Authentication**: None required for basic usage
- **Documentation**: [OpenFIGI API Docs](https://www.openfigi.com/api)

### Yahoo Finance API
- **Purpose**: Real-time and historical price data
- **Endpoints**:
  - Chart API: Historical price data
  - Quote API: Current price information
- **Note**: Unofficial API, subject to change

## Example Output

```
ETF Tracker - Yahoo Finance API
With Automatic ISIN to Symbol Translation

Loaded 3 ETFs from configuration file

============================================================ [1/3]
Looking up symbol for ISIN: IE00B1YZSC51
Found symbol: VWCE.DE (Vanguard FTSE All-World UCITS ETF)

============================================================
ETF Tracker: VWCE.DE
ISIN: IE00B1YZSC51
Name: Vanguard FTSE All-World UCITS ETF
============================================================

Current Price: 108.50 EUR
Previous Close: 107.80 EUR
Change: +0.70 EUR (+0.65%)

Moving Averages
------------------------------------------------------------
1 Day:                    108.50 (+0.00%)
5 Days (1 Week):          107.80 (+0.65%)
22 Days (1 Month):        105.20 (+3.14%)
66 Days (3 Months):       103.50 (+4.83%)
252 Days (1 Year):        98.75 (+9.87%)
```

## Dependencies

- `tokio`: Async runtime
- `reqwest`: HTTP client
- `serde` & `serde_json`: JSON serialization/deserialization
- `anyhow`: Error handling
- `chrono`: Date and time handling
- `colored`: Terminal color output

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Troubleshooting

### "Failed to load ISIN configuration"
- Ensure `isins.json` exists in the same directory as the executable
- Verify the JSON syntax is valid

### "Failed to lookup symbol for ISIN"
- Check your internet connection
- The ISIN might not be recognized by OpenFIGI
- Some securities might not have public trading symbols

### "Yahoo Finance API returned error"
- The symbol might be incorrect or delisted
- Yahoo Finance API might be temporarily unavailable
- Try again after a few minutes

## Future Enhancements

- Support for custom exchange preferences per ISIN
- Caching of ISIN-to-symbol mappings
- Export data to CSV/JSON
- Technical indicators (RSI, MACD, etc.)
- Portfolio tracking with multiple positions
- Historical performance comparison
