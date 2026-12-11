# [S&P 500 Down Years Since 1951, and 9 That Fell 10% but Ended Up](https://mkviz.com/stock-market-negative-years/)

## Research note

**Question.** How often has the S&P 500 had a losing calendar year, how far below the prior year's close did the year have to go before it ended in the red, and what came the year after?

**Short answer.** From 1951 through 2025 the S&P 500 lost money in 16 of 75 calendar years with dividends reinvested (20 in price alone, 21 after inflation). Every one of those 16 losing years was at some point 10% or more below the prior year's last close; but 9 of the 25 years that got that far still finished with a gain. The year after a loss gained in 13 of 16 cases (median +25.1%); the three that did not were inside the two losing runs, 1973-74 and 2000-02.

### Definitions
- Losing year: a calendar year whose return with dividends reinvested, Dec. close to Dec. close, is below zero. Price-only and after-inflation counts are given beside it because other tables use them (price-only adds 1960, 1994, 2011, 2015; see the S&P 500 returns-by-year note for the return definitions and the dividend estimate before 1988).
- Below last year's close: the lowest daily close of the year divided by the prior year's last close, minus one (price only, Yahoo Finance ^GSPC). This is not the fall from the year's high (that is the corrections note's intra-year drop): a year can fall 15% from a July high and never go below the prior December.
- Year after: the next calendar year's return with dividends, counted only when both years are complete.
- Re-scan: every year 1951-2025 enters (75 years); 1950 has no prior close in the daily data; 2026 is year to date (through 2026-12-08) and left out of counts.

### Data
- S&P 500 daily close, Jan. 3, 1950 to Dec. 8, 2026 (Yahoo Finance ^GSPC); S&P 500 Total Return index from 1988 (^SP500TR); Robert Shiller monthly dividends before 1988; CPI-U not seasonally adjusted (BLS via FRED CPIAUCNS) through November 2026.

### Method
```
./engine/target/release/mkviz-engine annual data/macro/index_gspc_long.csv --tr data/macro/index_sp500tr.csv --div data/macro/shiller_div.csv --cpi data/macro/fred_CPIAUCNS.csv --from 1951 --lows 0.05,0.1,0.15,0.2 --rec data/macro/fred_USREC.csv
./engine/target/release/mkviz-engine figure fates data/macro/index_gspc_long.csv --tr data/macro/index_sp500tr.csv --div data/macro/shiller_div.csv --since 1951 --highlight 2025 --out data/content/figures/sp500-down-year-fates.svg
```
`annual --lows` (added 2026-12-11) reports each year's lowest close against the prior year's close and its date, the years reaching each depth and which of them ended with a loss, and the next year's return after losing and gaining years. `figure fates` draws each depth as a row of year tiles, dark when the year ended with a loss.

### Results
Losing years with dividends, 1951-2025:

| Year | Price | With dividends | After inflation | Lowest vs prior close (date) | Next year, with dividends |
|---|---|---|---|---|---|
| 1953 | -6.6% | -1.1% | -1.8% | -14.5% (1953-09-14) | +52.4% |
| 1957 | -14.3% | -10.9% | -13.4% | -16.5% (1957-10-22) | +43.4% |
| 1962 | -11.8% | -8.8% | -10.0% | -26.9% (1962-06-26) | +22.7% |
| 1966 | -13.1% | -10.1% | -13.1% | -20.8% (1966-10-07) | +23.9% |
| 1969 | -11.4% | -8.5% | -13.8% | -14.1% (1969-12-17) | +4.0% |
| 1973 | -17.4% | -14.8% | -21.6% | -21.9% (1973-12-05) | -26.6% |
| 1974 | -29.7% | -26.6% | -34.6% | -36.2% (1974-10-03) | +37.2% |
| 1977 | -11.5% | -7.4% | -13.3% | -15.6% (1977-11-02) | +6.4% |
| 1981 | -9.7% | -5.1% | -12.9% | -16.9% (1981-09-25) | +21.5% |
| 1990 | -6.6% | -3.1% | -8.7% | -16.4% (1990-10-11) | +30.5% |
| 2000 | -10.1% | -9.1% | -12.1% | -13.9% (2000-12-20) | -11.9% |
| 2001 | -13.0% | -11.9% | -13.2% | -26.8% (2001-09-21) | -22.1% |
| 2002 | -23.4% | -22.1% | -23.9% | -32.3% (2002-10-09) | +28.7% |
| 2008 | -38.5% | -37.0% | -37.1% | -48.8% (2008-11-20) | +26.5% |
| 2018 | -6.2% | -4.4% | -6.2% | -12.1% (2018-12-24) | +31.5% |
| 2022 | -19.4% | -18.1% | -23.1% | -24.9% (2022-10-12) | +26.3% |

