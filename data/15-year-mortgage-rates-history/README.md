# [15-Year Mortgage Rates History: Why the 30-Year Gap Is So Wide](https://mkviz.com/15-year-mortgage-rates-history/)

# 15-year mortgage rates history since 1991 and the gap with the 30-year

Research note for https://mkviz.com/15-year-mortgage-rates-history/ (first published Dec. 17, 2026).

## Question
How have 15-year fixed mortgage rates moved since 1991, and is the 15-year discount to the 30-year set by the rate level (a common claim: wider when rates are high) or by something else?

## Data
- Freddie Mac Primary Mortgage Market Survey (PMMS), weekly, via FRED: 30-year fixed (MORTGAGE30US, from 1971) and 15-year fixed (MORTGAGE15US, from Aug. 30, 1991), through Dec. 10, 2026. 1,842 weeks with both.
- Points and fees paid, 30-year (MORTPTS30US) and 15-year (MORTPTS15US), weekly to Nov. 10, 2022 (discontinued with the Nov. 2022 method change).
- FHFA, Fannie Mae and Freddie Mac Single-Family Guarantee Fees in 2013 (https://www.fhfa.gov/document/d/sfgf/g-fee-2013).

## Method
- Gap = 30-year minus 15-year, same week, percentage points.
- Year averages = mean of that year's weeks (1991 from Aug. 30; 2026 through Dec. 10).
- Level test: weeks grouped by 30-year rate band (below 4%, 4-6%, 6-8%, 8%+; and 5-6, 6-7, 7-8 by era: 1991-2009, 2010-2021, 2022 on).
- Payments: standard amortization, principal and interest. Prepay path: 30-year loan at the 30-year rate, paying the 15-year payment each month until paid off.
- Engine: `figure spread fred_MORTGAGE30US.csv --lower fred_MORTGAGE15US.csv --from 1991-08-30 --at "2000-05-19;2014-03-20"`; `figure levelgap fred_MORTGAGE30US.csv --lower fred_MORTGAGE15US.csv --groups "1991-01-01..2009-12-31|1991 to 2009;2010-01-01..2021-12-31|2010 to 2021;2022-01-01..|Since 2022"` (new frame, 2026-12-17).

## Results
Now (week of Dec. 10, 2026): 15-year 6.51%, 30-year 7.23%, gap 0.72 point. Gap at least that wide in 22% of weeks since 1991. Long-run average gap 0.58 (median 0.55). Widest 1.00 (Mar. 20, 2014); narrowest 0.20 (Dec. 4, 2008). 15-year record high 8.89% (Dec. 16, 1994), low 2.10% (July 29, 2021).

Gap by 30-year rate level, all weeks: below 4% 0.68; 4-6% 0.65; 6-8% 0.52; 8%+ 0.43. Correlation of level and gap: -0.52.

| 30-year band | 1991-2009 | 2010-2021 | Since 2022 |
|---|---|---|---|
| 5-6% | 0.54 (174 wks) | 0.67 (12) | 0.77 (22) |
| 6-7% | 0.42 (299) | none | 0.74 (183) |
| 7-8% | 0.45 (278) | none | 0.68 (38) |

Weeks with the 30-year at 6.5-7.5% before 2010 fall mostly in 1993-2002 (2006-08 add 34 weeks). Average gap there 0.43 (max 0.56); since 2022, 0.73 (min 0.57).

Era averages: 1991-2009 0.45, 2010-2021 0.69, since 2022 0.74. Yearly gap: under 0.5 in most years to 2009 (2003-04 were 0.66 and 0.63); 0.59 in 2010, 0.76 in 2011, 0.87-0.88 in 2013-14, 0.54 in 2018-19, 0.51 in 2020, 0.81 in 2025.

Checks: points paid on 15-year and 30-year loans differed by 0.02 on average (1991-Nov. 2022), so points don't explain the gap; in the 6.5-7.5% band the gap was 0.73 both before and after the Nov. 17, 2022 method change.

Payments on $300,000 at Dec. 10 rates: 15-year $2,615 a month, total interest about $171,000; 30-year $2,042, about $435,000. 15-year payment 28% higher; its interest 39% of the 30-year's. Paying the 15-year amount on the 30-year loan: paid off in 196 months, interest about $212,000 ($41,000 more than a true 15-year). If the gap were the 1991-2009 average at this level, the 15-year payment would be about $2,662.

Per $100,000: 5.5% 15-yr $817 / 30-yr $568; 6% $844 / $600; 6.5% $871 / $632; 7% $899 / $665; 7.5% $927 / $699.

### Definitions
- 15-year and 30-year rates: Freddie Mac PMMS averages for conventional, conforming, fully amortizing home purchase loans for borrowers with 20% down and excellent credit. Before Nov. 2022 rates were collected from lenders with points reported separately; since then from loan applications. Lender quotes (Bankrate, Zillow) measure other things (daily quotes, specific profiles) and can differ by several tenths.
- Gap: same-week difference, percentage points, not a percent change.
- Re-scan: weekly with PMMS (Thursdays); refresh year table each January; recheck the band table if the 30-year leaves 6-8%.

## Limits
Survey averages, not any borrower's quote; points before Nov. 2022 (similar for both terms); weekly noise; causes beyond the FHFA fee changes (mortgage bond pricing, prepayment expectations) are not decomposed here.

## Sources
Freddie Mac PMMS via FRED (MORTGAGE15US, MORTGAGE30US, MORTPTS15US, MORTPTS30US); Freddie Mac, About the PMMS; FHFA guarantee fee report 2013.

Cite as: MKViz, "15-Year Mortgage Rates History", research note, Dec. 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## m15-spread

Data: [m15-spread.csv](m15-spread.csv) · settings: [m15-spread.json](m15-spread.json)

![m15-spread](m15-spread.svg)

```
./engine/target/release/mkviz-engine figure spread data/series/fred_MORTGAGE30US.csv --at '2000-05-19|2000: 0.3 pt gap;2014-03-20|2014: 1.0 pt gap' --from 1991-08-30 --lower data/series/fred_MORTGAGE15US.csv --lower-name 15-year --name 30-year --title '30-year and 15-year fixed mortgage rates since 1991' --out m15-spread.svg
```

## m15-levelgap

Data: [m15-levelgap.csv](m15-levelgap.csv) · settings: [m15-levelgap.json](m15-levelgap.json)

![m15-levelgap](m15-levelgap.svg)

```
./engine/target/release/mkviz-engine figure levelgap data/series/fred_MORTGAGE30US.csv --groups '1991-01-01..2009-12-31|1991 to 2009;2010-01-01..2021-12-31|2010 to 2021;2022-01-01..|Since 2022' --lower data/series/fred_MORTGAGE15US.csv --now 'This week' --title '15-year discount at each 30-year rate level' --out m15-levelgap.svg
```
