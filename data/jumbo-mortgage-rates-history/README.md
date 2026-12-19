# [Jumbo Mortgage Rates History: Higher or Lower Than Conventional?](https://mkviz.com/jumbo-mortgage-rates-history/)

# Jumbo mortgage rates history: when bigger loans cost more than conforming ones

Research note for https://mkviz.com/jumbo-mortgage-rates-history/ (first published Dec. 2026).

## Question
Are jumbo mortgage rates higher or lower than conforming rates, how has that changed since 2017, what lines up with the switches, and what does today's gap cost a borrower just above the loan limit?

## Data
- Optimal Blue Mortgage Market Indices via FRED, daily rate locks: 30-year jumbo (OBMMIJUMBO30YF) and 30-year conforming (OBMMIC30YF), Jan. 3, 2017 to Dec. 16, 2026, 2,486 days with both. Same filters for both (single-family, one unit, owner-occupied, 30-year fixed, purchase and rate/term refinance, retail and correspondent); the only difference is loan size above or below the county conforming limit. No FICO or loan-to-value filter on the headline indexes.
- Deposits, all commercial banks (DPSACBW027SBOG), weekly, to Dec. 2, 2026.
- FHFA baseline conforming loan limits, one unit, 2017-2027 (press releases; 2027: $855,400, high-cost ceiling $1,283,100, released Nov. 24, 2026).
- Fisher, Fratantoni, Oliner and Peter (2021), "Jumbo rates below conforming rates: When did this happen and why?", Real Estate Economics 49(S2), for the years before 2017.
- MBA Weekly Applications Survey quotes (CNBC May 3, 2023; MBA Newslink June 2023) as a second survey for the 2023 switch.

## Method
- Gap = jumbo minus conforming, same day, percentage points. Monthly gap = mean of the month's days. Year averages = mean of the year's days (2026 through Dec. 16).
- Periods: 2017-2019; Mar. 2020-Feb. 2021; Dec. 2021-Aug. 2022; June 2023 to now (the runs of three months or more on one side).
- Deposit test: each month's deposit level vs the same month a year earlier; gap in months when deposits shrank, grew more than 10%, or in between; correlation over 120 months.
- Cost above the limit: a loan above the 2027 limit at the jumbo rate vs a loan equal to the limit at the conforming rate (the difference paid as extra down payment). Slice rate = the annual rate at which a 30-year loan the size of the slice above the limit has a payment equal to the difference between the two payments.
- Engine: `figure signbars fred_OBMMIJUMBO30YF.csv --lower fred_OBMMIC30YF.csv --at "2020-03-16|Pandemic;2023-03-10|Bank failures"`; `payment --rates 7.136 --above-rate 7.475 --limit 855400 --loans 880000,900000,950000,1000000,1283100`.

## Results
Now: December 2026 to date (Dec. 1-16, 12 lock days) averages jumbo 7.34%, conforming 7.19%, gap 0.14 point (November 0.14). Daily gaps swing: 0.01 to 0.38 in December; Dec. 16 alone was 0.34 (jumbo 7.475%, conforming 7.136%), a one-day jump, so the page uses the month average. 2026 to date average 0.13.

Jumbo averaged above conforming in 68 of 120 months, below in 52. Before March 2023: 22 of 74 months above. Since March 2023: all 46 (smallest monthly gap +0.013). Widest daily premium 0.68 (Jan. 19, 2024; widest monthly 0.47, Jan. 2024); deepest discount 0.65 below (June 13, 2022).

Year averages (jumbo / conforming / gap / baseline limit): 2017 4.20 / 4.28 / -0.08 / $424,100; 2018 4.70 / 4.85 / -0.15 / $453,100; 2019 4.17 / 4.21 / -0.04 / $484,350; 2020 3.36 / 3.18 / +0.18 / $510,400; 2021 3.12 / 3.14 / -0.02 / $548,250; 2022 5.20 / 5.51 / -0.31 / $647,200; 2023 6.99 / 6.83 / +0.16 / $726,200; 2024 7.02 / 6.72 / +0.30 / $766,550; 2025 6.75 / 6.58 / +0.17 / $806,500; 2026 6.73 / 6.60 / +0.13 / $832,750. 2027 limit $855,400 (+$431,300 since 2017).

Which side moved (markup over the 10-year Treasury, DGS10, same days, daily average):

| Period | Jumbo | Conforming |
|---|---|---|
| 2017-2019 | 1.89 | 1.98 |
| Dec. 2021-Aug. 2022 | 2.01 | 2.37 |
| March 2023-Dec. 2026 | 2.61 | 2.41 |
| 2026 to date | 2.14 | 2.01 |