How far below the prior year's close, and how the year ended:

| Lowest close vs prior year's close | Years | Ended with a loss (dividends) | Ended with a gain | Index ended lower (price) |
|---|---|---|---|---|
| 5% or more | 38 | 16 | 22 | 20 |
| 10% or more | 25 | 16 | 9 | 18 |
| 15% or more | 17 | 12 | 5 | 12 |
| 20% or more | 11 | 8 | 3 | 8 |

Years that went 10% or more below the prior close and still gained:

| Year | Lowest vs prior close (date) | Year, with dividends |
|---|---|---|
| 1960 | -12.8% (1960-10-25) | +0.5% |
| 1970 | -24.7% (1970-05-26) | +4.0% |
| 1982 | -16.4% (1982-08-12) | +21.5% |
| 1984 | -10.4% (1984-07-24) | +6.1% |
| 2009 | -25.1% (2009-03-09) | +26.5% |
| 2011 | -12.6% (2011-10-03) | +2.1% |
| 2016 | -10.5% (2016-02-11) | +12.0% |
| 2020 | -30.7% (2020-03-23) | +18.4% |
| 2025 | -15.3% (2025-04-08) | +17.9% |

The year after: after a losing year 13 of 16 gained (median +25.1%, worst -26.6%, best +52.4%); after a gaining year 45 of 58 gained (median +13.0%). Longest losing run: 3 years from 2000; the only other back-to-back losses were 1973-74.

2026 so far: the lowest close was -7.3% against the 2025 close (2026-03-30); through Dec. 8 the index is +6.0% (+7.2% with dividends).

### Size, decades, gaps and recessions (added 2026-12-11 after design review)
Same run with `--rec data/macro/fred_USREC.csv` (NBER recession months, FRED USREC).

- Size: the average losing year lost -12.4% with dividends, the median -9.6%; half the losing years lost less than 10%.
- By decade (losing years / years): 1950s 2/9, 1960s 3/10, 1970s 3/10, 1980s 1/10, 1990s 1/10, 2000s 4/10, 2010s 1/10, 2020s 1/6.
- Runs without a loss of 7 years or more: 8 from 1982, 9 from 1991, 9 from 2009.
- Recession months in each losing year and the year after: 1953 5/5, 1957 4/4, 1962 0/0, 1966 0/0, 1969 0/11, 1973 1/12, 1974 12/3, 1977 0/0, 1981 5/11, 1990 5/3, 2000 0/8, 2001 8/0, 2002 0/0, 2008 12/6, 2018 0/0, 2022 0/0. 8 of 16 losing years had no recession month that year.
- The three losses that were followed by another loss (1973, 2000, 2001) do not stand apart from the other thirteen in depth below the prior close or in recession months that year: 1973 went -21.9% under and had 1 recession month, 2000 went -13.9% under with none, while 1962 and 2022 went deeper (-26.9%, -24.9%) and the next year gained.
- Losing runs, total with dividends over the run: 1973-74 -37.4%, 2000-02 -37.6% (2008 alone: -37.0%).
- From the year's high versus below the prior close: 5%: 69 years from the high, 38 below the prior close, 10%: 40 years from the high, 25 below the prior close, 15%: 25 years from the high, 17 below the prior close, 20%: 13 years from the high, 11 below the prior close.
- 2026 so far: deepest fall from the year's high -11.6% on 2026-11-20, when the index was still +0.9% against the 2025 close; the year's lowest point against that close was earlier, -7.3% on 2026-03-30. 2025: -18.9% from its high on 2025-04-08.

### Limits
- 75 years is one country's market and 16 losing years is a small sample: the year-after split (13 of 16 vs 45 of 58) is a description, not a probability for next year. The three losses that followed losses all came in multi-year bear markets, so the record says less about a loss that starts a run.
- The depth test uses daily closes, not intraday lows, and price only (dividends add roughly 2 points a year since 2000, so a year can end slightly up with dividends while the index ends lower: see the price column).
- Dividends before 1988 are estimated from Shiller's monthly data (see the returns-by-year note's test of the estimate).

### Sources
- Yahoo Finance, S&P 500 (^GSPC) and S&P 500 Total Return (^SP500TR) history.
- Robert Shiller, U.S. stock market data (ie_data.xls).
- U.S. Bureau of Labor Statistics, CPI-U all items NSA, via FRED (CPIAUCNS).
- NBER business cycle dates via FRED (USREC).

### Cite as
MKViz, "S&P 500 down years" research note, data through Dec. 8, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## sp500-down-year-fates

Data: [sp500-down-year-fates.csv](sp500-down-year-fates.csv) · settings: [sp500-down-year-fates.json](sp500-down-year-fates.json)

![sp500-down-year-fates](sp500-down-year-fates.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
