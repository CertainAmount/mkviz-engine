# [Mortgage Rates History Since 1971 and the Last 10 Years: Is 7% High?](https://mkviz.com/mortgage-rates-history/)

## Research note

**Question.** Where does this week's 30-year mortgage rate sit in its history since 1971, and where does its gap over the 10-year Treasury sit?

**Short answer.** The rate, 7.21%, is close to its median week since April 1971 (7.22%), but higher than 95% of weeks since 2000 (median 5.26%): the long-run middle is pulled up by the 1980s. The gap over the 10-year Treasury, 2.21 points points, is wider than in 85% of weeks, and the 2020s have had the widest median gap of any decade in the data.

### Data
- Freddie Mac Primary Mortgage Market Survey, 30-year fixed, weekly since April 2, 1971 (FRED: MORTGAGE30US), through Nov. 12, 2026.
- 10-year Treasury constant-maturity yield, daily (Federal Reserve H.15 via FRED: DGS10), through Nov. 12, 2026.

### Method
- Gap = the weekly mortgage rate minus the 10-year yield averaged over the seven days before the Thursday release, the week Freddie Mac's survey covers (https://www.freddiemac.com/pmms/about-pmms). Changed Nov. 14, 2026 from the release-day close, which counted Treasury moves after the survey closed as changes in the gap; the long-run median was 1.67 points either way.
- Position = the share of all weekly observations since April 1971 (and, separately, since January 2000) below this week's value; median and the 10th and 90th percentiles over the same weeks.
- Decade medians are taken over the weekly gaps in each calendar decade (the 2020s run through Nov. 12, 2026).
- Yearly table (added Nov. 25, 2026): for each calendar year, the mean, lowest and highest weekly rate, and the mean of the weekly gaps defined above. 1971 starts in April; 2026 runs to the latest week.
- The cost of the gap above its median is the monthly principal and interest on a $400,000, 30-year loan at this week's rate minus the gap's excess over its median (0.54 points points). The loan size is illustrative.

```
./engine/target/release/mkviz-engine position data/macro/fred_MORTGAGE30US.csv --minus data/macro/fred_DGS10.csv --minus-window 7
./engine/target/release/mkviz-engine position data/macro/fred_MORTGAGE30US.csv
./engine/target/release/mkviz-engine figure tracker data/macro/fred_MORTGAGE30US.csv --minus data/macro/fred_DGS10.csv --minus-window 7 --suffix " pt" --years 1980,2008,2022 --mid 0.5 --out mortgage-gap-history.svg
./engine/target/release/mkviz-engine figure tracker data/macro/fred_MORTGAGE30US.csv --suffix % --years 1981,low:2021 --mid 0.5 --out mortgage-rate-history.svg
./engine/target/release/mkviz-engine yearly data/macro/fred_MORTGAGE30US.csv --minus data/macro/fred_DGS10.csv --minus-window 7
```
(`yearly` was added to the engine for the yearly table.)

### Results

| Measure | This week | Median since 1971 | Middle 80% of weeks |
|---|---|---|---|
| 30-year mortgage rate | 7.21% | 7.22% | — |
| Gap over the 10-year Treasury | 2.21 points | 1.67 points | 1.24 points to 2.45 points |

Share of weeks below this week: rate 50% since 1971 and 95% since 2000; gap 85% since 1971 and 80% since 2000.

| Decade | Median weekly gap |
|---|---|
| 1970s (from April 1971) | 1.29 points |
| 1980s | 1.92 points |
| 1990s | 1.41 points |
| 2000s | 1.79 points |
| 2010s | 1.69 points |
| 2020s (to Nov. 2026) | 2.33 points |

On a $400,000 loan, this week's rate means $2,717.86 a month in principal and interest; at the median gap it would be $2,572, a difference of $146.

By year (table on the page): over the last ten full years (2016-2025) the yearly average ranged from 2.96% (2021) to 6.81% (2023). The widest yearly average gaps were 1982 (3.05 points), 2023 (2.85 points) and 1981 (2.75 points).

The 10-year minus 2-year Treasury spread (FRED: T10Y2Y, daily since 1976) has had a median of 0.37 points point in the 2020s, the lowest of any decade in that series (2010s: 1.45; 2000s: 1.38).

- Last twenty years (from Dec. 7, 2006, engine `position data/macro/fred_MORTGAGE30US.csv --from 2006-12-04`): weekly low 2.65% (Jan. 7, 2021), high 7.79% (Oct. 26, 2023), median 4.46%; this week tops 98% of those weeks (added Dec. 10, 2026, for the GSC query 'interest rates over the last 20 years', ranked 7.7).
- Since 2000, yearly averages (engine `yearly`): lowest 2.96% in 2021, highest 8.05% in 2000 (GSC query 'interest rates by year since 2000', ranked 4.5).

