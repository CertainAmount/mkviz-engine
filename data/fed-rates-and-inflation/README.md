# [Do Fed Rate Hikes Lower Inflation? Slowly, and Fast Drops Cost Jobs](https://mkviz.com/fed-rates-and-inflation/)

# Do Fed rate hikes lower inflation? Core CPI after 11 hiking cycles

Post: /fed-rates-and-inflation/ (C1.2 long). Data through November 2026 CPI. MKViz calculation.

## Question
After the Fed's first hike in a cycle, what did core inflation do: did it keep rising, how long until it peaked, how long until it was back where it started, and what happened to jobs when it fell fast?

## Method
- Cycles: monthly effective fed funds rate (FEDFUNDS). First hike month = first month at least 0.25 point above the low before it; last hike month = top of the climb. Smaller sub-swings merged (1971, 1974-75, 1981-82). Eleven completed cycles since 1967 plus the one that began in September 2026 (decision Sept. 16; effective Sept. 17).
- Core CPI: CPILFESL (seasonally adjusted), 12-month change.
- Highest core: max within 48 months of the first hike, cut off the month before the next cycle's first hike (1977: 38 months; 1980: 30; 1983: 44). Counted as a peak only if 1 point or more above the first-hike level (design review: smaller moves are noise).
- Back: first month after the peak at or below the first-hike level, within 60 months.
- Fast decline: core down 3 points or more within 24 months after its high. Unemployment change (UNRATE) = highest in those 24 months minus the rate at the high. Recession (USREC = 1) in those 24 months.
- Groups: core above 3% at the first hike (reacting) vs near 2% (1994 2.8%, 1999 2.0%, 2004 1.9%, 2015 2.1%).
- Engine: `figure afterhike` (cycles, groups, --min-rise 1, window capped at next cycle).

## Results

| Cycle | First → last hike | Fed rate before → top | Core at first hike | Highest (months) | Rise, pts | Back (months) | Fall in 2 yrs after high | Unemployment change then | Recession then |
|---|---|---|---|---|---|---|---|---|---|
| 1967 | 1967-11 → 1969-08 | 3.88 → 9.19 | 3.53 | 6.63 (36) | 3.1 | 48 | 3.85 | +0.2 | yes |
| 1972 | 1972-03 → 1974-07 | 3.30 → 12.92 | 3.32 | 11.86 (35) | 8.6 | not within 5 yrs | 5.78 | +0.9 | yes |
| 1977 | 1977-05 → 1980-04 | 4.73 → 17.61 | 6.32 | 13.60 (37) | 7.3 | not within 5 yrs | 5.13 (full 24 months; earlier 4.95 stopped a month short) | +2.0 | yes |
| 1980 | 1980-08 → 1981-06 | 9.03 → 19.10 | 11.83 | 12.17 (3) | 0.3 | (no peak) | 6.98 | +3.3 | yes |
| 1983 | 1983-03 → 1984-08 | 8.51 → 11.64 | 4.58 | 5.34 (15) | 0.8 | (no peak) | 1.40 | +0.3 | no |
| 1986 | 1986-12 → 1989-03 | 6.04 → 9.85 | 3.77 | 5.54 (45) | 1.8 | not within 5 yrs | 1.14 | +1.9 | yes |
| 1994 | 1994-02 → 1995-04 | 3.05 → 6.05 | 2.79 | 3.15 (14) | 0.4 | (no peak) | 0.72 | 0.0 | no |
| 1999 | 1999-06 → 2000-07 | 4.74 → 6.54 | 1.96 | 2.79 (20) | 0.8 | (no peak) | 0.99 | +1.8 | yes |
| 2004 | 2004-06 → 2007-02 | 1.00 → 5.26 | 1.87 | 2.93 (27) | 1.1 | 54 | 0.84 | +1.6 | yes |
| 2015 | 2015-12 → 2019-04 | 0.12 → 2.42 | 2.07 | 2.35 (47) | 0.3 | (no peak) | 1.17 | (COVID) | yes (2020) |
| 2022 | 2022-03 → 2023-08 | 0.08 → 5.33 | 6.48 | 6.62 (6) | 0.1 | (no peak) | 3.39 | +0.7 | no |
| 2026 | 2026-09 → (under way) | 3.75 top before → 4.25 top | 2.57 (Sep) | now 2.93 (Nov) | | | | | |

Counts:
- Core rose 1 point or more after the first hike: 5 of 11 (1967, 1972, 1977, 1986, 2004). Peak after the last hike: 4 (all but 2004), 35-45 months after the first hike.
- Not back to the first-hike level within five years: 3 (1972, 1977, 1986).
- Near-2% group: core within a point in 3 of 4; 2004 rose 1.1 points while the Fed was still raising.
- Fast declines (3+ points in 2 years after the high): 5 (1967, 1972, 1977, 1980, 2022); recession under way at some point from the high through two years in 4 (1967 only because the 1969-70 recession was ending in the peak month; counted from the month after, 3 of 5); 2022 the exception (unemployment +0.7).
- Since 1983 only (after the CPI stopped counting mortgage interest): the long climb appears once (1986).
- Dropped from the post after design review: "core higher a year after the first hike in 8 of 11" (only 3 rose more than half a point: 1967, 1983, 1999); "median 27 months to the highest point" (hides a split between ~6 months and 3+ years).

