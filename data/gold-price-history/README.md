# [Gold Price History Since 1971: Is Gold Expensive Now?](https://mkviz.com/gold-price-history/)

## Research note

**Question.** Where does today's gold price sit among every month since the fixed gold price ended in 1971, before and after inflation, and what did each year and each fall of 20% or more look like?

**Short answer.** Gold futures closed at $3,619 on Dec. 23, 2026, 32% below the Jan. 29, 2026 record close. In monthly averages adjusted to October 2026 dollars with the CPI, November's average so far is higher than 98% of months since August 1971; the median month is about $1,136. The January 1980 monthly average ($2,920 in today's dollars) was first topped in Feb. 1, 2025.

### Definitions
- Gold price, long history: the World Bank's monthly average (Pink Sheet, US dollars per troy ounce), August 1971 to October 2026. November 2026 is the average of COMEX front-month futures closes (Yahoo Finance GC=F) from Nov. 2 to Nov. 24 ($3,821), because the World Bank's November value is not out yet.
- Gold price, this year: COMEX front-month futures daily closes. The record close is $5,318 on Jan. 29, 2026; the record monthly average is $5,020 (February 2026). Daily figures run further from the record than monthly ones (32% against 24%) because averaging smooths spikes; the page names the basis wherever it gives a number.
- After inflation: each month's value times CPI (CPIAUCSL) for October 2026 over CPI for that month; November uses October's CPI.
- Other definitions: the London fix is the benchmark most often quoted for the 1980 peak ($850 on Jan. 21, 1980, afternoon fix); New York's intraday high that day was higher. The page compares that daily figure only with daily futures closes, never with monthly averages.
- Re-scan: with the monthly definition, every fall of 20% or more from a prior record monthly average since August 1971 was kept: five finished (1973, 1974, 1980, 2008, 2011) and the one under way since February 2026. None was dropped. The same five as in the slump note (gold-price.md).

### Data
- World Bank, Commodity Price Data (Pink Sheet), monthly gold price (data/macro/wb_gold.csv).
- Yahoo Finance, COMEX gold futures (GC=F), daily closes Sept. 23, 2025 to Nov. 24, 2026 (data/macro/macro_gold.csv).
- FRED: CPIAUCSL to October 2026.
- Yahoo Finance, S&P 500 (^GSPC) daily closes to Nov. 23, 2026 (data/macro/index_gspc_long.csv).

### Method

```
./engine/target/release/mkviz-engine position gold-monthly-input.csv --deflate data/macro/fred_CPIAUCSL.csv
./engine/target/release/mkviz-engine yearly gold-monthly-input.csv
./engine/target/release/mkviz-engine drawdowns gold-monthly-input.csv --threshold 0.20
./engine/target/release/mkviz-engine figure recent data/macro/macro_gold.csv --weeks 300 --suffix '$' --decimals 0 --out gold-price-recent.svg
./engine/target/release/mkviz-engine figure tracker gold-monthly-input.csv --deflate data/macro/fred_CPIAUCSL.csv --suffix '$' --years 1980,2011 --mid 0.8 --out gold-real-history.svg
```
(The `yearly` command and the `$` label format of `recent` and `tracker` were added to the engine on Nov. 25, 2026.)

Yearly figures: the mean, lowest and highest of each year's monthly averages; 1971 runs August to December and 2026 January to December (December so far; November is the World Bank's official average since Dec. 3, 2026). Change = this year's mean over last year's mean, minus one.

Stock-down days: every trading day from Oct. 7 to Nov. 23, 2026 with both closes; S&P 500 close below the prior close, and whether gold futures closed above their prior close the same day.

Monthly falls: `position gold-monthly-input.csv --change 1` ranks November 2026's change in the monthly average (-6.9%) among all months since September 1971: 16 months fell that much or more, two of them in 2026 (June and November); the last year with two was 1981 (February and July).

### Results

| Measure | Value |
|---|---|
| Latest futures close (Dec. 3) | $3,619 |
| Below the Jan. 29 record close | 32% |
| November average so far | $3,821 |
| Below the February record month | 24% |
| Median month since 1971, October 2026 dollars | $1,136 |
| Share of months below November, after inflation | 98% |
| Jan. 1980 month, October 2026 dollars | $2,920 |
| Feb. 2026 record month, October 2026 dollars | $5,174 |
| $850 London fix of Jan. 21, 1980, October 2026 dollars | $3,678 |

