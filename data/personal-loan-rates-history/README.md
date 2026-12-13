# [Personal Loan Interest Rates History: Cheap Next to Credit Cards](https://mkviz.com/personal-loan-rates-history/)

## Research note

**Question.** Where does today's personal loan rate sit in the history since 1972, why does it look high, how much of a Fed move reaches it, and what is the gap to credit card rates worth to someone moving card debt to a personal loan?

**Short answer.** The average 24-month personal loan at banks was 11.90% in August 2026. Since 1972 that is low to middling (33% of quarterly readings were at or below it, median 12.87%); since 2000 it is high (68%, median 11.14%). Its margin over the effective fed funds rate averaged 8.07 points in 2026, about the 1972-2025 median of 8.23. Over ten Fed cycles since 1989, personal loans moved a median 40% of each hike cycle and 35% of each cut cycle by its last move. Card rates (accounts assessed interest) moved more than the full Fed hike in 2015-18 and 2022-23. The card rate's gap over personal loans, a median 2.21 points in 1994-2017, has been about ten points since 2023 (10.46 in August 2026). Moving a $10,000 card balance to a 24-month personal loan saves $1,567 of interest at today's rates, against $565 at 2017 rates, and an origination fee would have to pass about +9.5% to erase it (about +4% in 2017).

### Definitions
- Personal loan rate: the Federal Reserve's G.19 survey of commercial banks, average finance rate on a 24-month personal loan (FRED TERMCBPER24NS), one reading per quarter (February, May, August, November), from February 1972. It is a bank rate, all credit scores mixed, and does not include origination fees.
- Other yardsticks: online lenders and loan marketplaces quote APRs that include fees and cover more borrowers with lower scores; their averages run higher (Curinos data via Bankrate: about 11.17% at a 740 FICO score and 18.60% at 620 for 36-month loans, August 2026). They start too late for a long history, so the page uses them only for the credit score section, labeled as a different measure.
- Card rate: G.19, interest rate on credit card plans, accounts assessed interest (FRED TERMCBCCINTNS), from November 1994. It is the rate paid by people who carry a balance, the right comparison for consolidation. The all-accounts series (TERMCBCCALLNS) runs about a point lower and shows the same widening.
- Gap over fed funds: on each survey date, the loan rate minus that day's effective fed funds rate (DFF), averaged over the year's readings.
- Share passed on (pass-through): for each Fed cycle (consecutive target moves in one direction), the change in the loan rate from the last reading before the first move to the reading at the last move, divided by the Fed's change (engine `beta`, after 0 days).
- Re-scan: the ten cycles of at least 1.75 points since 1989 (five hikes, five cuts) are used, as on the car loan page. The card series starts after the 1994 hikes began, so cards have four hike and four cut cycles. The 2026 cycle is left out because no reading has come after it.

