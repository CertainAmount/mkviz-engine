# [Forecasts Are a Coin Flip. Will Mortgage Rates Go Down in 2027?](https://mkviz.com/will-mortgage-rates-go-down/)

## Research note

**Question.** Will the 30-year mortgage rate go down over the next year, and how much weight can a reader put on the forecasts that say so?

**Short answer.** The 30-year rate was 7.21% in the week of Nov. 25, 2026, against 6.23% a year earlier. The Philadelphia Fed's Survey of Professional Forecasters (Nov. 16, 2026) puts the 10-year Treasury yield, the base under mortgage rates, at 5.00% this quarter and 4.78% a year from now: a 0.22 points-point fall. Since 1992 that survey's one-year forecast got the direction of the 10-year yield right 65 times in 134; of 109 forecasts that it would rise, it fell 60 times. Counting one survey a year (fourth-quarter surveys, the ones the chart draws) so the windows don't overlap, it was right 16 of 33 times. The median miss, 0.77 points point, is more than three times the fall forecast now. After each first Fed hike that followed a run of cuts since 1994, the 30-year rate was higher a year later in four of six (exceptions 1997 and 2004); across all weeks since 1971 it was higher a year later 40% of the time.

### Definitions
- Forecast: the median forecast in the Survey of Professional Forecasters (Philadelphia Fed) for the quarterly average 10-year Treasury constant-maturity yield. TBOND2 is the forecasters' estimate for the quarter in which the survey is taken (the survey runs in the middle month of the quarter, so part of that quarter is known); TBOND6 is the forecast four quarters later.
- Direction call: up if TBOND6 > TBOND2, down if lower; two surveys with equal values are left out of the direction count.
- Outcome: the actual quarterly average of daily DGS10 in the survey quarter and four quarters later. A call is right when the actual average moved the way the forecast did. Miss: TBOND6 minus the actual average four quarters later, in points.
- Overlap: surveys are quarterly and each looks a year ahead, so neighboring forecasts share most of their window and are not independent. The engine's `--quarter n` keeps one survey a year; every choice of quarter gives about half right (Q1 17 of 33, Q2 17 of 34, Q3 15 of 34, Q4 16 of 33).
- Mortgage rate: Freddie Mac's weekly 30-year fixed average (FRED MORTGAGE30US). The SPF does not forecast mortgage rates; the 30-year rate is the 10-year yield plus a gap that has its own swings (see the [gap note](https://mkviz.com/mortgage-rates-treasury-gap/)).
- First hike: the first increase in the Fed's target after any run of cuts, 1989 onward (engine `cycles` on DFEDTAR/DFEDTARU): Feb. 4, 1994; March 25, 1997; June 30, 1999; June 30, 2004; Dec. 16, 2015; March 16, 2022. The first draft left out 1997 (after the 0.75-point 1995-96 cuts) while keeping 1999 (after the 0.75-point 1998 cuts); the claim check caught the inconsistency and both are in. The Sept. 16, 2026 hike (effective Sept. 17) has no year after it yet.
- Re-scan: all 140 SPF surveys from 1992 Q1 to 2026 Q4 have both TBOND2 and TBOND6. 136 have an outcome (the last, 2025 Q4, is scored against a 2026 Q4 that is not finished: see Limits); the four 2026 surveys do not yet. Of the 136, two called no change, so 134 are in the direction count. The TBOND series starts in 1992; no survey was dropped for its value.

### Data
- Philadelphia Fed SPF, median forecasts, TBOND (10-year Treasury), file median_tbond_level.xlsx, downloaded Nov. 30, 2026 → `data/macro/spf_tbond_median.csv`.
- 10-year Treasury yield, daily (FRED DGS10), through Nov. 24, 2026.
- Freddie Mac PMMS 30-year fixed, weekly since April 1971 (FRED MORTGAGE30US), through Nov. 25, 2026.

### Method

