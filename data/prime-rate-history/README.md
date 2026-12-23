# [Prime Rate History: Why 7.25% Is Ordinary but Card Rates Aren't](https://mkviz.com/prime-rate-history/)

## Research note

**Question.** Where does today's prime rate sit against every business day since 1955, before and after inflation; how closely has it followed the Federal Reserve; and how much do lenders add on top of it for credit cards?

**Short answer.** The bank prime loan rate is 7.25% (raised on Dec. 10, 2026, from 7.00%), three points above the top of the Fed's 4.00% to 4.25% target range. It is at or above 59% of business days since Aug. 4, 1955 (median 6.25%) and 78% of days since 2000 (median 4.50%). After 12-month CPI inflation it was 3.27% in November 2026, against a median of 2.98% since 1949 and 3.24% since 1990. Since March 1994 prime has followed all 92 changes in the Fed's target, 90 of them within a day and 91 by exactly the Fed's step; from October 1982 to February 1994 it followed 55 of 94 within 30 days. The average credit card rate (Fed G.19, all accounts) was 21.19% in August 2026, 14.44 points above prime, the widest of 128 readings since November 1994.

### Definitions
- Prime rate: the bank prime loan rate in the Federal Reserve's H.15 release, the rate posted by a majority of the 25 largest insured U.S.-chartered commercial banks (FRED DPRIME, daily business days from Aug. 4, 1955; MPRIME, monthly averages from 1949). The Fed does not set it; banks do. The Wall Street Journal publishes its own prime rate from a survey of the largest banks; the two have moved together for decades, and this page uses the Fed's.
- After inflation ("real"): monthly prime minus the 12-month change in CPI-U (CPIAUCSL, seasonally adjusted), engine `--minus-pct-change 12 --fill-gaps`. October 2025 has no CPI survey; the engine fills it with the geometric mean of September and November, which also affects the 12-month change for October 2026. Yearly real values are the average of each year's months (2026: January to November).
- Gap over the Fed: monthly prime minus the monthly effective federal funds rate (FEDFUNDS) since 1955. The Fed's announced target exists only since 1982 (DFEDTAR to 2008, the upper limit of the range DFEDTARU after), so the long gap uses the effective rate, which trades inside the range and puts the gap slightly above 3 points since 2008.
- Following the Fed: for each change in the target (DFEDTAR, then DFEDTARU), the first change in prime in the same direction from one day before (the target is often dated the day after the announcement, when banks have already moved) to 30 days after (engine `follow`, new on Dec. 8, 2026). Prime changes with no target change within 30 days either way count as moving alone.
- Card margin: the average interest rate on credit card plans, all accounts (Fed G.19, TERMCBCCALLNS, quarterly since November 1994, months February, May, August, November), minus prime on the same date. The CFPB uses a different data set (large issuers' revolving accounts) and also measures margin over prime.
- Re-scan: all 18,183 daily observations from Aug. 4, 1955 to Dec. 3, 2026 and all 935 months from January 1949 to November 2026 were used; none dropped. The `follow` scan used all 185 target changes from Oct. 1, 1982 to Sept. 18, 2026; the two 1994 changes that prime took two days to follow and the 1994 change it followed with a half-point move are in the counts. The 128 card readings since November 1994 are all used.

### Data
- Federal Reserve H.15 via FRED: DPRIME to Dec. 3, 2026; MPRIME to November 2026; PRIME (change dates, to Dec. 11, 2025 in FRED's table; the Sept. 17, 2026 change is in DPRIME).
- Federal Reserve via FRED: FEDFUNDS to November 2026; DFEDTAR (1982-2008), DFEDTARU and DFEDTARL to Dec. 7, 2026.
- BLS via FRED: CPIAUCSL to November 2026.
- Bankrate via FRED: BRMHELOC01, average rate on new home equity lines, weekly to Dec. 16, 2026 (copyright Bankrate, LLC; not redistributed here).
- Federal Reserve G.19 via FRED: TERMCBCCALLNS to August 2026.

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_DPRIME.csv
./engine/target/release/mkviz-engine position data/macro/fred_DPRIME.csv --from 2000-01-01
./engine/target/release/mkviz-engine position data/macro/fred_MPRIME.csv --minus data/macro/fred_CPIAUCSL.csv --minus-pct-change 12 --fill-gaps --to 2026-10-31
./engine/target/release/mkviz-engine position data/macro/fred_MPRIME.csv --minus data/macro/fred_CPIAUCSL.csv --minus-pct-change 12 --fill-gaps --from 1990-01-01 --to 2026-10-31
./engine/target/release/mkviz-engine position data/macro/fred_MPRIME.csv --minus data/macro/fred_FEDFUNDS.csv
./engine/target/release/mkviz-engine position data/macro/fred_TERMCBCCALLNS.csv --minus data/macro/fred_DPRIME.csv
./engine/target/release/mkviz-engine yearly data/macro/fred_DPRIME.csv
./engine/target/release/mkviz-engine yearly data/macro/fred_DPRIME.csv --minus data/macro/fred_DFF.csv
./engine/target/release/mkviz-engine yearly fred_MPRIME.csv --minus data/macro/fred_CPIAUCSL.csv --minus-pct-change 12 --fill-gaps
./engine/target/release/mkviz-engine follow data/macro/fred_DFEDTAR.csv,data/macro/fred_DFEDTARU.csv --follower data/macro/fred_DPRIME.csv --split 1994-03-01
./engine/target/release/mkviz-engine cycles data/macro/fred_DPRIME.csv
./engine/target/release/mkviz-engine spells data/macro/fred_DPRIME.csv --threshold 3.25 --below
./engine/target/release/mkviz-engine figure tracker data/macro/fred_DPRIME.csv --suffix '%' --decimals 2 --years 1980,low:2009 --out prime-tracker.svg
./engine/target/release/mkviz-engine figure tracker data/macro/fred_MPRIME.csv --minus data/macro/fred_FEDFUNDS.csv --from 1955-08-01 --suffix ' pt' --years 1980,low:1973 --out prime-fed-gap.svg
./engine/target/release/mkviz-engine figure arrows - --rows "<yearly prime and card averages over the card's months>" --decimals 1 --out prime-card-gap.svg
```

### Results

**Now.** Prime 7.00% (Dec. 3, 2026). Fed target range 3.75% to 4.00%. Next Fed decision Dec. 9, 2026.

**Where it sits.** Since Aug. 4, 1955: at or above 57.3% of business days, median 6.25%, record 21.50% (Dec. 19, 1980), low 3.25% (1955, Dec. 16, 2008 to Dec. 16, 2015, and March 16, 2020 to March 16, 2022). Since 2000: at or above 76.3% of days, median 4.50%. The two 3.25% stretches lasted 2,556 and 730 days; together they are about 38% of all business days since 2008.

**After inflation.** November 2026: 3.27% (prime 7.00% minus 12-month CPI 3.73%). At or above +58.3% of months since 1949 (median 2.98%) and +51.2% since 1990 (median 3.24%). Highest 10.33% (June 1981), lowest -7.10% (April 1951); lowest since 1990 -5.20% (March 2022).

**Gap over the Fed.** Prime minus effective fed funds, yearly averages: 2.93 to 3.17 points every year 1995-2026; -0.69 to 2.95 from 1955 to 1993. Monthly low -2.10 (July 1973, prime below fed funds), high 5.59 (May 1980). November 2026: 3.12.

**How prime followed the Fed's target.**

| | Oct. 1982 to Feb. 1994 | March 1994 to Dec. 2026 |
|---|---|---|
| Fed target changes | 94 | 91 |
| Prime moved the same way within 30 days | 55 | 91 |
| ... within a day | 20 | 89 |
| ... by exactly the Fed's step | 12 | 90 |
| Median wait when it followed (days) | 5 | 0 |
| Prime changes with no Fed change within 30 days | 2 | 0 |

Since 1994 the exceptions were March 1994 (two days), April 1994 (prime rose half a point for a quarter-point Fed move) and June 2003 (two days).

**Cycles.** 365 changes in prime since August 1955. 2022-23: 11 increases from 3.25% (March 17, 2022) to 8.50% (July 27, 2023). 2024-25: 6 cuts to 6.75% (Dec. 11, 2025). 2026: one increase to 7.00% (Sept. 17).

**Credit cards.** Average card rate, all accounts: 21.19% (August 2026); highest 21.76% (August 2024). Margin over prime: 14.44 points (August 2026), the widest of 128 readings since November 1994; smallest 4.81 (August 2006); median 8.72. Yearly averages over the card's months (prime → card): 1995 8.87% → 15.99%; 2000 9.12% → 15.78%; 2006 7.94% → 13.21%; 2010 3.25% → 13.78%; 2015 3.25% → 12.08%; 2019 5.25% → 15.05%; 2023 8.13% → 20.90%; 2026 6.75% → 21.04%. The CFPB reported an average APR margin of 14.3% in 2023 from its own data, around 10% in the eight years after the Great Recession.

The yearly table (1955-2026: average, low, high, after inflation) is on the page and in the package (ext.hist.pr_y_mean_YYYY, pr_y_low_YYYY, pr_y_high_YYYY, pr_y_real_YYYY).

#### Which loan rates followed prime over the last two Fed cycles (added 2026-12-08, cold read round 1)
`mkviz-engine beta data/macro/fred_DFEDTARU.csv --follower <series> --after 0`: change from the last reading before the first Fed move to the reading at the last move, in percentage points.

| Series | Hikes 2022-03-17 to 2023-07-27 (Fed +5.25) | Cuts 2024-09-19 to 2025-12-11 (Fed -1.75) |
|---|---|---|
| Prime (DPRIME) | +5.25 (3.25 → 8.50) | -1.75 (8.50 → 6.75) |
| Card rate, all accounts (TERMCBCCALLNS, quarterly) | +6.28 (14.56 → 20.84) | -0.79 (21.76 → 20.97) |
| New-car loan, 60 months, banks (RIFLPBCIANM60NM, quarterly) | +3.29 (4.52 → 7.81) | -1.16 (8.40 → 7.24) |
| 30-year mortgage (MORTGAGE30US, weekly) | +2.96 (3.85 → 6.81) | +0.02 (6.20 → 6.22) |

Quarterly series are read at the nearest reading, so the window is approximate. Earlier cycles (2015-18 hikes, 2019-20 cuts) show the same order: cards +2.51/-0.04, car loans +1.31/-0.21, mortgage +0.67/-0.39.

#### Fed projections
FEDTARMD (September 2026 SEP median): 4.1% end-2026, 4.1% end-2027, 3.9% end-2028, 3.6% end-2029. Not a committee plan.

#### After-inflation low check
Monthly prime minus 12-month CPI inflation: March 2022 = -5.20, lowest since June 1951 (-6.08; the all-time low is April 1951, -7.10).

### December 2026 update
- The FOMC raised the target range a quarter point to 4.00-4.25% on Dec. 9, 2026, effective Dec. 10, by a 12-0 vote ([statement](https://www.federalreserve.gov/newsevents/pressreleases/monetary20261209a.htm), [implementation note](https://www.federalreserve.gov/newsevents/pressreleases/monetary20261209a1.htm)). JPMorgan's [prime rate table](https://www.jpmorganchase.com/legal/historical-prime-rate) shows prime at 7.25% effective Dec. 10, 2026. FRED's DPRIME and DFEDTARU had not posted Dec. 10 when this was computed (Dec. 11). The engine ran on copies with Dec. 4-9 at 7.00% (unchanged since Sept. 17) and Dec. 10-11 at 7.25% / 4.00-4.25%. Recompute when FRED posts.
- Results on that series: prime is at or above 59% of business days since 1955 (median 6.25%) and 78% since 2000 (median 4.50%). Prime has changed 366 times since 1955. Since March 1994 the Fed has changed its target 92 times; prime followed all 92, 90 of them the same or next day, and 91 by the same step. The Dec. 10 move had a lag of 0 days from the effective date.
- Fed projections (Summary of Economic Projections, [December 2026](https://www.federalreserve.gov/monetarypolicy/fomcprojtabl20261209.htm)): the median for end-2026 was 4.1% (unchanged from September), and the median for end-2027 was 4.6%, up 0.50 point from 4.1% in September.
- Example home equity line at prime + 1 on $50,000: 8.25%, 343.75 usd a month interest-only.

**Margins on home equity lines (added Dec. 23, 2026).** Average new HELOC rate minus prime: about zero in 2007, 2.34 points in 2010, 0.75 on Dec. 16, 2026; median since 1992 0.74. The card margin was 14.44 points in August 2026. Over the 2022-23 hikes new HELOC quotes rose 4.61 points (prime 5.25); over the 2024-25 cuts they moved -1.41 (prime -1.75). Prime is 91% of the average new HELOC rate and 34% of the average card rate.

```
./engine/target/release/mkviz-engine figure lines fred_TERMCBCCALLNS.csv --minus fred_DPRIME.csv --name Cards --series "fred_BRMHELOC01.csv|HELOCs|over=fred_DPRIME.csv,avg=13" --from 1994-11-01 --unit pt --out prime-margins-cards-helocs.svg
```
The full HELOC record is in the note for [HELOC rates since 1992](https://mkviz.com/heloc-rates-history/).

**Correction, Dec. 23, 2026.** The missing October 2025 price index is now filled in the subtracted series too. Before, October 2025 and October 2026 used September's inflation. The 2025 average after inflation is 4.66% (was 4.65%) and 2026 to November 3.39%.

### Limits
- Prime is what banks post for their most creditworthy business borrowers; what households pay is prime plus a margin set by each lender and each account.
- The card rate is an average over all accounts, including those that pay no interest; the rate on accounts that carry a balance is higher (G.19 also publishes it from 1994 on a different basis).
- Past 12-month CPI is a backward-looking yardstick for a rate that applies to the months ahead.
- The `follow` window counts a prime change up to 30 days after a target change as following it; in the 1980s the Fed moved its unannounced target often and banks changed prime on their own schedule, so the early counts describe a loose link, not a lag.

### Sources
- Federal Reserve, "What is the prime rate, and does the Federal Reserve set the prime rate?": https://www.federalreserve.gov/faqs/credit_12846.htm
- Federal Reserve, H.15 Selected Interest Rates: https://www.federalreserve.gov/releases/h15/
- Federal Reserve Bank of San Francisco, "What is the prime rate, and who borrows at that interest rate?" (2005): https://www.frbsf.org/education/publications/doctor-econ/2005/june/prime-interest-rate/
- CFPB, "Credit card interest rate margins at all-time high" (2024): https://www.consumerfinance.gov/about-us/blog/credit-card-interest-rate-margins-at-all-time-high/
- FRED series pages: https://fred.stlouisfed.org/series/DPRIME, https://fred.stlouisfed.org/series/MPRIME, https://fred.stlouisfed.org/series/PRIME, https://fred.stlouisfed.org/series/FEDFUNDS, https://fred.stlouisfed.org/series/DFEDTARU, https://fred.stlouisfed.org/series/CPIAUCSL, https://fred.stlouisfed.org/series/TERMCBCCALLNS

### Cite
MKViz, "Prime rate history since 1955," research note, December 2026, https://mkviz.com/prime-rate-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## prime-tracker

Data: [prime-tracker.csv](prime-tracker.csv) · settings: [prime-tracker.json](prime-tracker.json)

![prime-tracker](prime-tracker.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_DPRIME.csv --decimals 2 --suffix '%' --years 1980,low:2009 --out prime-tracker.svg
```

## prime-fed-gap

Data: [prime-fed-gap.csv](prime-fed-gap.csv) · settings: [prime-fed-gap.json](prime-fed-gap.json)

![prime-fed-gap](prime-fed-gap.svg)

```
./engine/target/release/mkviz-engine figure spells data/content/figures/prime-fed-gap-data.csv --min-days 2000 --threshold 0.025 --out prime-fed-gap.svg
```

## prime-card-margin

Data: [prime-card-margin.csv](prime-card-margin.csv) · settings: [prime-card-margin.json](prime-card-margin.json)

![prime-card-margin](prime-card-margin.svg)

```
./engine/target/release/mkviz-engine figure spells data/content/figures/prime-card-margin-data.csv --threshold 0.10 --out prime-card-margin.svg
```

## prime-margins-cards-helocs

Data: [prime-margins-cards-helocs.csv](prime-margins-cards-helocs.csv) · settings: [prime-margins-cards-helocs.json](prime-margins-cards-helocs.json)

![prime-margins-cards-helocs](prime-margins-cards-helocs.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_TERMCBCCALLNS.csv --colors '#eb6834,#2563eb' --from 1994-11-01 --minus data/series/fred_DPRIME.csv --name Cards --series 'data/series/fred_BRMHELOC01.csv|HELOCs|over=data/series/fred_DPRIME.csv,avg=13' --title 'What lenders add on top of prime since 1994, in points: credit cards and new home equity lines' --unit pt --out prime-margins-cards-helocs.svg
```

Not included: fred_BRMHELOC01.csv (copyright of its provider). Download it from FRED first.
