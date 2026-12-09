# [S&P 500 Returns by Year Since 1951, With Dividends and After Inflation](https://mkviz.com/sp-500-returns-by-year/)

## Research note

**Question.** What did the S&P 500 return in each calendar year since 1951, with and without dividends and after inflation, and how often does a year land near the long-run average?

**Short answer.** From 1951 through 2025 the S&P 500 returned 12.8% in an average calendar year with dividends reinvested (simple mean; 11.4% a year compounded). Only 7 of those 75 years landed within 2 points of that average. 28 years gained 20% or more, 16 lost money, and the median year (15.8%) sits above the mean because the losing years are deep. 2025 returned 17.9% with dividends (16.4% on price alone). 2026 so far: +7.2% with dividends through Dec. 8, 2026.

### Definitions
- S&P 500: Standard & Poor's index of large U.S. companies, launched March 4, 1957 with 500 stocks. Values before that date are the S&P Composite as published back to 1950 by Yahoo Finance (^GSPC); before 1957 it held 90 stocks.
- Price change: last close of the year over the last close of the prior year, minus one.
- Total return: the same with dividends reinvested. From 1988 the S&P 500 Total Return index (^SP500TR) month-end values; 1988 itself and earlier years are built monthly as (month-end close + yearly dividend / 12) / prior month-end close, dividends from Robert Shiller's monthly S&P Composite data.
- After inflation: (1 + total return) / (1 + CPI-U change, December to December, not seasonally adjusted) - 1. For 2026 the CPI runs through October 2026, the latest published.
- Re-scan: with these definitions every calendar year from 1951 to 2025 enters (75 years); 1950 is left out because it has no prior year-end close in the daily data, and 2026 is shown but left out of averages, counts and the figure because it is year to date. Other sites' tables can differ because they use price only, monthly average prices, or start in 1926 with a different index.
- Average: simple mean of calendar-year returns. Compound: product of (1 + yearly return), to the power of 1/n, minus one.

### Data
- S&P 500 daily close, Jan. 3, 1950 to Dec. 8, 2026 (Yahoo Finance ^GSPC). S&P 500 Total Return index daily, Jan. 4, 1988 to Dec. 8, 2026 (Yahoo Finance ^SP500TR).
- Robert Shiller, U.S. stock market data (ie_data.xls), monthly dividends, 1871 to June 2024.
- CPI-U, all items, not seasonally adjusted (BLS via FRED CPIAUCNS), monthly through October 2026.

### Method
```
./engine/target/release/mkviz-engine annual data/macro/index_gspc_long.csv --tr data/macro/index_sp500tr.csv --div data/macro/shiller_div.csv --cpi data/macro/fred_CPIAUCNS.csv --from 1951 --monthly
./engine/target/release/mkviz-engine figure yearbins data/macro/index_gspc_long.csv --tr data/macro/index_sp500tr.csv --div data/macro/shiller_div.csv --cpi data/macro/fred_CPIAUCNS.csv --since 1951 --field total --out data/content/figures/sp500-year-bins.svg
```
The calculator on the page uses the monthly total return index from the same run (data/content/tools/sp500.json) and the CPI month by month.

### Test of the dividend estimate
Running the same estimate (month-end close + Shiller dividend / 12) over 1989-2023, where the exact total return index exists, gives a mean absolute gap of 0.09 points a year against the exact index; the largest gap is 0.41 points (2009), and the estimate runs 0.07 points low on average. Years marked e below use the estimate.

### Results
Summary, 1951-2025 (75 calendar years):

| | Price | With dividends | After inflation |
|---|---|---|---|
| Average year | +9.4% | +12.8% | +9.1% |
| Median year | +12.3% | +15.8% | +12.8% |
| Compound per year | +8.1% | +11.4% | +7.7% |
| Losing years | 20 | 16 | 21 |
| Within 2 points of the average | 7 | 7 | 6 |
| Best | 1954 +45.0% | 1954 +52.4% | 1954 +53.5% |
| Worst | 2008 -38.5% | 2008 -37.0% | 2008 -37.1% |