```
./engine/target/release/mkviz-engine forecasts data/macro/fred_DGS10.csv --file data/macro/spf_tbond_median.csv --now tbond2 --ahead-col tbond6 --ahead 4
./engine/target/release/mkviz-engine forecasts data/macro/fred_DGS10.csv --file data/macro/spf_tbond_median.csv --now tbond2 --ahead-col tbond6 --ahead 4 --quarter 4
./engine/target/release/mkviz-engine figure hedgehog data/macro/fred_DGS10.csv --file data/macro/spf_tbond_median.csv --now tbond2 --ahead-col tbond6 --ahead 4 --quarter 4 --from 1992-01-01 --latest-label "Forecast now: {v}" --out rate-forecasts.svg
./engine/target/release/mkviz-engine events data/macro/fred_MORTGAGE30US.csv --dates 1994-02-04,1997-03-25,1999-06-30,2004-06-30,2015-12-16,2022-03-16 --forward 91,182,365 --diff
./engine/target/release/mkviz-engine spells data/macro/fred_MORTGAGE30US.csv --minus data/macro/fred_DGS10.csv --minus-window 7 --threshold 2.2 --above
./engine/target/release/mkviz-engine payment --loan 400000 --rates 7.21,6.21
```

### Results

**Forecast record, one-year 10-year yield forecasts, surveys 1992 Q1 to 2025 Q4**

| Measure | Value |
|---|---|
| Surveys scored (direction called) | 134 |
| Direction right | 65 |
| Forecast up / fell instead | 109 / 60 |
| Forecast down / fell | 25 / 16 |
| One survey a year (Q4), right | 16 of 33 |
| Median miss, points | 0.77 points |
| Yield actually fell over the year | 77 of 136 |

Forecasters leaned toward rising yields through a 30-year fall in rates: 109 of 134 calls were "up". That lean explains most of the misses; it also means "always say down" would have scored better over this period (77 of 136), a period that may not repeat. The worst misses: the 2011 Q1-Q3 surveys (forecast about 4%, actual about 1.6-2.0% a year later) and 1993 Q4 (forecast 5.8%, actual 7.8% after the 1994 bond rout).

**Latest forecast (survey of Nov. 16, 2026):** 5.00% for 2026 Q4 (actual average so far about 5.06%), 4.78% for 2027 Q4. The forecast fall, 0.22 points point, is well inside the median miss.

**30-year mortgage rate after the first Fed hike of a cycle (change in points)**

| First hike | 3 months | 6 months | 1 year |
|---|---|---|---|
| Feb. 4, 1994 | +1.56 | +1.41 | +1.83 |
| March 25, 1997 | -0.39 | | -0.82 |
| June 30, 1999 | -0.01 | +0.35 | +0.45 |
| June 30, 2004 | -0.49 | -0.44 | -0.59 |
| Dec. 16, 2015 | -0.24 | -0.43 | +0.33 |
| March 16, 2022 | +1.62 | +1.86 | +2.26 |
| All weeks since 1971, share higher a year later | | | 40% |

Since the Sept. 17, 2026 hike the rate has gone from 6.95% to 7.21%.

**Gap over the 10-year:** 2.24 points points in the week of Nov. 25. Stretches at or above 2.2 points before 2022 lasted at most about four months (2008-09, 2020); the one from March 2022 lasted until September 2025.

**Payment arithmetic:** a 400,000-dollar 30-year loan costs $2,717.86 a month at 7.21% and $2,452.47 at 6.21%.

**Other forecasts (reported):** Fannie Mae's November 12, 2026 outlook has the 30-year rate averaging about 7.2% in 2027 (its October outlook said 7.5%); the MBA's October forecast has it at 7.1-7.2%; the lowest in The Mortgage Reports' roundup is Goldman Sachs at 6.4%. The spread, about 0.8 point, is about one typical miss of the SPF year-ahead forecast. Those are mortgage-rate forecasts; we score only the SPF because it has a public record back to 1992 in one file.

### Update, Dec. 22, 2026: projections two and three years out

