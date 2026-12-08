# [10-Year Treasury Yield History: Where 5% Ranks, What's Inside It](https://mkviz.com/10-year-treasury-yield-history/)

## Research note

**Question.** Where does today's 10-year Treasury yield sit in its history since 1962, and what pushed it back to 5% in 2026: expected inflation, or something else?

**Short answer.** At 5.01% (Dec. 4, 2026) the 10-year is in the middle of its 64-year history (at or below this level on 46% of business days since 1962) but near the top of the last two decades (91% since 2000, 99% since 2008). Over the past year it rose 0.90 points. The real yield on 10-year inflation-protected Treasuries rose 1.05 points, to 2.90%, while breakeven inflation (the market's implied inflation rate) fell 0.15 points, to 2.11%. The real yield is higher than on any day before the 2008 crisis since the series began in 2003; only the October-November 2008 panic and 11 days in fall 2026 (2.91-2.95) were higher. The last two times the 10-year sat near 5% (June 2006, October 2023), expected inflation made up about half of it; now it is about two-fifths. On the NY Fed's term-premium model, about 0.36 of the 0.90 rise is extra pay for holding a 10-year bond (term premium) and about 0.54 is higher expected short-term rates.

### Definitions
- 10-year yield: market yield on 10-year Treasury securities at constant maturity, daily (Federal Reserve H.15, FRED DGS10), since Jan. 2, 1962.
- Real yield: 10-year Treasury Inflation-Protected Securities yield at constant maturity (DFII10), since Jan. 2, 2003.
- Breakeven inflation: 10-year yield minus the real yield (FRED T10YIE, published as its own series). It mixes expected inflation with an inflation-risk premium and a TIPS liquidity premium, so it is a market reading, not a survey. In the layers figure, "Expected inflation and other" is DGS10 minus DFII10 on the same day, which can differ from T10YIE by a hundredth.
- Term premium: Adrian-Crump-Moench (NY Fed) model estimate for a 10-year zero-coupon bond (THREEFYTP10), since 1990. Nominal yield = average expected short-term rate over 10 years + term premium; "the rest" of the yearly change is our subtraction (0.90 - 0.36). The model is an estimate and is revised.
- Position: share of business days at or below today's value (engine `position`), with `--from` for the 2000 and 2008 windows.
- Re-scan: every day with a 10-year close at or above 5% after 2007 was listed: the first is Sept. 15, 2026; there are 36 such days, all in 2026. The 2023 high (4.98%, Oct. 19) never closed at 5%.

### Data
FRED: DGS10, DFII10, T10YIE, THREEFYTP10, DGS2, DFF. Daily through Dec. 4, 2026 (T10YIE through Dec. 7; THREEFYTP10 through Nov. 27).

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_DGS10.csv [--from 2000-01-01 | --from 2008-01-01]
./engine/target/release/mkviz-engine position data/macro/fred_DFII10.csv
./engine/target/release/mkviz-engine position data/macro/fred_T10YIE.csv
./engine/target/release/mkviz-engine position data/macro/fred_THREEFYTP10.csv
./engine/target/release/mkviz-engine yearly data/macro/fred_DGS10.csv
./engine/target/release/mkviz-engine figure tracker data/macro/fred_DGS10.csv --suffix "%" --years 1981,low:2020 --decimals 2 --out ty-tracker.svg
./engine/target/release/mkviz-engine figure layers data/macro/fred_DGS10.csv --parts data/macro/fred_DFII10.csv --dates 2006-06-30,2023-10-19,2025-12-04,2026-12-04 --labels "June 2006,Oct. 2023,Dec. 2025,Dec. 2026" --names "Real yield,Expected inflation and other" --out ty-layers.svg
```

### Results

| Date | 10-year | Real yield | Breakeven | Term premium |
|---|---|---|---|---|
| June 30, 2006 | 5.15 | 2.54 | 2.61 | 0.85 |
| July 25, 2012 | 1.43 | -0.67 | 2.10 | -0.27 |
| Dec. 31, 2019 | 1.92 | 0.15 | 1.77 | -0.19 |
| Aug. 3, 2021 | 1.19 | -1.19 | 2.38 | -0.30 |
| Oct. 19, 2023 | 4.98 | 2.49 | 2.49 | 0.66 |
| Dec. 4, 2025 | 4.11 | 1.85 | 2.26 | 0.51 |
| Dec. 4, 2026 | 5.01 | 2.90 | 2.11 | 0.87 (Nov. 27) |

| Measure | Now | Median | Share of days at or below now |
|---|---|---|---|
| 10-year since 1962 | 5.01 | 5.37 | 46% |
| 10-year since 2000 | 5.01 | 3.51 | 91% |
| 10-year since 2008 | 5.01 | 2.68 | 99% |
| Real yield since 2003 | 2.90 | 1.08 | 99.5% |
| Breakeven since 2003 | 2.11 | 2.23 | 39% |
| Term premium since 1990 | 0.87 | 0.75 | 56% |

Against the Fed: effective fed funds 3.89%, so the 10-year sits 1.12 points above it; the 2-year is 4.79%, 0.22 below the 10-year. In the 2024 cuts (first cut Sept. 18, 2024; 1.00 point by December) the 10-year went from 3.70% on the day of the first cut to 4.25% six months later. Every first cut since 1984 and what mortgage rates did is on the Fed-cuts page (event:fed-rate-cut-mortgage-rates); this note does not repeat it.

### Outside research
- News, Dec. 1-2, 2026: the 10-year closed back above 5% after strong job-openings data, firmer oil and factory readings, with futures pricing a Fed hike at the Dec. 9 meeting (Trading Economics, Bloomberg headline). Reported, not confirmed by an official source.
- NY Fed, ACM term premium: model description and data (newyorkfed.org term-premia page).

### Limits
- TIPS data start in 2003 (the 10-year constant-maturity real yield), so the real-versus-expected split cannot go back to 1981.
- Breakeven inflation includes risk and liquidity premia; in late 2008 TIPS liquidity collapsed, which is why the real yield spiked and breakevens fell near zero. We call 2008 a panic and compare today against the pre-crisis high as well.
- The term-premium split rests on one model. Other models (Kim-Wright) give different levels; we use ACM because FRED publishes it daily.

### Sources
- FRED DGS10, DFII10, T10YIE, THREEFYTP10, DGS2, DFF (Board of Governors of the Federal Reserve System; Federal Reserve Bank of New York).
- Trading Economics, US 10-Year Treasury Yield Climbs Back to 5%, Dec. 2026.

### Cite
MKViz, "10-year Treasury yield history" research note, Dec. 8, 2026, computed from FRED with the open mkviz-engine.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ty-layers

Data: [ty-layers.csv](ty-layers.csv) · settings: [ty-layers.json](ty-layers.json)

![ty-layers](ty-layers.svg)

```
./engine/target/release/mkviz-engine figure layers data/series/fred_DGS10.csv --dates 2006-06-30,2023-10-19,2025-12-04,2026-12-04 --labels 'June 2006,Oct. 2023,Dec. 2025,Dec. 2026' --names 'Real yield,Expected inflation' --parts data/series/fred_DFII10.csv --title 'What'\''s inside the 10-year yield' --out ty-layers.svg
```

## ty-real-lines

Data: [ty-real-lines.csv](ty-real-lines.csv) · settings: [ty-real-lines.json](ty-real-lines.json)

![ty-real-lines](ty-real-lines.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_DFII10.csv --from 2003-01-01 --mark '2026-08-26|Real above since Aug. 26' --name 'Real yield' --series 'data/series/fred_T10YIE.csv|Expected inflation' --title 'Real yield vs. expected inflation, 10-year, 2003-2026' --to 2026-12-04 --out ty-real-lines.svg
```

## ty-tracker

Data: [ty-tracker.csv](ty-tracker.csv) · settings: [ty-tracker.json](ty-tracker.json)

![ty-tracker](ty-tracker.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_DGS10.csv --decimals 2 --suffix '%' --title '10-year Treasury yield since 1962' --years 1981,low:2020 --out ty-tracker.svg
```