The 2022 discount came from the conforming markup rising (+0.38) while jumbo's rose 0.12; the 2023 switch from the jumbo markup rising while conforming stayed near its 2022 level.

Deposit test (month-end deposits vs a year earlier): shrinking in 16 months (Nov. 2022-Feb. 2024), jumbo above in 14, average gap +0.18; growing 0-10% in 81 months, 41 above, about zero; growing more than 10% in 23 months (Mar. 2020-Feb. 2022), 13 above, +0.05. Correlation over 120 months -0.03. Deposits up 7.2% from a year earlier in Dec. 2026 (one weekly value) and above a year earlier every month since March 2024. Shrinking deposits fit 2023; they do not explain 2020 or 2025-26.

Second survey: MBA had jumbo 0.64 point below conforming at its widest in Nov. 2022; jumbo moved above in early June 2023 for the first time since Dec. 2021 (week ending June 16: 6.80% vs 6.73%).

Before 2017 (Fisher et al. 2021): jumbo above conforming before the 2008 crisis, wider during it, about a quarter point below from 2013 through 2019 (higher GSE guarantee fees the main reason), slightly above zero after Covid began. Our 2017-2019 lock average is -0.09; different data and method.

Cost above the 2027 limit at December averages (principal and interest, 30 years; engine payment --rates 7.1908 --above-rate 7.3351 --limit 855400):

| Loan | Amount over $855,400 | Monthly saving if you borrow only the limit | Effective rate on the amount over |
|---|---|---|---|
| $880,000 | $24,600 | $253 | 12.0% |
| $900,000 | $44,600 | $391 | 9.98% |
| $950,000 | $94,600 | $735 | 8.61% |
| $1,000,000 | $144,600 | $1,079 | 8.17% |
| $1,283,100 | $427,700 | $3,026 | 7.62% |

On $900,000, $302 of the $391 is from borrowing less; the premium alone is about $88. At the 2022 average gap (-0.36) the saving ($85) is below the $124 that repays $44,600 at 0%, so going over cost nothing extra; at the widest premium (0.68), 19.4%.

### Definitions
- Jumbo: a loan above the FHFA conforming limit for its county (2027 baseline $855,400; up to $1,283,100 in high-cost areas). Conforming: at or below it, eligible for purchase by Fannie Mae and Freddie Mac.
- Rates here are Optimal Blue lock averages, not Freddie Mac PMMS (conforming loans only) and not MBA's survey; levels differ by source, while MBA and Optimal Blue put the 2023 switch in the same spring.
- Gap: same-day difference, percentage points, not a percent change.
- Slice rate: our measure, not a lender quote.
- Re-scan: daily data, use month averages not single days; recheck the gap each month; refresh the year table each January; new limit each late November (FHFA).

## Limits
Lock averages mix borrowers; jumbo borrowers tend to have higher scores and more down, so the gap is not a same-borrower price. No points or fees in the indexes. 2017 start (no free daily jumbo series earlier). Causes are tested only against deposits; guarantee fees and investor demand for jumbo securities are not decomposed here. Slice-rate math ignores taxes, insurance, mortgage insurance and what the extra cash could earn elsewhere.

## Sources
Optimal Blue via FRED (OBMMIJUMBO30YF, OBMMIC30YF); Federal Reserve H.8 deposits via FRED (DPSACBW027SBOG); FHFA conforming loan limit press releases 2017-2027; Fisher, Fratantoni, Oliner and Peter (2021); New York Fed Liberty Street Economics (2018) on jumbo loans held by banks; MBA via CNBC (May 3, 2023) and MBA Newslink (June 2023).

Cite as: MKViz, "Jumbo Mortgage Rates History", research note, Dec. 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## jumbo-signbars

Data: [jumbo-signbars.csv](jumbo-signbars.csv) · settings: [jumbo-signbars.json](jumbo-signbars.json)

![jumbo-signbars](jumbo-signbars.svg)

```
./engine/target/release/mkviz-engine figure signbars data/series/fred_OBMMIJUMBO30YF.csv --at '2020-03-16|Pandemic;2023-03-10|Bank failures' --down-name 'Jumbo cost less' --lower data/series/fred_OBMMIC30YF.csv --title 'Jumbo minus conforming 30-year rate, monthly average, points' --up-name 'Jumbo cost more' --out jumbo-signbars.svg
```