**Question.** Readers searching "interest rate projections for the next 5 years" and "will mortgage rates go down in the next 5 years" find the Fed's own projections and multi-year forecasts. How have those done two and three years out?

**Definitions.**
- Fed projection: the median of FOMC participants' projections of the federal funds rate at the end of each year, from the Summary of Economic Projections (Table 1, memo line), December releases only (one a year, so windows don't overlap). Medians have been published since late 2015, so the December releases from 2015 to 2025 are the full set: 11.
- Actual: the midpoint of the Fed's target range on the last day with data in the target year (FRED DFEDTARU and DFEDTARL). 2026 counts as settled: the Dec. 9 decision was the year's last scheduled meeting and the series has values after it (Dec. 16).
- Forecasters' multi-year forecast: the Survey of Professional Forecasters median for the 10-year Treasury yield's annual average, columns TBONDC (two years ahead) and TBONDD (three years ahead), fourth-quarter surveys. Those columns start in 2009, so the three-year set is the 14 fourth-quarter surveys from 2009 to 2022 (target years 2012-2025).
- Call and outcome: the projection for the target year minus the same release's value for its own year; the actual value in the target year minus the actual value in the release year; moves within 0.125 point count as no change. Miss: projection minus actual.
- Re-scan: every December SEP from 2015 to 2026 was read from federalreserve.gov (fomcprojtabl pages); none dropped. Every fourth-quarter SPF survey with TBONDC/TBONDD values was kept.

**Data.** `data/macro/fomc_sep_fedfunds_median.csv` (made, year, value; 2015-2026 December releases), `data/macro/spf_tbond_annual_q4.csv` (fourth-quarter surveys, TBONDA-TBONDD), FRED DFEDTARU/DFEDTARL through Dec. 16, 2026, DGS10 through Dec. 17, 2026.

**Method (engine `projections`, new this update).**

```
./engine/target/release/mkviz-engine projections data/macro/fred_DFEDTARU.csv --lower data/macro/fred_DFEDTARL.csv --file data/macro/fomc_sep_fedfunds_median.csv
./engine/target/release/mkviz-engine projections data/macro/fred_DGS10.csv --actual avg --file data/macro/spf_tbond_annual_q4.csv
./engine/target/release/mkviz-engine figure projected data/macro/fred_DFEDTARU.csv --lower data/macro/fred_DFEDTARL.csv --file data/macro/fomc_sep_fedfunds_median.csv --headline "Three years out, off by 2.3 points (median)" --out fed-projected-paths.svg
```

**Results.**

| Years ahead | Fed's rate projection: median miss | Fed: direction right | Forecasters' 10-year: median miss | Forecasters: direction right |
|---|---|---|---|---|
| 1 | 0.28 points | 7 of 9 | 0.48 (annual average; 0.84 by the quarter measure above) | 19 of 28 |
| 2 | 1.05 points | 6 of 9 | 1.13 points | 6 of 13 |
| 3 | 2.28 points | 6 of 8 | 1.55 points | 7 of 14 |

- The miss roughly doubles with each extra year for the Fed's projections. The biggest: December 2021 projected 2.1% for the end of 2024 (actual 4.375%); December 2020 projected 0.1% for the end of 2023 (actual 5.375%); December 2017 and 2018 projected 3.1% for 2020 and 2021 (actual 0.125%).
- December 2025 projected 3.4% for the end of 2026; the year ended at 4.125% after hikes in September and December, the wrong direction.
- All 14 three-year forecasts of the 10-year yield called a rise; 7 came true. The same upward lean as the one-year record.
- December 2026 projections: +4.6% (2027), +4.1% (2028), +3.6% (2029), longer run +3.4%; September 2026 had +4.1% for 2027. Forecasters (Nov. 16, 2026): 10-year average +4.88% (2027), +4.59% (2028), +4.46% (2029).
- Mortgage arithmetic: the 2029 10-year forecast plus the median gap since 1971 gives about +6.1%; plus this week's gap, about +6.7%. A three-year forecast's median miss (1.55 points point) on a 400,000-dollar loan at 7.21% moves the payment by about $406 down or $432 up a month.

