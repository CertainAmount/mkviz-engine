# [HELOCs Used to Beat Fixed Rates. HELOC Rates History Since 1992](https://mkviz.com/heloc-rates-history/)

## Research note

**Question.** What has the average US home equity line of credit (HELOC) rate been since 1992, and what did a line cost over its first ten years, given that its margin over the prime rate is set when it opens, compared with the fixed mortgage rate of the week it was opened?

**Short answer.** The average quoted HELOC rate was 8.00% on December 16, 2026, against a median of 6.25% since August 1992. Of 856 opening weeks from August 1992 through December 2008, 85% produced a ten-year average below that week's 30-year fixed mortgage rate. Of 415 opening weeks from January 2009 through December 14, 2016, none did. Lines opened from then through 2025 have also averaged more than the fixed rate so far. Lines under a year old are left out; some from October 2026 are slightly below that month's fixed rate so far.

### Definitions
- HELOC rate: Bankrate Monitor national index, the average rate quoted for a new line in a weekly survey of the 10 largest banks and thrifts in 10 large US markets (FRED BRMHELOC01). Profile: FICO score of 700, $30,000 line, 80% of the home's value borrowed in total, primary residence, no discount for an existing account or automatic payments.
- Margin: that quote minus the bank prime loan rate on the same day (FRED DPRIME). Federal rules (Regulation Z, 12 CFR 1026.40(f)(1)) let a creditor change the rate on an open plan only when an index outside its control changes, so the margin at opening stays with the line.
- Rate a line paid: prime on each day plus the margin at opening, averaged by days over ten years from the opening date. A constant balance is assumed. Fees, rate floors, lifetime caps, introductory rates and principal payments are left out.
- Fixed rate: Freddie Mac's 30-year fixed mortgage average, last value on or before the opening date (FRED MORTGAGE30US). It is a yardstick for what long-term fixed money cost that week, not an offer a HELOC borrower could always take: a cash-out refinance reprices the whole first mortgage, and a fixed home equity loan usually costs more than a first mortgage. We found no public long weekly series of home equity loan rates.
- Other measure of HELOC rates: federal mortgage disclosure (HMDA) data. The median rate on HELOCs opened in 2019 was 5.34%, 1.21 points below the survey average for 2019, because borrowers with better credit and larger lines get lower rates and some lines carry introductory rates. The robustness section lowers every margin by that amount.
- Re-scan: every weekly reading from August 12, 1992 is used (1,793). A line enters the finished group when ten years of prime are available (openings through December 14, 2016). Lines under a year old are left out.

### Data
FRED: BRMHELOC01 (copyright Bankrate, LLC; not redistributed here, download it from FRED), DPRIME, MORTGAGE30US, DFEDTAR, DFEDTARU. Federal Reserve, Summary of Economic Projections, December 9, 2026. CFPB, review of the new and revised data points in HMDA (2020).

### Method
```
./engine/target/release/mkviz-engine vintage fred_BRMHELOC01.csv --index fred_DPRIME.csv --fixed fred_MORTGAGE30US.csv --years 10 --split 2009-01-01 --groups "1992-01-01..1993-12-31|1992-93;1994-01-01..2000-12-31|1994-2000;2001-01-01..2008-12-31|2001-08;2009-01-01..2016-12-31|2009-16" --path "2027=4.6,2028=4.1,2029=3.6,2032=3.4" --plus 3.125
./engine/target/release/mkviz-engine vintage ... --shift -1.21        # every margin 1.21 points lower
./engine/target/release/mkviz-engine vintage ... --years 5|15
./engine/target/release/mkviz-engine vintage fred_DPRIME.csv --index fred_DPRIME.csv --fixed fred_DPRIME.csv --shift 0.85 --from 1994-03-01   # how often prime averaged that much lower
./engine/target/release/mkviz-engine beta fred_DFEDTAR.csv,fred_DFEDTARU.csv --follower fred_BRMHELOC01.csv --after 0,28
./engine/target/release/mkviz-engine yearly fred_BRMHELOC01.csv --minus fred_DPRIME.csv | fred_MORTGAGE30US.csv
./engine/target/release/mkviz-engine figure vintages ... --out heloc-vs-fixed-by-opening.svg
./engine/target/release/mkviz-engine figure spread fred_BRMHELOC01.csv --lower fred_DPRIME.csv --carry 1 --csv-yearly 1 --out heloc-vs-prime.svg
```
New in the engine for this page: `vintage` (a floating line followed from each opening date), `figure vintages`, `figure spread --carry --csv-yearly`.

### Results

**By opening period (finished ten-year windows).**

| Opened | Margin at opening | Average paid | Fixed rate then | Share of weeks the line was cheaper | Highest rate along the way | Days above the fixed rate |
|---|---|---|---|---|---|---|
| 1992-93 | 1.15 | 8.68% | 7.55% | 0% | 10.65% | 74% |
| 1994-2000 | 0.25 | 6.88% | 7.73% | 87% | 9.75% | 45% |
| 2001-08 | 0.37 | 4.82% | 6.23% | 97% | 8.24% | 21% |
| 2009-16 | 1.9 | 6.19% | 4.19% | 0% | 8.89% | 100% |