With dividends, years by band: 20% or more 28; 10% to under 20% 19; 0% to under 10% 12; below 0% 16. The longest losing run is 3 years (2000-2002); the longest winning run is 9 years (1991-1999).

Years that gained with dividends but lost after inflation: 1960, 1970, 1978, 1994, 2011.

By decade (compound per year):

| Years | Price | With dividends | Dividends added (points) | After inflation |
|---|---|---|---|---|
| 1951-1959 | +12.7% | +18.0% | 5.4 | +15.9% |
| 1960-1969 | +4.4% | +7.7% | 3.3 | +5.1% |
| 1970-1979 | +1.6% | +5.8% | 4.1 | -1.5% |
| 1980-1989 | +12.6% | +17.5% | 4.9 | +11.8% |
| 1990-1999 | +15.3% | +18.2% | 2.9 | +14.8% |
| 2000-2009 | -2.7% | -0.9% | 1.8 | -3.4% |
| 2010-2019 | +11.2% | +13.6% | 2.3 | +11.6% |
| 2020-2025 | +13.3% | +15.1% | 1.7 | +10.7% |

Trailing windows ending 2025 (compound per year):

| Window | Price | With dividends | After inflation |
|---|---|---|---|
| last 5 (2021-2025) | +12.8% | +14.4% | +9.5% |
| last 10 (2016-2025) | +12.8% | +14.8% | +11.3% |
| last 20 (2006-2025) | +8.9% | +11.0% | +8.3% |
| last 30 (1996-2025) | +8.4% | +10.4% | +7.6% |
| last 50 (1976-2025) | +9.0% | +12.0% | +8.1% |

### Holding periods: every run of n calendar years (added 2026-12-09, cold read R1-R3 asked "is 10% what to expect", "after the worst year", "10- and 20-year ranges")