### Limits
- Freddie Mac's rate is a weekly survey average for borrowers with strong credit and 20% down, not a quote; points and fees vary.
- The 10-year yield is a convention: mortgages are repaid or refinanced well before 30 years, so lenders price them off medium-term yields. The gap therefore also moves with the shape of the yield curve.
- The cost example holds the 10-year yield fixed and changes only the gap.

### Sources
- Freddie Mac via FRED, 30-Year Fixed Rate Mortgage Average (MORTGAGE30US): https://fred.stlouisfed.org/series/MORTGAGE30US
- Federal Reserve via FRED, 10-Year Treasury Constant Maturity (DGS10): https://fred.stlouisfed.org/series/DGS10
- Federal Reserve via FRED, 10-Year minus 2-Year Treasury spread (T10Y2Y): https://fred.stlouisfed.org/series/T10Y2Y
- Federal Reserve Bank of Boston, Why Mortgage Rates Exceed Treasury Yields (May 2026): https://www.bostonfed.org/publications/current-policy-perspectives/2026/why-mortgage-rates-exceed-treasury-yields.aspx

### Builds on and leads to
- Builds on [the mortgage gap note](https://mkviz.com/mortgage-rates-treasury-gap/), which splits this fall's rise into Treasury and gap and lists every stretch of wide gaps since 1971.
- This page is updated each week after Freddie Mac's Thursday release. Open: add the yield curve's slope as a second explanation of the gap.

### Cite
MKViz (2026). *Mortgage rates history since 1971: the rate and its gap over Treasuries.* https://mkviz.com/mortgage-rates-history/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/mortgage-rates-history

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## mortgage-rate-recent

Data: [mortgage-rate-recent.csv](mortgage-rate-recent.csv) · settings: [mortgage-rate-recent.json](mortgage-rate-recent.json)

![mortgage-rate-recent](mortgage-rate-recent.svg)

```
./engine/target/release/mkviz-engine figure recent data/series/fred_MORTGAGE30US.csv --title '30-year mortgage rate, last 12 months' --weeks 53 --out mortgage-rate-recent.svg
```

## mortgage-rate-history

Data: [mortgage-rate-history.csv](mortgage-rate-history.csv) · settings: [mortgage-rate-history.json](mortgage-rate-history.json)

![mortgage-rate-history](mortgage-rate-history.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_MORTGAGE30US.csv --mid 0.5 --suffix '%' --title '30-year mortgage rate since 1971' --years 1981,low:2021 --out mortgage-rate-history.svg
```

## mortgage-last-10-years

Data: [mortgage-last-10-years.csv](mortgage-last-10-years.csv) · settings: [mortgage-last-10-years.json](mortgage-last-10-years.json)

![mortgage-last-10-years](mortgage-last-10-years.svg)

```
./engine/target/release/mkviz-engine figure recent data/series/fred_MORTGAGE30US.csv --decimals 2 --suffix '%' --title '30-year fixed mortgage rate, every week of the last ten years' --weeks 522 --to 2026-12-03 --out mortgage-last-10-years.svg
```

## mortgage-windows

Data: [mortgage-windows.csv](mortgage-windows.csv) · settings: [mortgage-windows.json](mortgage-windows.json)

![mortgage-windows](mortgage-windows.svg)

```
./engine/target/release/mkviz-engine figure windows data/series/fred_MORTGAGE30US.csv --now-label 'This week, 7.21%' --title '30-year mortgage rate over the last 5, 10 and 20 years' --years 5,10,20 --out mortgage-windows.svg
```

## mortgage-locked

Data: [mortgage-locked.csv](mortgage-locked.csv) · settings: [mortgage-locked.json](mortgage-locked.json)

![mortgage-locked](mortgage-locked.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## rates-10y-lines

Data: [rates-10y-lines.csv](rates-10y-lines.csv) · settings: [rates-10y-lines.json](rates-10y-lines.json)

![rates-10y-lines](rates-10y-lines.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_MORTGAGE30US.csv --from 2016-12-01 --name '30-year mortgage' --series 'data/series/fred_DGS10.csv|10-year Treasury;data/series/fred_DFF.csv|Fed funds;data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv|12-month CD' --title 'Borrowing vs. saving rates, 2016-2026' --to 2026-12-03 --out rates-10y-lines.svg
```

## mortgage-gap-history

Data: [mortgage-gap-history.csv](mortgage-gap-history.csv) · settings: [mortgage-gap-history.json](mortgage-gap-history.json)

![mortgage-gap-history](mortgage-gap-history.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_MORTGAGE30US.csv --mid 0.5 --minus data/series/fred_DGS10.csv --minus-window 7 --suffix ' pt' --title 'Markup of the 30-year rate over the 10-year Treasury' --years 1980,2008,2022 --out mortgage-gap-history.svg
```
