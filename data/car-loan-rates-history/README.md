# [Car Loan Interest Rates History and What Fed Hikes Mean](https://mkviz.com/car-loan-rates-history/)

## Research note

**Question.** Where does today's new-car loan rate sit in the history since 1972, how much of a Fed move do car loan rates follow, and what does the rate and the loan term do to the cost of a typical loan?

**Short answer.** The average 48-month new-car loan at banks was 7.47% in August 2026. Since 1972 that is below the middle (36% of quarterly readings were at or below it, median 8.60%); since 2000 it is high (73%, median 6.55%). Its gap over the fed funds rate, 380.0% in 2026, is close to the 1972-2025 median of 390.0%: the level is high because the Fed's rate is, not because the markup is. By the last move of a cycle, car loan rates followed a median 52% of Fed hikes (five cycles since 1994) and 47% of Fed cuts (five since 1989); in the 2007-08 and 2019-20 cuts they barely moved.

### Definitions
- Car loan rate: the Federal Reserve's G.19 survey of commercial banks, average finance rate on a 48-month new-car loan (FRED TERMCBAUTO48NS), one reading per quarter (February, May, August, November), from February 1972. The 60-month series (RIFLPBCIANM60NM) starts in August 2006 and runs about 0.1 point higher today; we use the 48-month series for the long history and give the 60-month value beside it.
- Other yardsticks: finance-company (captive lender) rates and used-car rates are not in this series and are often different (promotional 0% offers come from captive lenders). Credit-bureau averages by credit score (Experian) are higher for used cars and lower scores; they start too late for a long history.
- Gap over fed funds: on each survey date, the car rate minus that day's effective fed funds rate (DFF), averaged over the year's readings. Subtracting yearly averages instead gives nearly the same numbers in calm years but differs when the Fed moved fast inside a year (1981: -0.69 on survey dates, +0.15 by yearly averages).
- Share followed (pass-through): for each Fed cycle (consecutive target moves in one direction), the change in the car rate from the last reading before the first move to the reading at the last move, divided by the Fed's change (engine `beta`, after 0 days), and a year later.
- Re-scan: every Fed cycle since 1982 is in the engine output; the chart and medians use the ten cycles of at least 1.75 points since 1989 (five hikes, five cuts). Small one- or two-move cycles in the 1980s are left out because a quarterly reading can't measure a move that lasted weeks; the 2026 cycle (0.5 point since September) is left out because no car-rate reading has come after it yet.

### Data
- Federal Reserve G.19 via FRED: TERMCBAUTO48NS (Feb. 1972 to Aug. 2026), RIFLPBCIANM60NM (Aug. 2006 to Aug. 2026).
- Federal Reserve target range via FRED: DFEDTAR, DFEDTARU; effective fed funds DFF.

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_TERMCBAUTO48NS.csv [--from 2000-01-01]
./engine/target/release/mkviz-engine yearly data/macro/fred_TERMCBAUTO48NS.csv --minus data/macro/fred_DFF.csv
./engine/target/release/mkviz-engine beta data/macro/fred_DFEDTAR.csv,data/macro/fred_DFEDTARU.csv --follower data/macro/fred_TERMCBAUTO48NS.csv --after 0,182,365
./engine/target/release/mkviz-engine payment --loan 30000 --rates 7.47,7.72 --terms 36,48,60,72
./engine/target/release/mkviz-engine figure tracker data/macro/fred_TERMCBAUTO48NS.csv --decimals 2 --suffix % --years 1981,low:2015 --out car-loan-tracker.svg
./engine/target/release/mkviz-engine figure hbars - --rows "<cycle:share;…>" --unit share --out car-loan-passthrough.svg
```
(`payment --terms` was added on Dec. 12, 2026.)

### Results

| Fed cycle | Fed move (points) | Car rate move by the last Fed move (points) | Share followed |
|---|---|---|---|
| Hikes 1994-95 | 3 | 2.16 | 72% |
| Hikes 1999-2000 | 1.75 | 0.91 | 52% |
| Hikes 2004-06 | 4.25 | 1.17 | 28% |
| Hikes 2015-18 | 2.25 | 1.29 | 57% |
| Hikes 2022-23 | 5.25 | 2.72 | 52% |
| Cuts 1989-92 | 6.81 | 3.29 | 48% |
| Cuts 2001-03 | 5.5 | 2.59 | 47% |
| Cuts 2007-08 | 5 | 0.76 | 15% |
| Cuts 2019-20 | 2.25 | 0.06 | 3% |
| Cuts 2024-25 | 1.75 | 1.01 | 58% |

A year after the last 2022-23 hike the car rate had risen 3.78 points, 72% of the Fed's move.

| $30,000 at 7.47% | Monthly payment | Total interest |
|---|---|---|
| 36 months | $932.77 | $3,580 |
| 48 months | $724.95 | $4,797 |
| 60 months | $600.71 | $6,043 |
| 72 months | $518.27 | $7,315 |

A quarter-point rise on the 60-month loan adds $3.57 a month and $214 over the loan.

### Limits
- One reading per quarter: the latest is August 2026, before the September and December 2026 hikes; the November reading is published in early January.
- Bank loans only; dealer-arranged and captive-finance loans, used cars and credit scores are not separated.
- The share followed is measured on quarterly readings around cycles that last months to years; short cycles are noisy. The 2007-08 and 2019-20 cuts came with credit tightening, so the car rate's small moves there are not the Fed's effect alone.

### Cite as
MKViz, "Car loan interest rates since 1972: position, gap over fed funds and pass-through of Fed cycles," research note, Dec. 12, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## car-loan-tracker

Data: [car-loan-tracker.csv](car-loan-tracker.csv) · settings: [car-loan-tracker.json](car-loan-tracker.json)

![car-loan-tracker](car-loan-tracker.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_TERMCBAUTO48NS.csv --decimals 2 --suffix '%' --title '48-month new-car loan rate at banks, since 1972' --years 1981,low:2015 --out car-loan-tracker.svg
```

## car-loan-passthrough

Data: [car-loan-passthrough.csv](car-loan-passthrough.csv) · settings: [car-loan-passthrough.json](car-loan-passthrough.json)

![car-loan-passthrough](car-loan-passthrough.svg)

```
./engine/target/release/mkviz-engine figure hbars - --rows 'Hikes 1994-95:0.72;Hikes 1999-2000:0.52;Hikes 2004-06:0.28;Hikes 2015-18:0.57;Hikes 2022-23:0.52;Cuts 1989-92:0.48;Cuts 2001-03:0.47;Cuts 2007-08:0.15;Cuts 2019-20:0.03;Cuts 2024-25:0.58' --title 'Share of each Fed move car loan rates followed by the last move' --unit share --out car-loan-passthrough.svg
```