### Data
- Federal Reserve G.19 via FRED: TERMCBPER24NS (Feb. 1972 to Aug. 2026), TERMCBCCINTNS (Nov. 1994 to Aug. 2026), TERMCBAUTO48NS (for the car loan gap).
- Federal Reserve target range via FRED: DFEDTAR, DFEDTARU; effective fed funds DFF.
- Curinos personal loan rates by FICO band, as published by Bankrate (August 2026).

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_TERMCBPER24NS.csv [--from 2000-01-01]
./engine/target/release/mkviz-engine yearly data/macro/fred_TERMCBPER24NS.csv --minus data/macro/fred_DFF.csv
./engine/target/release/mkviz-engine yearly data/macro/fred_TERMCBCCINTNS.csv --minus data/macro/fred_TERMCBPER24NS.csv
./engine/target/release/mkviz-engine yearly data/macro/fred_TERMCBPER24NS.csv --minus data/macro/fred_TERMCBAUTO48NS.csv
./engine/target/release/mkviz-engine beta data/macro/fred_DFEDTAR.csv,data/macro/fred_DFEDTARU.csv --follower data/macro/fred_TERMCBPER24NS.csv --after 0
./engine/target/release/mkviz-engine beta data/macro/fred_DFEDTAR.csv,data/macro/fred_DFEDTARU.csv --follower data/macro/fred_TERMCBCCINTNS.csv --after 0
./engine/target/release/mkviz-engine payment --loan 10000 --rates 11.9 --terms 24 --versus 22.36 [--fee 0.05]
./engine/target/release/mkviz-engine payment --loan 10000 --rates 10.13 --terms 24 --versus 14.44 [--fee 0.05]
./engine/target/release/mkviz-engine figure tracker data/macro/fred_TERMCBPER24NS.csv --decimals 2 --suffix % --years 1981,low:2022 --since 2000-01-01 --out personal-loan-tracker.svg
./engine/target/release/mkviz-engine figure spread data/macro/fred_TERMCBCCINTNS.csv --lower data/macro/fred_TERMCBPER24NS.csv --name Cards --lower-name "Personal loans" --at "1998-08-01;2008-08-01;2026-08-01" --out personal-loan-vs-cards.svg
```

New in the engine for this note: `payment --versus` (pay a balance at another rate with the same monthly payment: months and interest), `--fee` (borrow enough to cover an origination fee; cost = interest + fee), `figure spread` (two rates with the gap shaded and marked), `figure tracker --since` (a second median from a start date).

### Results

| Measure | Value |
|---|---|
| Personal loan rate, Aug. 2026 | 11.90% |
| Median since 1972 / since 2000 | 12.87% / 11.14% |
| High (Nov. 1981) / low (May 2022) | 19.21% / 8.73% |
| Margin over fed funds, 2026 / median 1972-2025 | 8.07 / 8.23 points |
| Margin, highest year (2009) / lowest since 1990 (2023) | 10.91 / 6.92 points |
| Gap over 48-month car loans, Aug. 2026 / median | 4.43 / 4.38 points |
| Card rate (assessed), Aug. 2026 | 22.36% |
| Card minus personal loan, median 1994-2017 / 2025 / Aug. 2026 | 2.21 / 10.82 / 10.46 points |

Share of each Fed cycle passed on by its last move:

| Cycle | Fed change | Personal loans | Cards (assessed) |
|---|---|---|---|
| Cuts 1989-92 | -6.81 | +25% | before series |
| Hikes 1994-95 | +3.00 | +40% | before series |
| Hikes 1999-2000 | +1.75 | +36% | -10% |
| Cuts 2001-03 | -5.50 | +35% | +43% |
| Hikes 2004-06 | +4.25 | +18% | +43% |
| Cuts 2007-08 | -5.00 | +21% | +38% |
| Hikes 2015-18 | +2.25 | +44% | +140% |
| Cuts 2019-20 | -2.25 | +44% | +24% |
| Hikes 2022-23 | +5.25 | +40% | +114% |
| Cuts 2024-25 | -1.75 | +40% | +61% |

Moving $10,000 of card debt (22.36%) to a 24-month personal loan (11.90%), card paid with the same monthly payment:

| | Loan interest (+ fee) | Card interest | Saved |
|---|---|---|---|
| No fee, 2026 rates | $1,286 | $2,853 | $1,567 |
| 5% fee, 2026 rates | 1,880 | 2,664 | $784 |
| No fee, 2017 rates (10.13% vs 14.44%) | 1,089 | 1,654 | $565 |
| 5% fee, 2017 rates | 1,673 | 1,558 | -$115 |
| Breakeven fee | about +9.5% now, about +4% in 2017 | | |

### Past tests
- The 2026 hikes: at the median hike pass-through, the 0.5 point of hikes since September implies about 0.2 point on personal loans by the cycle's last move. The November reading (published in early January) is the first test.
- The 2022 low (8.73% in May 2022) came two months after the first 2022 hike, an example of the quarterly survey lagging the Fed.

### Limits
- One reading per quarter; the latest is August 2026, before the September and December 2026 hikes.
- Bank loans only, 24-month term only, all credit scores mixed, no fees. Online-lender APRs and low scores run much higher; the credit score table is a different measure.
- The payoff math assumes no new card charges, a fixed card rate and interest charged monthly; real card terms (penalty rates, promotional balance transfers) differ.
- Pass-through is measured on quarterly readings around cycles that last months to years; the 2007-08 and 2019-20 cuts came with credit tightening.

### Cite as
MKViz, "Personal loan interest rates since 1972: position, margin over fed funds, pass-through of Fed cycles and the gap to card rates," research note, Dec. 13, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## personal-loan-tracker

Data: [personal-loan-tracker.csv](personal-loan-tracker.csv) · settings: [personal-loan-tracker.json](personal-loan-tracker.json)

![personal-loan-tracker](personal-loan-tracker.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_TERMCBPER24NS.csv --decimals 2 --since 2000-01-01 --suffix '%' --title '24-month personal loan rate at banks since 1972' --years 1981,low:2022 --out personal-loan-tracker.svg
```

## personal-loan-vs-cards

Data: [personal-loan-vs-cards.csv](personal-loan-vs-cards.csv) · settings: [personal-loan-vs-cards.json](personal-loan-vs-cards.json)

![personal-loan-vs-cards](personal-loan-vs-cards.svg)

```
./engine/target/release/mkviz-engine figure spread data/series/fred_TERMCBCCINTNS.csv --at '1998-08-01;2008-08-01;2026-08-01' --lower data/series/fred_TERMCBPER24NS.csv --lower-name 'Personal loans' --name Cards --out personal-loan-vs-cards.svg
```