Yearly: the largest rises in the yearly average were 1980 (+98%), 1973, 1974, 1979 and 2025 (+44%); the yearly average fell in 16 of the 54 full-year changes from 1972 to 2025, most in 1981.

Falls of 20% or more (monthly averages, record to lowest month, months from the record to the first month back at or above it): July 1973 -20.8%, six; December 1974 -40.2%, 43; January 1980 -62.1%, 316; March 2008 -21.4%, 18; September 2011 -39.3%, 106; February 2026 -23.9% so far.

Stock-down days, Oct. 7 to Nov. 23, 2026: the S&P 500 fell on 20 days; gold futures rose on six of them. Of the 9 days the S&P 500 fell 1% or more, gold rose on 3. On the worst, Nov. 5 (-4.4%), gold rose 1.0%; on Nov. 20 (S&P 500 -3.7%) gold fell 4.6%.

### Added Nov. 25, 2026 (after cold reads asked why gold fell, whether it's cheap next to stocks, and what happened after falls like this)

**What moved with gold (real yields).** `cond gold-monthly-input.csv --x fred_DFII10.csv --months 12 --at 1.0`; drawn with `figure quad` (same pairs, one dot per month since January 2004, the first month with a 12-month TIPS change). Both series are monthly averages. Of 22 months whose 10-year real yield was 1 point or more lower than a year earlier, gold was higher than a year earlier in all 22 (median +27.0%). Of 28 months with the real yield 1 point or more higher, gold was higher in nine (median -4.7%). Correlation of the two 12-month changes, 274 months: -0.42. November 2026: real yield 0.94 points higher than a year earlier, gold -6.5%. From the Jan. 29 record to Nov. 23 the 10-year real yield went from 1.89% to 2.86%, and the broad dollar index (DTWEXBGS) rose +7.2% to Nov. 20. Months overlap (each 12-month window shares 11 months with the next), so the counts are not independent cases.

**Against stocks.** `position gold-monthly-input.csv --per index_gspc_long.csv` and `figure tracker … --per …`: each month's gold average divided by the S&P 500 close on the last trading day before that month (price index, no dividends). November 2026: 0.5, with 32% of months since August 1971 lower; median 0.72; highest 6.25 (January 1980), lowest 0.18 (September 2000).

**After the first month 20% below the record.** `drawdowns gold-monthly-input.csv --threshold 0.20 --forward 365,1095,1826` (change from the first month at least 20% below the record to the month one, three and five years later):

| Record | First month 20% below | 1 year later | 3 years later | 5 years later |
|---|---|---|---|---|
| Jul. 1973 | Nov. 1973 | +91.6% | +36.8% | +116.8% |
| Dec. 1974 | Sep. 1975 | -20.8% | +47.2% | +368.1% |
| Jan. 1980 | Apr. 1980 | -4.1% | -16.2% | -36.8% |
| Mar. 2008 | Nov. 2008 | +48.1% | +128.5% | +67.7% |
| Sep. 2011 | May 2013 | -8.8% | -10.8% | -7.9% |

Higher one year later in two of five, five years later in three. After inflation the 1973, 1974 and 1980 cases keep their signs.

### Added Dec. 15, 2026 (does gold's value increase over time?)

**Every holding period.** `figure holds gold-monthly-input.csv --cpi fred_CPIAUCSL.csv --field real|price --since 1972 --years 1,5,10,20,30`: each run of n calendar years (December average to December average, start year moved one at a time), compounded per year. Runs overlap, so the counts are not independent.

| Held | Runs | Lost dollars | Lost buying power | Median yearly gain after inflation | Worst | Best |
|---|---|---|---|---|---|---|
| 1 year | 54 | 20 | 24 | +3.1% | -30.0% | +93.2% |
| 5 years | 50 | 15 | 22 | +2.9% | -13.9% | +20.0% |
| 10 years | 45 | 12 | 19 | +1.3% | -8.2% | +16.6% |
| 20 years | 35 | 4 | 12 | +2.4% | -6.7% | +8.5% |
| 30 years | 25 | 0 | 3 | +1.3% | -1.4% | +5.7% |