Now (November 2026): core 2.93% over 12 months (2.57% in September), 3.56% annualized over three months (3.41% Jun-Sep); headline 3.73%; unemployment 4.0%. Fed range 4% to 4.25% after Dec. 9 (12-0, "Inflation remains elevated"). Next decision Jan. 27, 2027.

### Price level, not rate (added 12-19)
- Core CPI index fell from the month before in 10 of 718 months since 1967; the 12-month change has never been negative since the series began in 1957.
- Level change January 2021 to November 2026: core +26.0%, food (CPIUFDSL) +30.5%. Since September 2022: core +14.3%, food +13.1%.
- Reading: falling inflation slows the climb in prices; it has not brought the level back down. This is why a reader's receipts lag the published rate.

### Definitions
- Inflation measure: core CPI (all items less food and energy), 12-month change. Other measures of the same thing: headline CPI (includes energy, swung by oil shocks in 1973, 1979, 2022), core PCE (the Fed's target measure, starts 1959, runs lower than CPI by a few tenths). We use core CPI because it is the number most readers see each month and it is free of energy swings that the Fed doesn't set; a PCE version would shift levels, not the pattern of which cycles climbed.
- Before 1983 the CPI-U priced homeowner costs with house prices and mortgage interest; from January 1983 it uses rental equivalence (BLS). Hikes therefore raised measured inflation directly before 1983. The BLS research series R-CPI-U-RS applies rental equivalence back to 1978 but is not used here; the post states the effect and checks the post-1983 cycles alone.
- Cycle dates use the monthly effective rate, not decision days.
- Re-scan: with these definitions every climb of the monthly funds rate since 1967 was rescanned: 11 cycles in. Merged as parts of a neighboring cycle: 1971 (Apr-Aug, into the pause before 1972), 1974 (Mar-Jul, inside 1972-74), 1975 (Jun-Sep, a short rebound), 1981 (Apr-Jun, inside 1980-81), 1982 (Jan-Apr, a rebound during Volcker's easing). Left out: 1958-59 and 1961-66, before the Fed steered by the funds rate; both started with core near 2% and core stayed within a point, so adding them would strengthen the near-2% pattern, not change it.

## Tests
- Peak threshold 0.5 instead of 1.0: adds 1983 and 1999 as peaks (both at 15-20 months, during or just after the hiking). Pattern (long climbs only in the reacting group, 1967-1986) holds.
- Window not capped at the next cycle: 1977 highest moves to 13.6% at 37 months (same); 1980 unchanged.
- Recession measured from the first hike (36 months) instead of the fall window: 1967, 1972, 1977, 1980, 1999 yes; the fast-fall count with recession stays 4 of 5.

## Limits
Eleven cycles; 1970s oil shocks and 1971-74 price controls; the Fed reacts to inflation, so these are not experiments; the cycle list is ours (sub-swings merged).

## Sources
- FRED: CPILFESL, CPIAUCSL, FEDFUNDS, UNRATE, USREC, DFEDTARU
- Federal Reserve, FOMC statement Dec. 9, 2026: https://www.federalreserve.gov/newsevents/pressreleases/monetary20261209a.htm
- Atlanta Fed, Bostic, Nov. 15, 2022 ("18 months to two years or more"): https://www.atlantafed.org/news-and-events/messages-from-president/2022/11/15/long-and-variable-lags-in-monetary-policy
- Bernanke and Blanchard (2023): https://www.brookings.edu/articles/what-caused-the-u-s-pandemic-era-inflation/
- BLS, owners' equivalent rent, 30 years: https://www.bls.gov/opub/btn/volume-2/owners-equivalent-rent-and-the-consumer-price-index-30-years-and-counting.htm
- Federal Reserve History, wage and price controls 1971: https://www.federalreservehistory.org/essays/gold-convertibility-ends

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## fed-hikes-inflation-peak

Data: [fed-hikes-inflation-peak.csv](fed-hikes-inflation-peak.csv) · settings: [fed-hikes-inflation-peak.json](fed-hikes-inflation-peak.json)

![fed-hikes-inflation-peak](fed-hikes-inflation-peak.svg)

```
./engine/target/release/mkviz-engine figure afterhike data/series/fred_CPILFESL.csv --csv-out data/content/figures/fed-hikes-inflation-peak.csv --cycles '1967-11|1969-08;1972-03|1974-07;1977-05|1980-04;1980-08|1981-06;1983-03|1984-08;1986-12|1989-03;1994-02|1995-04;1999-06|2000-07;2004-06|2007-02;2015-12|2019-04;2022-03|2023-08;2026-09|' --groups 'Core inflation above 3% at the first hike|1967,1972,1977,1980,1983,1986,2022;Near 2% at the first hike|1994,1999,2004,2015,2026' --title 'Core inflation after each first Fed hike, 1967-2026' --out fed-hikes-inflation-peak.svg
```
