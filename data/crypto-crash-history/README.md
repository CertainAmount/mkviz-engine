# [Bitcoin Crash History Since 2014, and How Long Each Crash Lasted](https://mkviz.com/crypto-crash-history/)

## Research note

**Question.** How does bitcoin's fall since its October 2025 record compare with every crash since 2014: how deep each went, how long it took to hit bottom and to get back to a record, and which falls had an exchange failure inside them?

**Short answer.** On Dec. 3, 2026 bitcoin closed at $52,950, 58% below its $124,720 record of Oct. 5, 2025. It is the fiveth fall of 50% or more since December 2014 and, 424 days after the record, still setting new lows: no earlier 50% fall took this long to reach its bottom (the longest, 2021-22, took 378 days). The four finished ones bottomed 53% to 84% below the record and took 189 to 1,080 days to reach a new record.

### Definitions
- Fall (crash): from a record daily close to the lowest close before the next record, counted when it reaches 20% or more (engine `drawdowns --threshold 0.2`); a bear market here is a fall of 50% or more. Days are calendar days.
- Price: Coinbase bitcoin-dollar close on FRED (CBBTCUSD), the only official-source daily series we use; it starts on Dec. 1, 2014, so the 2013-15 fall is counted only from the December 2014 high, and the 2011 crash is not covered.
- Exchange failure inside a fall: a hack or collapse at a large exchange (from the [binance-hack research note](binance-hack.md)) dated between a fall's record and its low.
- Other measures: many charts use other exchanges' prices or intraday highs and lows, so their depths differ by a few points (the 2018 low is often given as about 84% on daily closes and a little more on intraday prices). Ethereum and other coins fell further in each crash; this page measures bitcoin only.
- Re-scan: all 4,351 daily closes from Dec. 1, 2014 to Dec. 3, 2026 were scanned; 17 falls of 20% or more, five of 50% or more; none dropped.

### Data
- Coinbase via FRED, CBBTCUSD, to Dec. 3, 2026.
- Exchange failures and dates: see the binance-hack research note (Bitfinex Aug. 2, 2016; Coincheck Jan. 26, 2018; Binance May 7, 2019; FTX November 2022; Bybit Feb. 21, 2025; Binance Oct. 29, 2026).

### Method

```
./engine/target/release/mkviz-engine drawdowns data/macro/fred_CBBTCUSD.csv --threshold 0.2
./engine/target/release/mkviz-engine drawdowns data/macro/fred_CBBTCUSD.csv --threshold 0.5
./engine/target/release/mkviz-engine figure underwater data/macro/fred_CBBTCUSD.csv --lines 0.5 --out bitcoin-underwater.svg
./engine/target/release/mkviz-engine figure paths data/macro/fred_CBBTCUSD.csv --dates 2017-12-16,2021-11-08,2025-10-05 --days 1100 --out bitcoin-bear-paths.svg
```

### Results

| Fall of 50% or more | Depth | Days to the low | Days back to a record |
|---|---|---|---|
| Dec. 2014 | 68% | 39 | 332 |
| Dec. 2017 | 84% | 364 | 1,080 |
| April 2021 | 53% | 98 | 189 |
| Nov. 2021 | 77% | 378 | 847 |
| Oct. 2025 | 58% so far | 424 so far | not yet |

All 17 falls of 20% or more: median depth 29% for the finished ones, median 86 days back to a record.

Exchange failures fell inside five of the 17 falls: Bitfinex (the June 2016 fall's low came the day of the hack), Coincheck (Dec. 2017 fall), FTX (Nov. 2021 fall; bitcoin's low came Nov. 21, 2022, two weeks after FTX froze withdrawals), Bybit (Jan. 2025 fall) and Binance (the current fall). The Binance hack of May 2019 came during a rise.

### Limits
- One coin, one exchange's prices, from December 2014; earlier crashes (2011, most of 2014) are not measured.
- Five bear markets is a small sample; the days are history, not a schedule.
- Exchange failures inside a fall show timing, not cause.

### Cite as
MKViz, "Bitcoin crash history: every 20% fall since 2014, depth, days to the low and back to a record," research note, Dec. 4, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## bitcoin-underwater

Data: [bitcoin-underwater.csv](bitcoin-underwater.csv) · settings: [bitcoin-underwater.json](bitcoin-underwater.json)

![bitcoin-underwater](bitcoin-underwater.svg)

```
./engine/target/release/mkviz-engine figure underwater data/series/fred_CBBTCUSD.csv --lines 0.5 --title 'Bitcoin below its record high, daily since 2014' --out bitcoin-underwater.svg
```

## bitcoin-bear-paths

Data: [bitcoin-bear-paths.csv](bitcoin-bear-paths.csv) · settings: [bitcoin-bear-paths.json](bitcoin-bear-paths.json)

![bitcoin-bear-paths](bitcoin-bear-paths.svg)

```
./engine/target/release/mkviz-engine figure paths data/series/fred_CBBTCUSD.csv --dates 2017-12-16,2021-11-08,2025-10-05 --days 1100 --labels 2017-18,2021-22,2025-26 --title 'Bitcoin after its last three record highs' --out bitcoin-bear-paths.svg
```