`./engine/target/release/mkviz-engine annual data/macro/index_gspc_long.csv --tr data/macro/index_sp500tr.csv --div data/macro/shiller_div.csv --cpi data/macro/fred_CPIAUCNS.csv --from 1951 --windows 1,5,10,15,20,30` (each window's `rolling`), figure: `figure holds … --since 1951 --years 1,5,10,20,30 --out data/content/figures/sp500-holds.svg`. Decade figure: `figure decades … --since 1951 --out data/content/figures/sp500-decades.svg`.

With dividends, compound per year; start year in parentheses; the last two columns count runs that lost money with dividends and after inflation.

| Years held | Runs | Worst (start) | Median | Best (start) | Lost, with dividends | Lost, after inflation |
|---|---|---|---|---|---|---|
| 1 | 75 | -37.0% (2008) | +15.8% | +52.4% (1954) | 16 | 21 |
| 5 | 71 | -2.4% (1970) | +13.1% | +28.6% (1995) | 7 | 16 |
| 10 | 66 | -1.4% (1999) | +11.5% | +19.2% (1989) | 2 | 10 |
| 15 | 61 | +4.2% (1960) | +10.4% | +18.9% (1985) | 0 | 5 |
| 20 | 56 | +5.6% (1999) | +9.7% | +17.8% (1980) | 0 | 0 |
| 30 | 46 | +9.4% (1955) | +10.7% | +13.7% (1975) | 0 | 0 |

The two losing ten-year runs started in 1999 (-1.38%) and 2000 (-0.95%). From 15 years on, no run lost money with dividends; after inflation, the first length with no losing run is 20 years. The median 20-year run (9.7%) and 30-year run (10.7%) sit near the commonly quoted 10% (Damodaran, 1928-2025, 10.02% compounded), so that figure describes long holds, not single years.

Every year (e = dividends estimated; * = year to date through Dec. 8, 2026, CPI through October):

| Year | Price | With dividends | Inflation | After inflation |
|---|---|---|---|---|
| 1951 | +16.3% | +24.5% e | +6.0% | +17.4% |
| 1952 | +11.8% | +18.5% e | +0.8% | +17.6% |
| 1953 | -6.6% | -1.1% e | +0.7% | -1.8% |
| 1954 | +45.0% | +52.4% e | -0.7% | +53.5% |
| 1955 | +26.4% | +31.4% e | +0.4% | +30.9% |
| 1956 | +2.6% | +6.6% e | +3.0% | +3.5% |
| 1957 | -14.3% | -10.9% e | +2.9% | -13.4% |
| 1958 | +38.1% | +43.4% e | +1.8% | +40.9% |
| 1959 | +8.5% | +11.9% e | +1.7% | +10.0% |
| 1960 | -3.0% | +0.5% e | +1.4% | -0.9% |
| 1961 | +23.1% | +26.8% e | +0.7% | +26.0% |
| 1962 | -11.8% | -8.8% e | +1.3% | -10.0% |
| 1963 | +18.9% | +22.7% e | +1.6% | +20.7% |
| 1964 | +13.0% | +16.3% e | +1.0% | +15.2% |
| 1965 | +9.1% | +12.3% e | +1.9% | +10.2% |
| 1966 | -13.1% | -10.1% e | +3.5% | -13.1% |
| 1967 | +20.1% | +23.9% e | +3.0% | +20.3% |
| 1968 | +7.7% | +11.0% e | +4.7% | +6.0% |
| 1969 | -11.4% | -8.5% e | +6.2% | -13.8% |
| 1970 | +0.1% | +4.0% e | +5.6% | -1.5% |
| 1971 | +10.8% | +14.3% e | +3.3% | +10.7% |
| 1972 | +15.6% | +18.9% e | +3.4% | +15.0% |
| 1973 | -17.4% | -14.8% e | +8.7% | -21.6% |
| 1974 | -29.7% | -26.6% e | +12.3% | -34.6% |
| 1975 | +31.5% | +37.2% e | +6.9% | +28.3% |
| 1976 | +19.1% | +23.6% e | +4.9% | +17.9% |
| 1977 | -11.5% | -7.4% e | +6.7% | -13.3% |
| 1978 | +1.1% | +6.4% e | +9.0% | -2.4% |
| 1979 | +12.3% | +18.3% e | +13.3% | +4.4% |
| 1980 | +25.8% | +32.2% e | +12.5% | +17.5% |
| 1981 | -9.7% | -5.1% e | +8.9% | -12.9% |
| 1982 | +14.8% | +21.5% e | +3.8% | +17.0% |
| 1983 | +17.3% | +22.5% e | +3.8% | +18.0% |
| 1984 | +1.4% | +6.1% e | +3.9% | +2.1% |
| 1985 | +26.3% | +31.6% e | +3.8% | +26.8% |
| 1986 | +14.6% | +18.6% e | +1.1% | +17.3% |
| 1987 | +2.0% | +5.2% e | +4.4% | +0.7% |
| 1988 | +12.4% | +16.8% e | +4.4% | +11.8% |
| 1989 | +27.3% | +31.7% | +4.6% | +25.8% |
| 1990 | -6.6% | -3.1% | +6.1% | -8.7% |
| 1991 | +26.3% | +30.5% | +3.1% | +26.6% |
| 1992 | +4.5% | +7.6% | +2.9% | +4.6% |
| 1993 | +7.1% | +10.1% | +2.7% | +7.1% |
| 1994 | -1.5% | +1.3% | +2.7% | -1.3% |
| 1995 | +34.1% | +37.6% | +2.5% | +34.2% |
| 1996 | +20.3% | +23.0% | +3.3% | +19.0% |
| 1997 | +31.0% | +33.4% | +1.7% | +31.1% |
| 1998 | +26.7% | +28.6% | +1.6% | +26.5% |
| 1999 | +19.5% | +21.0% | +2.7% | +17.9% |
| 2000 | -10.1% | -9.1% | +3.4% | -12.1% |
| 2001 | -13.0% | -11.9% | +1.6% | -13.2% |
| 2002 | -23.4% | -22.1% | +2.4% | -23.9% |
| 2003 | +26.4% | +28.7% | +1.9% | +26.3% |
| 2004 | +9.0% | +10.9% | +3.3% | +7.4% |
| 2005 | +3.0% | +4.9% | +3.4% | +1.4% |
| 2006 | +13.6% | +15.8% | +2.5% | +12.9% |
| 2007 | +3.5% | +5.5% | +4.1% | +1.4% |
| 2008 | -38.5% | -37.0% | +0.1% | -37.1% |
| 2009 | +23.5% | +26.5% | +2.7% | +23.1% |
| 2010 | +12.8% | +15.1% | +1.5% | +13.4% |
| 2011 | -0.0% | +2.1% | +3.0% | -0.8% |
| 2012 | +13.4% | +16.0% | +1.7% | +14.0% |
| 2013 | +29.6% | +32.4% | +1.5% | +30.4% |
| 2014 | +11.4% | +13.7% | +0.8% | +12.8% |
| 2015 | -0.7% | +1.4% | +0.7% | +0.6% |
| 2016 | +9.5% | +12.0% | +2.1% | +9.7% |
| 2017 | +19.4% | +21.8% | +2.1% | +19.3% |
| 2018 | -6.2% | -4.4% | +1.9% | -6.2% |
| 2019 | +28.9% | +31.5% | +2.3% | +28.5% |
| 2020 | +16.3% | +18.4% | +1.4% | +16.8% |
| 2021 | +26.9% | +28.7% | +7.0% | +20.2% |
| 2022 | -19.4% | -18.1% | +6.5% | -23.1% |
| 2023 | +24.2% | +26.3% | +3.4% | +22.2% |
| 2024 | +23.3% | +25.0% | +2.9% | +21.5% |
| 2025 | +16.4% | +17.9% | +2.7% | +14.8% |
| 2026* | +6.0% | +7.2% | +4.2% | +2.9% |

### Outside research
- Why published tables disagree for the same year: some list price change only, some include dividends; some use monthly average prices (Shiller's data) rather than year-end closes, which smooths each year; and indexes before March 1957 are the 90-stock Composite.
- The often-quoted "about 10% a year" refers to long-run U.S. large-stock returns with dividends since 1926 (Ibbotson SBBI data as reported by many sources). Since 1951 the compound rate in our data is higher, 11.4%.

### Limits
- Index returns: no fees, taxes or trading costs. A fund's return differs by its expense ratio and by when its dividends are paid out and reinvested.
- Dividends before 1988 are estimated (see the test above).
- The latest year is year to date and its inflation figure stops at the latest CPI month.

### Sources
- Yahoo Finance, S&P 500 (^GSPC) history: https://finance.yahoo.com/quote/%5EGSPC/history/
- Yahoo Finance, S&P 500 Total Return (^SP500TR) history: https://finance.yahoo.com/quote/%5ESP500TR/history/
- Robert Shiller, U.S. stock market data: https://shillerdata.com/
- U.S. Bureau of Labor Statistics, CPI-U NSA, via FRED: https://fred.stlouisfed.org/series/CPIAUCNS
- S&P Dow Jones Indices, S&P 500 history: https://www.spglobal.com/spdji/en/indices/equity/sp-500/

### Cite
MKViz, "S&P 500 returns by year since 1951, with dividends and after inflation," research note, Dec. 9, 2026. https://mkviz.com/sp-500-returns-by-year/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## sp500-year-bins

Data: [sp500-year-bins.csv](sp500-year-bins.csv) · settings: [sp500-year-bins.json](sp500-year-bins.json)

![sp500-year-bins](sp500-year-bins.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## sp500-decades

Data: [sp500-decades.csv](sp500-decades.csv) · settings: [sp500-decades.json](sp500-decades.json)

![sp500-decades](sp500-decades.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## sp500-holds

Data: [sp500-holds.csv](sp500-holds.csv) · settings: [sp500-holds.json](sp500-holds.json)

![sp500-holds](sp500-holds.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
