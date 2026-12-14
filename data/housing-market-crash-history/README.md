# [US Housing Market Crash History Since 1890, Counting Inflation](https://mkviz.com/housing-market-crash-history/)

## Research note

**Question.** How often have US home prices crashed nationally since 1890, how deep and how long were the falls, do high mortgage rates bring them, and are prices falling now?

**Short answer.** Nominal national home prices fell 20% or more three times since 1890: 1894-96 (21.3%), 1925-33 (30.5%) and 2007-12 (26.0% seasonally adjusted). After inflation, falls are more common and quieter: 12.2% in 1979-82 and 13.9% in 1989-96, with nominal prices barely moving. In September 2026 nominal prices were at a seasonally adjusted record while real prices were 4.2% below their December 2024 peak.

### Definitions
- Home price: the S&P Cotality Case-Shiller US National Home Price Index (repeat sales of the same houses, so a change in the mix of homes sold doesn't move it), seasonally adjusted (FRED CSUSHPISA) from January 1987. Before 1987 we chain Robert Shiller's long-run nominal home price series from *Irrational Exuberance* (Fig. 3.1 data, econ.yale.edu): annual values 1890-1952 from Grebler and others, monthly from 1953. The two series share a scale (January 2023: 292.71 in Shiller's file, 292.67 on FRED, not seasonally adjusted), and the engine links them with `--splice`.
- Other yardsticks: the FHFA all-transactions index (state detail, quarterly, from 1975) and the Census median sales price (MSPUS). The median sales price moves with the mix of homes sold (more new or bigger homes raise it), so it can rise while like-for-like prices fall; we don't use it for crash depth.
- Crash: a fall from the prior record to the lowest value before a new record (engine `drawdowns`). "Crash" in the headline means 20% or more; we also list every fall of 3% or more.
- Real: nominal index divided by the consumer price index and scaled to today's dollars (engine `--deflate`). CPI: Shiller's annual CPI before 1913 (Warren and Pearson), then CPIAUCNS; the two join at 1913 with a ratio of 1.0 (file data/macro/cpi_long.csv).
- Real declines inside a long period below a record (1894-1987 in real terms) are dated with turning points (engine `turning`, Pagan and Sossounov rules), not record-to-record.
- Re-scan: every nominal fall of 3% or more since 1890 in the spliced seasonally adjusted series is in the table (six). The not-seasonally-adjusted series adds a 3.1% dip in 1990-91 and a 5.0% dip in 2022-23; both are under 3% after seasonal adjustment (2.2%, 2.3%), so they are left out of the count and shown as near misses.

### Data
FRED: CSUSHPISA, CSUSHPINSA, CPIAUCNS, MORTGAGE30US, UNRATE, DRSFRMACBS, FLSTHPI, CASTHPI, AZSTHPI, NVSTHPI, TXSTHPI. Shiller Fig3-1.xls (adapter `msci/adapters/shiller.py`, `fetch_home`). Data through September 2026 (national index), Q3 2026 (states, delinquency), November 2026 (CPI, unemployment).

### Method
```
mkviz-engine drawdowns fred_CSUSHPISA.csv --splice shiller_home.csv --threshold 0.03 --deep 0.10           # nominal falls since 1890
mkviz-engine drawdowns fred_CSUSHPINSA.csv --splice shiller_home.csv --threshold 0.03 --deep 0.10          # same, not seasonally adjusted
mkviz-engine drawdowns fred_CSUSHPISA.csv --splice shiller_home.csv --deflate cpi_long.csv --threshold 0.10 # real, record to record
mkviz-engine turning fred_CSUSHPISA.csv --splice shiller_home.csv --deflate cpi_long.csv                   # real declines by turning points
mkviz-engine drawdowns fred_FLSTHPI.csv --threshold 0.03 --deep 0.10                                        # each state
mkviz-engine position fred_DRSFRMACBS.csv ; position fred_UNRATE.csv --from 2007-01-01 --to 2011-12-31
mkviz-engine figure underwater fred_CSUSHPISA.csv --splice shiller_home.csv --real cpi_long.csv --lines 0.2  # housing-crashes.svg
```
New in the engine this cycle: `figure underwater --real <cpi.csv>` overlays the after-inflation fall of the same series on the nominal one.

### Results

| Fall | Peak to low | Nominal | After inflation | Back to a nominal record |
|---|---|---|---|---|
| 1890s | 1894 to 1896 | -21.3% | part of a -47.1% real slide to 1921 | 1906 |
| Great Depression | 1925 to 1933 | -30.5% | inside the same real slide | 1944, 19 years years |
| Rate shock | Aug 1979 to Oct 1982 | none (no 3% fall from 1961 to 1990, up +407%) | -12.2% over 38.00 months months | — |
| Early 1990s | 1989 to 1996 | -2.2% (1990-91) | -13.9% | — |
| Housing bust | 2007 to 2012 | -26.0% (NSA -27.4% from July 2006) | -35.0%, real record regained 2021 | Jan 2017, 10.5 years years |
| Rate shock | 2022 to 2023 | -2.3% | -4.8% | 2023 |
| Now | since Dec 2024 (real peak) | at a record (Sep 2026) | -4.2% over 21.00 months months | — |

Median real decline across the 11 declines since 1905: -6.9%, lasting 33.00 months months.

Mortgage rates in the 1979-82 shock went from 11.08% (August 1979) to 18.63% (October 1981).

States, 2006-12 bust (FHFA): Florida -44.7%, California -41.0%, Arizona -46.0%, Nevada -55.7%, Texas only -4.2% (2009-11). Q3 2026 vs each state's latest peak: Florida -0.3%, California -0.4%.

Jobs and loans: unemployment peaked at 10% in October 2009 (now 4%). Delinquency on single-family mortgages at banks peaked at 11.48% in early 2010; Q3 2026 1.81%, median since 1991 2.33%.

### Limits
- Before 1953 the series is annual, so falls inside a year are smoothed; the 1890s and 1930s depths are likely understated. Pre-1953 sources (Grebler and others) are thinner than today's repeat-sales index.
- National averages hide local crashes: the FHFA state indexes show 41-56% falls in Sun Belt states in 2006-12 while Texas fell about 4%. Small-sample states (Nevada) jump around quarter to quarter, so we don't read their latest quarter.
- Case-Shiller is published with a two-month lag; September 2026 is the latest month.

### Sources
- Robert J. Shiller, US home price data for *Irrational Exuberance* Fig. 3.1: http://www.econ.yale.edu/~shiller/data.htm
- S&P Cotality Case-Shiller US National Home Price Index via FRED: https://fred.stlouisfed.org/series/CSUSHPISA
- FHFA House Price Index by state via FRED (e.g. https://fred.stlouisfed.org/series/FLSTHPI)
- Delinquency rate on single-family residential mortgages, all commercial banks: https://fred.stlouisfed.org/series/DRSFRMACBS

### Cite as
MKViz, "Every US Housing Crash Since 1890, Before and After Inflation," research note, December 2026, https://mkviz.com/housing-market-crash-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## housing-crashes

Data: [housing-crashes.csv](housing-crashes.csv) · settings: [housing-crashes.json](housing-crashes.json)

![housing-crashes](housing-crashes.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## housing-real-paths

Data: [housing-real-paths.csv](housing-real-paths.csv) · settings: [housing-real-paths.json](housing-real-paths.json)

![housing-real-paths](housing-real-paths.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