**By year bought.** New engine frame `figure starts gold-monthly-input.csv --cpi fred_CPIAUCSL.csv --hold 10 --since 1971 --top 0.9 --min-years 5`: for every December from 1971 to 2015, the yearly change after inflation over the next ten years. A start is marked "near record" when that December's inflation-adjusted average was higher than 90% of all earlier months since August 1971 (only earlier data, so no look-ahead), counted only once five years of history had built up (December 1974 topped 90% of just three years of months, so it is left with the others). Six starts qualify (1979, 1980, 2009, 2010, 2011, 2012); four lost buying power and the best gained +1.2% a year. Of the other 39 starts, 15 lost buying power. Worst start: 1987 (-8.2% a year); best: 2001 (+16.6%). The six near-record starts come from two episodes (1979-80 and 2009-12), so this is two stories, not six tests. The 45 ten-year bars overlap and hold about four or five separate decades. The 2015 start ends in 2025, so its gain includes the 2025 spike. Losing decades also began in 1981-1994, after the 1980 peak, when gold was no longer near a record but still falling in real terms.

**Whole period.** August 1971 to November 2026 (monthly averages), gold rose +4.4% a year after inflation. The start is the month the US ended dollar-gold convertibility, after decades of a fixed official price ($35 an ounce) that held the price down, so it flatters the long-run figure.

**Research.** Erb and Harvey (2013, *Financial Analysts Journal*, "The Golden Dilemma") found that above-average real gold prices were followed by below-average real returns over the next decade, and noted that central-bank and emerging-market buying could push the real price higher still. Their 2017 follow-up ("The Golden Constant") repeats the 10-year pattern. Our count uses CPI, monthly World Bank averages and only earlier data for the "near record" test.

**Sources (added).** Erb, C. and Harvey, C. (2013), The Golden Dilemma, NBER w18706: https://www.nber.org/papers/w18706 ; Duke copy of The Golden Constant: https://people.duke.edu/~charvey/Research/Published_Papers/P128_The_golden_constant.pdf

### Added Dec. 24, 2026 (from the retired post on gold slumps: each fall, followed from its record month)

```
grep -v gcf-mtd gold-monthly-input.csv > gold-monthly-official.csv   # World Bank months only, through November 2026
./engine/target/release/mkviz-engine figure underwater gold-monthly-official.csv --lines 0.2 --out gold-underwater.svg
./engine/target/release/mkviz-engine figure paths gold-monthly-official.csv --dates 1973-07-01,1974-12-01,1980-01-01,2008-03-01,2011-09-01,2026-02-01 --days 1100 --labels "1973,1974,1980,2008,2011,2026" --out gold-after-peaks.svg
```

| Record month | Nine months later | Depth then |
|---|---|---|
| Jul. 1973 | Apr. 1974 | above the record (new high) |
| Dec. 1974 | Sep. 1975 | -21.7% |
| Jan. 1980 | Oct. 1980 | -2.1% |
| Mar. 2008 | Dec. 2008 | -15.7% |
| Sep. 2011 | Jun. 2012 | -9.8% |
| Feb. 2026 | Nov. 2026 | -23.9% |

- Months from first reaching 24% below the record to a new record: 1974 fall 31 (Dec. 1975 to Jul. 1978), 2011 fall 85 (Jun. 2013 to Jul. 2020), 1980 fall 314 (Feb. 1981 to Apr. 2007). The two quick falls (1973, 2008) never got this deep.
- $10,000 of gold bought at the February 2026 monthly average was worth $7,610 at November's.
- February to November 2026 monthly averages: S&P 500 +7.2% (FRED SP500), gold -23.9%. The 10-year real yield went from 1.89% on Jan. 29 to 2.86% on Dec. 22, and the broad dollar rose 7% from Jan. 29 to Dec. 18.
- Six falls are not a distribution, and nine months is one point on each path.

### Limits
- CPI is one price index; another index would move the inflation-adjusted figures somewhat.
- Monthly averages blur daily peaks; the November figure is a partial-month futures average, not the World Bank's.
- Futures are not the price a coin or bar buyer pays; dealers add spreads and fees.
- Thirty-four trading days of stock-down comparisons are a snapshot, not a rule.
- Holding-period runs overlap; the near-record test has six starts from two episodes.
- TIPS yields start in 2003, so the real-yield test covers about two decades and one regime of central-bank buying; five falls are too few for odds.

