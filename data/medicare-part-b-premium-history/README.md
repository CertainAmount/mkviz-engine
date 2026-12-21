# [Medicare Part B Premium History by Year, and How Far Ahead You Can Plan It](https://mkviz.com/medicare-part-b-premium-history/)

## Research note

**Question.** How has the Medicare Part B standard premium changed every year since 1966, why does it rise faster than prices and Social Security raises, and how far ahead can it be planned?

**Short answer.** The standard premium is $209.40 a month in 2027, up $6.50 (+3.2%) from 2026. It started at $3 in July 1966. Since 1990 it has grown 7.3 times while consumer prices grew 2.6 times and a check raised by every COLA 2.7 times. By law the premium covers about a quarter of expected Part B cost per aged enrollee, so it follows Part B spending per person, not prices. The Medicare Trustees' own projections of it have been close: across 15 reports (2012-2026), the median miss five years ahead was $4.60 a month (+3.2%), and when off they were mostly too low.

### Definitions
- Premium: the standard monthly Part B premium paid by, or on behalf of, most enrollees (Medicare Trustees Report). It leaves out the income-related monthly adjustment amount, late-enrollment surcharges, and the hold-harmless reduction (most enrollees paid $96.40 in 2010-2011 and $104.90 in 2016, and about $4 more in 2017, rather than the standard premium).
- Years: through 1982 the premium ran for 12-month periods ending June 30 (dated by that year); 1983 covers July 1982 to December 1983; calendar years from 1984. 1989 includes the Medicare Catastrophic Coverage Act premium, repealed for 1990 (the 1990 fall is that repeal, not a cost cut).
- Share of cost: the premium as a percentage of Part B cost for aged enrollees (Trustees Report Table III.C2): 50% through the mid-1970s, then falling while increases were tied to Social Security raises (1972 law), 25% from the mid-1980s; the 1997 Balanced Budget Act fixed it at 25%.
- Projection: the "intermediate estimates" of the standard premium in Table V.E2 of each Trustees Report; made date = the report year (reports come out in spring or early summer). Horizon = target year minus report year. Miss = projected minus actual standard premium.
- Re-scan: every report from 2012 to 2026 was read (2010 and 2011 used a table layout our parser could not read and are left out; nothing else was dropped). Targets whose standard premium was changed by law after the report (2016, 2017: hold-harmless and the 2015 budget law) stay in the sample and are named in the results.

### Data
- `data/macro/medicare_partb_premium.csv`: 1967-1989 from the 2013 Trustees Report Table V.E2; 1990-2026 from the 2026 Report Table III.C2; 2027 from the CMS notice (Federal Register public inspection 2026-23601, Nov. 17, 2026).
- `data/macro/trustees_partb_premium_projections.csv`: each report's estimates, 2012-2026 (with the report year's actual premium as the base).
- CPI-U (FRED CPIAUCNS) annual averages, 2026 through November; COLAs from the [COLA note](https://mkviz.com/social-security-cola-history/).
- Income-related premiums: 2027 tiers from the CMS notice; beneficiaries affected, 2007-2035, Trustees Report 2026 Table V.E3; Part B enrollment 2025, Table II.B1 summary (63.4 million).

### Method

```
./engine/target/release/mkviz-engine projections data/macro/medicare_partb_premium.csv --annual --file data/macro/trustees_partb_premium_projections.csv --flat 0.01
./engine/target/release/mkviz-engine figure projected data/macro/medicare_partb_premium.csv --annual --file data/macro/trustees_partb_premium_projections.csv --unit usd --horizon 5 --headline "Five years out, off by $4.60 (median)" --out partb-trustees-paths.svg
./engine/target/release/mkviz-engine figure yearchange data/macro/medicare_partb_premium.csv --from 1991 --neg "Orange: premium fell" --notes "1996|1996: reset to 25%;2012|2012: more paid full rate;2016|2016: hold-harmless;2022|2022: drug cushion;2023|2023: unused;2026|2026: more care, higher fees" --out partb-yearly-change.svg
```
The counterfactual lines: 28.60 x CPI-U(year)/CPI-U(1990), with 2027 held at the 2026 level (2027 prices not known yet); and 28.60 x the product of (1 + COLA) for COLAs paid January 1991 through January 2027.

### Results

**Trustees' premium projections against the actual premium (reports 2012-2026)**

| Years ahead | Projections scored | Median miss, $ a month | Actual above projection |
|---|---|---|---|
| 1 | 15 | 0.30 | 2 |
| 2 | 14 | 6.50 | 7 |
| 3 | 13 | 5.90 | 8 |
| 4 | 12 | 3.00 | 7 |
| 5 | 11 | $4.60 | 8 |
| 9 | 7 | $8.70 | 6 |

- Biggest misses: the 2015 report's 2016 figure (159.30) and the 2016 report's 2017 figure (149.00) assumed the hold-harmless math before the 2015 budget law changed it (actual 121.80 and 134.00); the 2017 report's 2022 figure was 151.50 against 170.10 (the 2022 premium included a contingency for the Alzheimer's drug Aduhelm, and 2023 then fell); the 2024 report's 2026 figure was 186.90 against 202.90 (CMS attributes the 2026 rise to more use of services and higher payment rates, and says it would have been larger without the 2026 cut to skin substitute payments; Part B spending on skin substitutes went from $800 million in 2021 to $14.1 billion in 2025).
- The 2026 report's figure for 2027 was $209.50; the actual is $209.40.
- Leaving out targets 2016, 2017, 2022 and 2026, the five-year median miss is about 2.9% of the premium.
- 2026 report: 2028 $224.50, 2031 $272.10, 2035 $360.60.

