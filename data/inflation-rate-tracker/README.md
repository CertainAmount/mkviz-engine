# [Current Inflation Rate: Tracker, Calculator, History Since 1948](https://mkviz.com/inflation-rate-tracker/)

## Research note

**Question.** What is the US inflation rate right now, is it going up or down, where does it sit against every month since 1948, what was it each year, and how much have prices risen since a given year?

**Short answer.** Prices rose 3.7% in the year to November 2026, the first official 12-month rate since September (October 2026 had none, because October 2025 was never surveyed). Over the last three months they rose at a 3.7% yearly pace, the same as the yearly rate, after running far faster in the fall. Core prices, without food and energy, rose 2.9%, up from 2.6% in September; about a tenth of a point of that is an echo of the October 2025 rent hold, which lifts every yearly rate from November 2026 through March 2027. Energy fell 4.6% in November but is still 13.9% above a year earlier. The yearly rate is at or above 67% of months since 1948. Prices have about doubled since January 2000.

### Definitions
- **What we measure:** the 12-month change in the Consumer Price Index for All Urban Consumers (CPI-U), all items, not seasonally adjusted, the series behind the official headline rate. The three-month pace and the position since 1948 use the seasonally adjusted index (a three-month change without seasonal adjustment mixes in calendar swings); in November 2026 both round to the same yearly rate.
- **Other yardsticks:** core CPI (all items less food and energy); CPI-W, behind Social Security's raise; PCE prices (BEA), which the Fed targets. "Inflation by year" is given two ways because both are in use: December to December (what BLS reports as the year's inflation) and the annual average against the prior year's average (what many calculators show).
- Re-scan: every month since January 1948 enters the position; every year since 2000 enters the by-year table; no month is dropped. October 2025 is filled (see Method) wherever a calculation needs it.

### Data
- CPI-U all items, not seasonally adjusted, since January 1913 (FRED: CPIAUCNS; BLS: CUUR0000SA0), through November 2026, released Dec. 10, 2026.
- CPI-U all items, seasonally adjusted, since January 1947 (FRED: CPIAUCSL).
- CPI-U less food and energy, seasonally adjusted and not (FRED: CPILFESL, CPILFENS); CPI-U energy, seasonally adjusted and not (FRED: CPIENGSL, CPIENGNS).
- CPI-U shelter, seasonally adjusted (FRED: CUSR0000SAH1); shelter's relative importance in December 2025, +35.6% (BLS).
- October 2025 has no index: the 2025 federal shutdown stopped the price survey that month.

### Method
- Yearly rate = index this month / index in the same month a year earlier, minus 1.
- Missing month: October 2025 is filled with the geometric mean of September and November 2025 (the approximation BLS describes for missing CPI data) for the calculator, the annual average of 2025 and the history. How that fill and Treasury's TIPS rule did on every October since 1985 is below (October 2026: filling the missing month).
- Pace = the change over the last three months, compounded to a yearly rate, seasonally adjusted.
- Acceleration test: every month since January 1985 when the three-month pace ran at least 1 percentage point above the yearly rate, compared with the yearly rate 12 months later.
- Position = share of months since January 1948 with a yearly rate at or below this month's.
- Rent hold (new, engine `holdgap`): with no October 2025 rent survey, BLS held rent and owners' equivalent rent flat from September. We measure how far that left the shelter index low two ways: (a) the change from September to November 2025, +0.24%, against two typical months (median April-September 2025, +0.24% each), a shortfall of +0.25%; (b) the April 2026 jump, +0.61%, when the six-month rent panel caught up, against the typical month around it, an excess of +0.34%. Multiplied by shelter's weight, the lift to all-items yearly rates is +0.09% to +0.12% points; by shelter's share of core (about 44.6%), about +0.13% points for core. It applies to every yearly rate measured from a low month: November 2026 through March 2027.
- By year: December to December, and annual average over the prior year's average, not seasonally adjusted; 2026 runs December 2025 to November 2026.
- Cumulative: index in November 2026 / index in January of each year.
- Calculator: the not seasonally adjusted index since 1913, the series BLS's own calculator uses; October 2025 filled as above.

```
mkviz-engine position data/macro/fred_CPIAUCSL.csv --change 12 --fill-gaps --from 1948-01-01
mkviz-engine position data/macro/fred_CPILFESL.csv --change 12 --fill-gaps --from 1958-01-01
mkviz-engine accel data/macro/fred_CPIAUCSL.csv --short 3 --gap 0.01 --ahead 12 --from 1985-01-01 --fill-gaps
mkviz-engine accel data/macro/fred_CPILFESL.csv --short 3 --gap 0.01 --ahead 12 --from 1985-01-01 --fill-gaps
mkviz-engine holdgap data/macro/fred_CUSR0000SAH1.csv --hold 2025-10 --catch 2026-04 --weights "all=0.35625,core=0.4455"
mkviz-engine yearly data/macro/fred_CPIAUCNS.csv
mkviz-engine figure recent data/macro/fred_CPIAUCSL.csv --pct-change 12 --fill-gaps --weeks 34 --suffix % --decimals 1 --now "Nov" --out inflation-recent.svg
mkviz-engine figure tracker data/macro/fred_CPIAUCSL.csv --pct-change 12 --fill-gaps --suffix % --years 1980,2022 --out inflation-tracker.svg
mkviz-engine figure yearchange data/macro/fred_CPIAUCNS.csv --from 2000 --label-last 1 --decimals 1 --out inflation-by-year.svg
mkviz-engine figure hbars - --rows "<monthly shelter changes, Jul 2025-May 2026>" --line "0.24|Typical month before the gap" --highlight "Oct and Nov 2025, each" --unit % --out inflation-rent-hold.svg
mkviz-engine export data/macro/fred_CPIAUCNS.csv --fill-gaps --out cpi.json
```