**The same line, opened in different years.** Margin is the year's average; rate now is prime plus that margin.

| Opened | Quoted then | Margin | Rate now |
|---|---|---|---|
| 2004 | 4.86% | 0.51 | 7.76% |
| 2007 | 8.05% | 0 | 7.25% |
| 2010 | 5.59% | 2.34 | 9.59% |
| 2021 | 4.19% | 0.94 | 8.19% |

**Robustness.** With every margin 1.21 points lower, 95% of openings before 2009 and 17% of openings in 2009-16 beat the fixed rate; the last one that did opened on April 20, 2011. With margins 1 point lower the last was April 14, 2010. On the same lower margins, unfinished lines from 2017 to 2022 are all behind the fixed rate so far, and those from 2023 to 2025 are mixed (46%, 53% and 78% of opening weeks ahead). Over five years instead of ten, 44% of lines opened before 2009 were cheaper; over fifteen, 89%. For openings from 2009 on, one week of 675 was cheaper over five years and none over fifteen.

**How many independent tests is that?** Few. Ten-year windows that start a week apart share almost all of their days. From August 1992 to December 2026 there are only three separate ten-year stretches. The result describes two rate histories: one in which prime fell to its floor in 2008, and one that began at the floor and ran into the 2022-23 hikes.

**Following the Fed.** New quotes had moved a median 85% of a Fed hike cycle (five cycles of at least 1.5 points) and 60% of a cut cycle (four) four weeks after its last move. In the 2007-08 cuts it was 64%, because margins widened as prime fell.

**Break-even now.** Latest quote 8.00%, margin 0.75, 30-year fixed 7.15%. A line opened now averages the fixed rate if prime averages 6.40% over ten years, 0.85 below today. If the Fed's rate followed the December 2026 median projections (4.6% at the end of 2027, 4.1% in 2028, 3.6% in 2029, then drifting (our assumption; the yearly projections stop at 2029) to the longer-run 3.4% by the end of 2032 and staying there), with prime 3.125 points above that midpoint, prime would average 6.80% and the line 7.55%. Since March 1994, prime averaged at least 0.85 point lower over the next ten years after 46% of days.

**End of the draw period.** The average line opened in 2016 was quoted at 4.77% and now costs 8.51%. On $50,000, interest went from $199 to $355 a month. Repaying the balance at today's rate takes $434 a month over 20 years or $620 over ten (engine `payment --loan 50000 --rates 8.51 --terms 120,240`).

**Quotes can fall without prime.** The average quote for a new line fell about two points from March 2020 to November 2021 while prime stayed at 3.25%, because margins shrank. The rate on a line already open did not.

**Against the mortgage rate.** The average HELOC quote was above the 30-year fixed rate in 80% of weeks; the median gap is 1.01 points. It was below for most of August 1992 to January 1995, from July 2001 to January 2005, for much of March to December 2008 and from March to August 2022.

**Every year.**

| Year | Average | Low | High | Over prime | Over the 30-year mortgage |
|---|---|---|---|---|---|
| 2026 (to Dec. 16) | 7.38% | 7.05% | 8.28% | 0.56 | 0.79 |
| 2025 | 8.11% | 7.67% | 8.98% | 0.75 | 1.51 |
| 2024 | 9.08% | 8.36% | 10.16% | 0.77 | 2.36 |
| 2023 | 8.63% | 7.62% | 10.12% | 0.44 | 1.83 |
| 2022 | 5.50% | 3.94% | 7.93% | 0.67 | 0.22 |
| 2021 | 4.19% | 3.86% | 4.73% | 0.94 | 1.24 |
| 2020 | 5.12% | 4.52% | 6.20% | 1.58 | 1.99 |
| 2019 | 6.55% | 5.98% | 6.79% | 1.26 | 2.6 |
| 2018 | 5.99% | 5.60% | 6.31% | 1.1 | 1.46 |
| 2017 | 5.36% | 5.10% | 5.57% | 1.27 | 1.37 |
| 2016 | 4.77% | 4.66% | 5.00% | 1.26 | 1.12 |
| 2015 | 4.74% | 4.69% | 4.85% | 1.48 | 0.89 |
| 2014 | 4.92% | 4.72% | 5.28% | 1.67 | 0.75 |
| 2013 | 5.10% | 4.95% | 5.20% | 1.85 | 1.14 |
| 2012 | 5.21% | 5.02% | 5.52% | 1.96 | 1.54 |
| 2011 | 5.51% | 5.38% | 5.61% | 2.26 | 1.05 |
| 2010 | 5.59% | 5.42% | 5.77% | 2.34 | 0.89 |
| 2009 | 5.56% | 5.07% | 5.75% | 2.31 | 0.53 |
| 2008 | 5.79% | 5.10% | 7.49% | 0.73 | -0.26 |
| 2007 | 8.05% | 7.46% | 8.25% | 0 | 1.71 |
| 2006 | 7.99% | 7.32% | 8.23% | 0.03 | 1.58 |
| 2005 | 6.41% | 5.62% | 7.25% | 0.21 | 0.56 |
| 2004 | 4.86% | 4.59% | 5.52% | 0.51 | -0.98 |
| 2003 | 4.71% | 4.54% | 4.83% | 0.59 | -1.12 |
| 2002 | 5.19% | 4.81% | 5.37% | 0.51 | -1.36 |
| 2001 | 7.28% | 5.46% | 9.33% | 0.36 | 0.31 |
| 2000 | 9.16% | 8.71% | 9.44% | -0.08 | 1.09 |
| 1999 | 8.27% | 7.98% | 8.74% | 0.27 | 0.85 |
| 1998 | 8.55% | 8.27% | 8.69% | 0.2 | 1.61 |
| 1997 | 8.48% | 8.35% | 8.67% | 0.03 | 0.88 |
| 1996 | 8.63% | 8.35% | 9.00% | 0.35 | 0.83 |
| 1995 | 9.19% | 8.87% | 9.65% | 0.36 | 1.22 |
| 1994 | 7.75% | 7.05% | 9.03% | 0.59 | -0.59 |
| 1993 | 7.04% | 6.83% | 7.27% | 1.04 | -0.3 |
| 1992 (from Aug.) | 7.43% | 7.26% | 7.90% | 1.43 | -0.68 |