### Sources
- World Bank, Commodity Markets (Pink Sheet): https://www.worldbank.org/en/research/commodity-markets
- Yahoo Finance, Gold futures (GC=F) history: https://finance.yahoo.com/quote/GC%3DF/history/
- FRED, CPIAUCSL: https://fred.stlouisfed.org/series/CPIAUCSL
- FRED, 10-year TIPS yield (DFII10): https://fred.stlouisfed.org/series/DFII10 ; broad dollar index (DTWEXBGS): https://fred.stlouisfed.org/series/DTWEXBGS
- Federal Reserve Bank of Cleveland, After Silver and Gold: Some Sober Thoughts on Speculative Bubbles (May 1980): https://www.clevelandfed.org/newsroom-and-events/publications/economic-commentary/economic-commentary-archives/1980-economic-commentaries/ec-19800505-after-silver-and-gold-some-sober-thoughts-on-speculative-bubbles
- Federal Reserve History, Nixon ends convertibility of US dollars to gold: https://www.federalreservehistory.org/essays/gold-convertibility-ends
- Yahoo Finance, S&P 500 (^GSPC) history: https://finance.yahoo.com/quote/%5EGSPC/history/

### Builds on and leads to
- Builds on [Is the dollar getting weaker?](https://mkviz.com/dollar-weaker-2026/) (the dollar side of gold).
- Open: gold and Fed rate cuts; gold in recessions (the two longtail questions under this page).

### Cite
MKViz (2026). *Gold price history since 1971.* https://mkviz.com/gold-price-history/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/gold-price-history

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## gold-price-history

Data: [gold-price-history.csv](gold-price-history.csv) · settings: [gold-price-history.json](gold-price-history.json)

![gold-price-history](gold-price-history.svg)

```
./engine/target/release/mkviz-engine figure tracker data/content/figures/gold-monthly-input.csv --mid 0.8 --now 'Dec. so far' --suffix '$' --title 'Gold, monthly average (dollars per ounce)' --years 1980,2011 --out gold-price-history.svg
```

## gold-real-history

Data: [gold-real-history.csv](gold-real-history.csv) · settings: [gold-real-history.json](gold-real-history.json)

![gold-real-history](gold-real-history.svg)

```
./engine/target/release/mkviz-engine figure tracker data/content/figures/gold-monthly-input.csv --deflate data/series/fred_CPIAUCSL.csv --mid 0.8 --now 'Dec. so far' --suffix '$' --title 'Gold, monthly average in October 2026 dollars' --years 1980,2011 --out gold-real-history.svg
```

## gold-vs-stocks

Data: [gold-vs-stocks.csv](gold-vs-stocks.csv) · settings: [gold-vs-stocks.json](gold-vs-stocks.json)

![gold-vs-stocks](gold-vs-stocks.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## gold-starts

Data: [gold-starts.csv](gold-starts.csv) · settings: [gold-starts.json](gold-starts.json)

![gold-starts](gold-starts.svg)

```
./engine/target/release/mkviz-engine figure starts data/content/figures/gold-monthly-input.csv --cpi data/series/fred_CPIAUCSL.csv --hold 10 --marks 1 --min-years 5 --shade 'near a record' --since 1971 --title 'Gold after inflation: yearly change over the 10 years after the year bought' --top 0.9 --out gold-starts.svg
```

## gold-real-yield

Data: [gold-real-yield.csv](gold-real-yield.csv) · settings: [gold-real-yield.json](gold-real-yield.json)

![gold-real-yield](gold-real-yield.svg)

```
./engine/target/release/mkviz-engine figure quad gold-monthly-official.csv --at 1.0 --months 12 --title 'Gold'\''s 12-month change against the change in the 10-year real yield, monthly since 2004' --x ../../macro/fred_DFII10.csv --xlabel 'Real yield' --xunit pt --ylabel 'Gold, 12-month change' --out gold-real-yield.svg
```

## gold-underwater

Data: [gold-underwater.csv](gold-underwater.csv) · settings: [gold-underwater.json](gold-underwater.json)

![gold-underwater](gold-underwater.svg)

```
./engine/target/release/mkviz-engine figure underwater gold-monthly-official.csv --lines 0.2 --out gold-underwater.svg
```

## gold-after-peaks

Data: [gold-after-peaks.csv](gold-after-peaks.csv) · settings: [gold-after-peaks.json](gold-after-peaks.json)

![gold-after-peaks](gold-after-peaks.svg)

```
./engine/target/release/mkviz-engine figure paths gold-monthly-official.csv --dates 1973-07-01,1974-12-01,1980-01-01,2008-03-01,2011-09-01,2026-02-01 --days 1100 --labels 1973,1974,1980,2008,2011,2026 --out gold-after-peaks.svg
```