**Why 2027 rises less (CMS notice, Table 3, aged enrollees, a month):** half of expected cost $395.30 (2026) to $415.86 (2027), up +5.2%; contingency margin $13.24 to $7.13; reserve ratio expected at +18.6% at the end of 2026 against a 17% normal target. Deductible $283 to $292, indexed to the aged actuarial rate since 2006 ($110 in 2005).

**Pattern since 1991:** the premium rose in 28 of 37 years (median change +5.6%), held flat in 1998, 2000, 2009, 2014, 2015 and 2018, and fell in 1996 (1995 amount set by the 1990 budget law above 25% of cost; HHS/Federal Register 1995), 2012 (spending below projection and fewer enrollees held harmless after the 2012 raise; CMS 2011) and 2023 (Aduhelm contingency unused; CMS 2022).

**Income cliff:** one dollar over the first 2027 line adds $83.70 a month, $1,004.40 a year.

**1990 premium carried forward:** actual $209.40 in 2027; with prices $72.91; with every COLA $76.25.

**Income-related premium (IRMAA):** 2027 starts above $112,000 of modified adjusted gross income (individual) or $224,000 (joint), from two years earlier; totals $293.10 to $711.80 a month. Beneficiaries paying it: 1.7 million (2007), 5.1 million (2025, about +8% of 63.4 million Part B enrollees), 6.1 million (2026), 6.6 million projected for 2027. The thresholds were not indexed to inflation from 2011 through 2019.

**Every year**

| Year | Standard premium $ | Change % |
|---|---|---|
| 1967 | 3.00 |  |
| 1968 | 4.00 | +33.3 |
| 1969 | 4.00 | +0.0 |
| 1970 | 4.00 | +0.0 |
| 1971 | 5.30 | +32.5 |
| 1972 | 5.60 | +5.7 |
| 1973 | 5.80 | +3.6 |
| 1974 | 6.30 | +8.6 |
| 1975 | 6.70 | +6.3 |
| 1976 | 6.70 | +0.0 |
| 1977 | 7.20 | +7.5 |
| 1978 | 7.70 | +6.9 |
| 1979 | 8.20 | +6.5 |
| 1980 | 8.70 | +6.1 |
| 1981 | 9.60 | +10.3 |
| 1982 | 11.00 | +14.6 |
| 1983 | 12.20 | +10.9 |
| 1984 | 14.60 | +19.7 |
| 1985 | 15.50 | +6.2 |
| 1986 | 15.50 | +0.0 |
| 1987 | 17.90 | +15.5 |
| 1988 | 24.80 | +38.5 |
| 1989 | 31.90 | +28.6 |
| 1990 | 28.60 | -10.3 |
| 1991 | 29.90 | +4.5 |
| 1992 | 31.80 | +6.4 |
| 1993 | 36.60 | +15.1 |
| 1994 | 41.10 | +12.3 |
| 1995 | 46.10 | +12.2 |
| 1996 | 42.50 | -7.8 |
| 1997 | 43.80 | +3.1 |
| 1998 | 43.80 | +0.0 |
| 1999 | 45.50 | +3.9 |
| 2000 | 45.50 | +0.0 |
| 2001 | 50.00 | +9.9 |
| 2002 | 54.00 | +8.0 |
| 2003 | 58.70 | +8.7 |
| 2004 | 66.60 | +13.5 |
| 2005 | 78.20 | +17.4 |
| 2006 | 88.50 | +13.2 |
| 2007 | 93.50 | +5.6 |
| 2008 | 96.40 | +3.1 |
| 2009 | 96.40 | +0.0 |
| 2010 | 110.50 | +14.6 |
| 2011 | 115.40 | +4.4 |
| 2012 | 99.90 | -13.4 |
| 2013 | 104.90 | +5.0 |
| 2014 | 104.90 | +0.0 |
| 2015 | 104.90 | +0.0 |
| 2016 | 121.80 | +16.1 |
| 2017 | 134.00 | +10.0 |
| 2018 | 134.00 | +0.0 |
| 2019 | 135.50 | +1.1 |
| 2020 | 144.60 | +6.7 |
| 2021 | 148.50 | +2.7 |
| 2022 | 170.10 | +14.5 |
| 2023 | 164.90 | -3.1 |
| 2024 | 174.70 | +5.9 |
| 2025 | 185.00 | +5.9 |
| 2026 | 202.90 | +9.7 |
| 2027 | 209.40 | +3.2 |