**Limits.** Eleven December releases and 14 surveys are small sets; 2015-2025 includes a pandemic and the fastest hiking run since the 1980s, both of which made multi-year projections look worse than in a calm decade. The Fed's medians are not a policy commitment; each participant projects under their own view of appropriate policy. The SPF's multi-year columns are annual averages, not year-end values, so they aren't directly comparable with the Fed's year-end projections.

**Sources.** Federal Reserve, Summary of Economic Projections, December releases 2015-2026 (e.g. https://www.federalreserve.gov/monetarypolicy/fomcprojtabl20261209.htm, https://www.federalreserve.gov/monetarypolicy/fomcprojtabl20251210.htm); Philadelphia Fed SPF median TBOND file (TBONDA-TBONDD); FRED DFEDTARU, DFEDTARL, DGS10.

### Limits
- The SPF forecasts the 10-year yield, not mortgage rates; the gap can move the mortgage rate on its own.
- Survey medians, not any one forecaster; individual forecasters can do better or worse.
- 1992-2025 was mostly a long fall in rates. Forecasters' upward lean cost them in that period; in a period of rising rates the same lean would have looked better.
- Six first hikes is a tiny sample; the 1994 and 2022 hikes came with fast inflation-driven selloffs.
- The 2025 Q4 survey's outcome quarter (2026 Q4) is not finished; its average uses October 1 to Nov. 24.

### Sources
- Philadelphia Fed, Survey of Professional Forecasters, median TBOND: https://www.philadelphiafed.org/surveys-and-data/real-time-data-research/survey-of-professional-forecasters
- Philadelphia Fed, Fourth Quarter 2026 Survey of Professional Forecasters: https://www.philadelphiafed.org/surveys-and-data/real-time-data-research/spf-q4-2026
- Freddie Mac via FRED, MORTGAGE30US: https://fred.stlouisfed.org/series/MORTGAGE30US
- Federal Reserve via FRED, DGS10: https://fred.stlouisfed.org/series/DGS10
- The Mortgage Reports, Mortgage rate forecast 2027: https://themortgagereports.com/136044/mortgage-rate-forecast-2027
- Florida Realtors, Fannie Mae raises 2027 mortgage rate forecast (October 2026): https://www.floridarealtors.org/news-media/news-articles/2026/10/fannie-mae-raises-2027-mortgage-rate-forecast
- St. Louis Fed, Revisiting Professional Forecasters' Past Performance (December 2025): https://www.stlouisfed.org/on-the-economy/2025/dec/professional-forecasters-past-performance-outlook-2026

### Builds on and leads to
- Builds on [Will mortgage rates ever get back to 3%?](https://mkviz.com/mortgage-rates-back-to-3-percent/), [How do Fed rate cuts affect mortgage rates?](https://mkviz.com/fed-rate-cut-mortgage-rates/) and the [mortgage rate history page](https://mkviz.com/mortgage-rates-history/).
- Open: the same scoring for MBA and Fannie Mae mortgage-rate forecasts if their past releases can be collected; forecast record split by rising and falling decades.

### Cite
MKViz (2026). *Will mortgage rates go down? Every one-year Treasury forecast since 1992, scored.* https://mkviz.com/will-mortgage-rates-go-down/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/will-mortgage-rates-go-down

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## rate-forecast-hits

Data: [rate-forecast-hits.csv](rate-forecast-hits.csv) · settings: [rate-forecast-hits.json](rate-forecast-hits.json)

![rate-forecast-hits](rate-forecast-hits.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## rate-forecasts

Data: [rate-forecasts.csv](rate-forecasts.csv) · settings: [rate-forecasts.json](rate-forecasts.json)

![rate-forecasts](rate-forecasts.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## fed-projected-paths

Data: [fed-projected-paths.csv](fed-projected-paths.csv) · settings: [fed-projected-paths.json](fed-projected-paths.json)

![fed-projected-paths](fed-projected-paths.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