### Limits
- A survey average for one borrower profile, not any one lender's offer. Single weeks can jump without a move in prime (May and September 2024, September 2025, January 2026), so highs are survey highs.
- The survey quotes a rate without saying which index each lender uses. We treat every line as priced on prime, the most common index.
- Averages assume the full balance stays out for ten years. A line repaid in a year or two is a different comparison.

### Sources
- Bankrate, LLC, Bankrate Monitor (BRM): Home Equity Line of Credit (HELOC) Rate, retrieved from FRED, https://fred.stlouisfed.org/series/BRMHELOC01
- Federal Reserve, bank prime loan rate, https://fred.stlouisfed.org/series/DPRIME
- Freddie Mac, 30-year fixed rate mortgage average, https://fred.stlouisfed.org/series/MORTGAGE30US
- CFPB, Regulation Z, 12 CFR 1026.40, https://www.consumerfinance.gov/rules-policy/regulations/1026/40/
- CFPB, An Updated Review of the New and Revised Data Points in HMDA, https://files.consumerfinance.gov/f/documents/cfpb_data-points_updated-review-hmda_report.pdf
- Federal Reserve, December 2026 projections, https://www.federalreserve.gov/monetarypolicy/fomcprojtabl20261209.htm

**Cite as:** MKViz, "HELOC rates since 1992 and what a line cost by the year it was opened," December 2026, https://mkviz.com/heloc-rates-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## heloc-vs-fixed-by-opening

Data: [heloc-vs-fixed-by-opening.csv](heloc-vs-fixed-by-opening.csv) · settings: [heloc-vs-fixed-by-opening.json](heloc-vs-fixed-by-opening.json)

![heloc-vs-fixed-by-opening](heloc-vs-fixed-by-opening.svg)

```
./engine/target/release/mkviz-engine figure vintages data/series/fred_BRMHELOC01.csv --fixed data/series/fred_MORTGAGE30US.csv --index data/series/fred_DPRIME.csv --names 'HELOC over 10 years,30-year fixed that month' --title 'Average rate a HELOC cost over ten years against the 30-year fixed mortgage rate when it was opened, by opening month' --years 10 --out heloc-vs-fixed-by-opening.svg
```

Not included: fred_BRMHELOC01.csv (copyright of its provider). Download it from FRED first.

## heloc-vs-prime

Data: [heloc-vs-prime.csv](heloc-vs-prime.csv) · settings: [heloc-vs-prime.json](heloc-vs-prime.json)

![heloc-vs-prime](heloc-vs-prime.svg)

```
./engine/target/release/mkviz-engine figure spread data/series/fred_BRMHELOC01.csv --at 2010-06-16 --carry 1 --csv-yearly 1 --every 5 --lower data/series/fred_DPRIME.csv --lower-name Prime --name HELOC --title 'Average HELOC rate and the prime rate since 1992, with the gap between them' --out heloc-vs-prime.svg
```

Not included: fred_BRMHELOC01.csv (copyright of its provider). Download it from FRED first.

## heloc-two-lines

Data: [heloc-two-lines.csv](heloc-two-lines.csv) · settings: [heloc-two-lines.json](heloc-two-lines.json)

![heloc-two-lines](heloc-two-lines.svg)

```
./engine/target/release/mkviz-engine figure linepaths data/series/fred_BRMHELOC01.csv --dates 2004-06-30,2010-06-30 --fixed data/series/fred_MORTGAGE30US.csv --index data/series/fred_DPRIME.csv --noun HELOC --title 'Rate on an average HELOC opened in June 2004 and one opened in June 2010 over ten years, against the 30-year fixed rate at opening' --years 10 --out heloc-two-lines.svg
```

Not included: fred_BRMHELOC01.csv (copyright of its provider). Download it from FRED first.