### Limits
- The standard premium is not what everyone pays: hold-harmless enrollees paid less in 2010-2011 and 2016-2017; high-income enrollees pay more; Medicaid pays for low-income enrollees.
- Trustees' projections are made under current law; laws changed the outcome in 2016 and 2017, and one-off events (Aduhelm, skin substitutes) moved others. Fifteen reports is a small set, and the horizons overlap.
- The price comparison uses CPI-U, not a price index for older people; 2027 prices are held at 2026.
- 1967-1983 premiums are for periods ending June 30, so the yearly changes before 1984 are not calendar-year changes.

### Sources
- Medicare Trustees Report 2026, Tables III.C2, V.E2, V.E3: https://www.cms.gov/oact/tr/2026
- Medicare Trustees Reports 2012-2025 (Table V.E2), e.g. https://www.cms.gov/Research-Statistics-Data-and-Systems/Statistics-Trends-and-Reports/ReportsTrustFunds/Downloads/TR2013.pdf, https://www.cms.gov/files/document/2022-medicare-trustees-report.pdf
- CMS fact sheets: 2026 premium https://www.cms.gov/newsroom/fact-sheets/2026-medicare-parts-b-premiums-deductibles ; 2023 premium https://www.cms.gov/newsroom/fact-sheets/2023-medicare-parts-b-premiums-and-deductibles-2023-medicare-part-d-income-related-monthly ; 2012 premium https://www.cms.gov/newsroom/fact-sheets/medicare-premiums-and-deductibles-2012
- 1996 premium notice: https://govinfo.gov/content/pkg/FR-1995-10-16/html/95-25519.htm ; CRS R40082 https://www.everycrsreport.com/files/20200506_R40082_cbf32dfb9657c351abdba8bedd68c0e2750c06ea.html
- SSA, income-related premiums (two-year lookback): https://www.ssa.gov/benefits/medicare/medicare-premiums.html
- CMS, 2027 Part B premium notice (Federal Register public inspection 2026-23601): https://public-inspection.federalregister.gov/2026-23601.pdf
- BLS CPI-U via FRED (CPIAUCNS): https://fred.stlouisfed.org/series/CPIAUCNS

### Builds on and leads to
- Builds on [Social Security COLA history](https://mkviz.com/social-security-cola-history/) (premium share of the check) and the projection scoring in [Will mortgage rates go down?](https://mkviz.com/will-mortgage-rates-go-down/) (the same engine command).

### Cite
MKViz (2026). *Medicare Part B premium history: every year since 1966, and how close the Trustees' projections came.* https://mkviz.com/medicare-part-b-premium-history/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/medicare-part-b-premium-history

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## partb-trustees-paths

Data: [partb-trustees-paths.csv](partb-trustees-paths.csv) · settings: [partb-trustees-paths.json](partb-trustees-paths.json)

![partb-trustees-paths](partb-trustees-paths.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## partb-yearly-change

Data: [partb-yearly-change.csv](partb-yearly-change.csv) · settings: [partb-yearly-change.json](partb-yearly-change.json)

![partb-yearly-change](partb-yearly-change.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