### October 2026: filling the missing month
Merged here on 2026-12-11 from the former October inflation page (its address now redirects to this page).
1. **Midpoint (geometric mean).** October 2025 = √(September 2025 × November 2025), the approximation BLS describes for a missing month "if all parties agree."
2. **Prior 12-month trend.** October 2025 = September 2025 × (September 2025 ÷ September 2024)^(1/12), Treasury's fallback rule for inflation-protected securities (31 CFR 356, Appendix B); it reproduces Treasury's published TIPS index for October 2025, 325.604.
3. **Test.** For every October from 1985 to 2023 (39 years), treat the month as missing, fill it each way, and compare the resulting 12-month change ending the next October with the actual one. Error = filled-based change minus actual change, in percentage points.
4. **Correction.** Corrected estimate = this year's filled-based change minus the method's mean October error; range = minus the largest and smallest errors.

```
mkviz-engine gapfill data/macro/bls_CUUR0000SA0.csv --missing 2025-10 --from 1985-01-01
mkviz-engine gapfill data/macro/bls_CUUR0000SA0L1E.csv --missing 2025-10 --from 1985-01-01
```

| Index | Method | Oct. 2025 stand-in | Oct. 2026 change | Mean error | Median abs. error | Error range | Ran high | Corrected | Range after past errors |
|---|---|---|---|---|---|---|---|---|---|
| All items | Midpoint of Sept. and Nov. (BLS fact sheet) | 324.461 | 4.02% | 0.10 | 0.11 | -0.20 to 0.51 | 31 of 39 | 3.92% | 3.51% to 4.23% |
| All items | Prior 12-month trend (Treasury's TIPS rule) | 325.604 | 3.66% | -0.11 | 0.12 | -1.40 to 0.42 | 16 of 39 | 3.76% | 3.24% to 5.06% |
| Core | Midpoint of Sept. and Nov. (BLS fact sheet) | 330.614 | 2.81% | 0.13 | 0.12 | 0.00 to 0.29 | 39 of 39 | 2.69% | 2.53% to 2.81% |
| Core | Prior 12-month trend (Treasury's TIPS rule) | 331.625 | 2.50% | 0.12 | 0.13 | -0.25 to 0.36 | 33 of 39 | 2.39% | 2.14% to 2.75% |

The midpoint runs high in October because, before seasonal adjustment, prices tend to peak in October and level off in November. The page's October figure, 3.9%, uses the midpoint on the seasonally adjusted index.

### Results

| Measure, November 2026 | Value |
|---|---|
| Yearly rate, all items (official) | +3.7% |
| Monthly change, all items (seasonally adjusted) | -0.1% |
| Three-month pace, all items | +3.7% |
| Yearly rate, core | +2.9% |
| Yearly rate, core, September 2026 | +2.6% |
| Three-month pace, core | +3.6% |
| Yearly rate, energy | +13.9% |
| Monthly change, energy (seasonally adjusted) | -4.6% |
| Core minus the mid rent-hold lift | +2.8% |

This year the yearly rate ran from +2.4% in January to +4.2% in May, as energy prices jumped, then eased over the summer, rose again in the fall and slipped in November as gasoline fell.

Against every month since 1948: median +2.9%, highest +14.6% (March 1980), the 2022 peak +9.0% (June 2022). November 2026 is at or above +67% of months. Core's median since 1958 is +2.8%.

Acceleration since 1985: in 123 months the three-month pace ran a point or more above the yearly rate; the yearly rate was higher a year later in +60% of them. For core the same signal came in 22 months, followed by a higher yearly rate in +73%. Neither is firing in November: the all-items pace equals the yearly rate, and core's pace is less than a point above.

By year since 2000 (December to December / annual average): 2021 +7.0% / +4.7%, 2022 +6.5% / +8.0%, 2025 +2.7% / +2.7%; 2026 to November +3.7%. Full table on the page.

Last 12 months, yearly rate (unadjusted, as published) all items / core: November 2026 +3.7% / +2.9%; October 2026 none published (our estimate +3.9%, midpoint fill less its usual October bias); September +3.7% / +2.6%; May (the year's high) +4.2% / +2.9%; December 2025 +2.7% / +2.6%. Full table on the page.

What $100 of November 2025 spending costs in November 2026: energy $113.92, shelter $103.67, food $103.38, all items $103.68.

Cumulative to November 2026: since January 2000 +99.1%, 2010 +55.1%, 2020 +30.3%, 2025 +5.8%. Calculator check: $100 of January 2020 prices costs $130.26.

### Past test
The October fill was tested on every October from 1985 to 2023 (table above). The acceleration signal is a weak guide for all items, a little better than a coin flip, because a fast three-month pace driven by energy often reverses; November 2026 is a case: the fall's fast pace ended with gasoline's drop. For core it has been rarer and more reliable, but 22 months is a small sample and many fall in 2020-22. The rent-hold estimate has two independent reads (the shortfall and the catch-up) that agree within a tenth of a point of shelter.

### Limits
- The rent-hold lift is our estimate, not a BLS figure; it assumes shelter would have risen at its typical pace and treats weights as fixed.
- Seasonally adjusted and unadjusted yearly rates differ by a few hundredths of a point; the official headline uses the unadjusted index.
- The 2025 annual average includes the filled October.
- The CPI measures an average basket for urban consumers; a household's own rate depends on what it buys.
- The acceleration test counts overlapping months, so its cases are not independent.

### Sources
- Bureau of Labor Statistics via FRED: CPIAUCNS https://fred.stlouisfed.org/series/CPIAUCNS ; CPIAUCSL https://fred.stlouisfed.org/series/CPIAUCSL ; CPILFESL https://fred.stlouisfed.org/series/CPILFESL ; CPILFENS https://fred.stlouisfed.org/series/CPILFENS ; CPIENGSL https://fred.stlouisfed.org/series/CPIENGSL ; CPIENGNS https://fred.stlouisfed.org/series/CPIENGNS ; shelter CUSR0000SAH1 https://fred.stlouisfed.org/series/CUSR0000SAH1
- BLS, Consumer Price Index Summary, November 2026: https://www.bls.gov/news.release/cpi.nr0.htm
- BLS, Owners' equivalent rent and rent (relative importance): https://www.bls.gov/cpi/factsheets/owners-equivalent-rent-and-rent.htm
- BLS, Monthly Labor Review, Counterfactual imputation approaches for the housing component of the October 2025 CPI (May 2026): https://www.bls.gov/opub/mlr/2026/article/counterfactual-imputation-approaches-for-the-housing-component-of-the-october-2025-cpi.htm
- BLS, CPI release schedule: https://www.bls.gov/schedule/news_release/cpi.htm

### Builds on and leads to
- Builds on the October 2026 missing-month study (now part of this note; its page redirects here) and [core vs headline](https://mkviz.com/core-inflation/) (which one predicts better).
- Closes that study's open item: an all-items size for the rent-hold effect.
- Open: split the yearly rate into the parts that drove it (energy, food, shelter, other) with BLS relative importance weights; check in May 2027 that the lift drops out of the April 2027 rate.

### Cite
MKViz (2026). *US inflation rate tracker: the rate now, its pace, every month since 1948 and every year since 2000.* https://mkviz.com/inflation-rate-tracker/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/inflation-rate-tracker

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## inflation-recent

Data: [inflation-recent.csv](inflation-recent.csv) · settings: [inflation-recent.json](inflation-recent.json)

![inflation-recent](inflation-recent.svg)

```
./engine/target/release/mkviz-engine figure recent data/series/fred_CPIAUCSL.csv --decimals 1 --fill-gaps --now Nov --pct-change 12 --suffix '%' --weeks 34 --out inflation-recent.svg
```

## inflation-rent-hold

Data: [inflation-rent-hold.csv](inflation-rent-hold.csv) · settings: [inflation-rent-hold.json](inflation-rent-hold.json)

![inflation-rent-hold](inflation-rent-hold.svg)

```
./engine/target/release/mkviz-engine figure hbars - --highlight 'Oct and Nov 2025, each' --line '0.24|Typical month before the gap' --rows 'Jul 2025:0.23;Aug 2025:0.39;Sep 2025:0.21;Oct and Nov 2025, each:0.12;Dec 2025:0.38;Jan 2026:0.22;Feb 2026:0.23;Mar 2026:0.27;Apr 2026:0.61;May 2026:0.32' --title 'Monthly change in the shelter index' --unit '%' --out inflation-rent-hold.svg
```

## inflation-tracker

Data: [inflation-tracker.csv](inflation-tracker.csv) · settings: [inflation-tracker.json](inflation-tracker.json)

![inflation-tracker](inflation-tracker.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_CPIAUCSL.csv --fill-gaps --pct-change 12 --suffix '%' --years 1980,2022 --out inflation-tracker.svg
```

## inflation-by-year

Data: [inflation-by-year.csv](inflation-by-year.csv) · settings: [inflation-by-year.json](inflation-by-year.json)

![inflation-by-year](inflation-by-year.svg)

```
./engine/target/release/mkviz-engine figure yearchange data/series/fred_CPIAUCNS.csv --decimals 1 --from 2000 --label-last 1 --title 'Inflation by year, December to December' --out inflation-by-year.svg
```
