# [SpaceX Lockup Expiration Dates and What 23 Big IPOs Did Next](https://mkviz.com/spacex-stock/)

## Research note

**Question.** What happens to a big IPO's stock when its main lockup ends, and where does SpaceX stand before its Dec. 8, 2026 unlock?

**Short answer.** For nine big US listings since 2008, the stock fell on the first day insiders could sell in seven (median of all nine 3% down) and in the month before that day in six (median 4% down). From the last locked-up close, six were higher a month later (median 4% up, six beat the S&P 500) and seven three months later. SpaceX closed at $136.48 on Nov. 30, 15% below its first-day close; the last tranche of its 180-day lockup, up to about 797.6 million shares, is released after the close on Dec. 8, 2026, so it can trade from Dec. 9.

**Correction (2026-12-01, before publication).** An earlier draft measured "before" up to the expiry date and "after" from it. The engine's `events` uses the first close on or after a date, so the "before" window included the first free trading day (for Rivian, a 21% fall). The windows below pivot on the last close before the first free day, and the first day is counted on its own.

### Definitions
- Main lockup expiry: the date the bulk of insider shares became free to sell, from the prospectus or company filings, or reputable reports (data/macro/ipo_lockups.csv, one row per release wave with sources). Visa's main expiry is the class C transfer date three years after its 2008 IPO, not a 180-day lockup; GM's is the date reported by Reuters; Facebook and Alibaba had several waves and the largest is used.
- First free day: the first trading day on or after the main expiry date (Rivian's Sunday expiry gives Monday, May 9, 2022). Pivot: the last close before that day. Month before: from the last close on or before 30 calendar days before the first free day to the pivot. First day: pivot to the first free day's close. Month after and three months after: pivot to the last close on or before 30 and 90 days after the first free day. The S&P 500 over the same month from ipo_gspc.csv.
- Re-scan: all nine listings in the earlier version of this page have a dated main expiry and were kept; SpaceX's own unlock has not happened and is reported separately.

### Data
- Daily closes from Yahoo Finance for V, GM, META, BABA, UBER, SNOW, ABNB, RIVN, ARM, SPCX and ^GSPC (data/macro/ipo_*.csv).
- Lockup dates and SpaceX's schedule: SEC prospectuses and company filings; Reuters, Bloomberg, CNBC, TechCrunch, Motley Fool and TIKR reports as listed in the CSV.

### Method

Windows computed directly from the daily closes in data/macro/ipo_*.csv (`python tools/lockup_windows.py <ticker> <expiry>`; the engine `events` command starts at the first close on or after a date, which is why it was not used for the pivot).

```
./engine/target/release/mkviz-engine figure rowdots - --rows "Visa 2011:-0.003,-0.008,0.036;GM 2011:0.007,-0.007,-0.289;Facebook 2012:0.017,0.126,0.378;Alibaba 2015:-0.036,-0.028,0.257;Uber 2019:-0.077,-0.039,0.375;Snowflake 2021:-0.183,-0.037,-0.042;Airbnb 2021:-0.210,-0.062,0.082;Rivian 2022:-0.258,-0.209,0.239;Arm 2024:0.100,0.022,0.104" --marks "Month before,First day,Three months after" --out ipo-lockups.svg
```

### Results

| Listing | First free day | Month before | First day | Month after | Three months after | S&P 500, month after |
|---|---|---|---|---|---|---|
| Visa | 2011-03-25 | -0.3% | -0.8% | +7.0% | +3.6% | +2.1% |
| GM | 2011-05-23 | +0.7% | -0.7% | -3.9% | -28.9% | -3.5% |
| Facebook | 2012-11-14 | +1.7% | +12.6% | +35.0% | +37.8% | +2.8% |
| Alibaba | 2015-09-21 | -3.6% | -2.8% | +5.7% | +25.7% | +3.1% |
| Uber | 2019-11-06 | -7.7% | -3.9% | -0.6% | +37.5% | +2.3% |
| Snowflake | 2021-03-05 | -18.3% | -3.7% | -4.9% | -4.2% | +6.7% |
| Airbnb | 2021-05-17 | -21.0% | -6.2% | +5.6% | +8.2% | +1.2% |
| Rivian | 2022-05-09 | -25.8% | -20.9% | +3.5% | +23.9% | -0.2% |
| Arm | 2024-03-12 | +10.0% | +2.2% | +3.5% | +10.4% | +1.6% |

SpaceX's own releases, same windows (daily closes and volume from Yahoo Finance, data/macro/ipo_spcx_volume.csv): Aug. 6, month before -27.6%, first day +6.1%, month after +36.6%; Oct. 22 (second trading day after third-quarter results), +3.0%, -9.1%, -19.8%; Dec. 9 (first day of the last tranche), -3.9% from Nov. 9 to Nov. 30. The Dec. 8 tranche at the Nov. 30 close of $136.48 is about $108.9 billion, about 7.4 days of average volume over the 30 sessions to Nov. 30.

SpaceX's 180-day lockup has been releasing in steps since August (the Oct. 22 tranche of about 1.3 billion shares was the largest); the Dec. 8 tranche is the last of that pool. Elon Musk's shares stay locked until June 12, 2027, and a separate extended pool of about 1.76 billion shares unlocks in steps into the second half of 2027, the last after second-quarter 2027 results (prospectus).

### Extended to 23 listings (2026-12-01, after publication review)

**Why.** Nine listings were too few to say whether the first-day fall was more than chance, and none matched SpaceX's staggered design. Fifteen more big US IPOs with a dated main lockup expiry were added (data/macro/ipo_lockups.csv, kind main, with sources and estimated release size). Direct listings (no lockup) were excluded.

**Method.** Engine `around` (added 2026-12-01; pivot = last close before the first free day):

```
./engine/target/release/mkviz-engine around data/macro/ipo_<ticker>.csv --dates <expiry> --before 30 --forward 30,90
```

S&P 500 over the same three months from data/macro/ipo_gspc.csv.

| Listing | First free day | Month before | First day | Month after | Three months | S&P 500, three months |
|---|---|---|---|---|---|---|
| Visa | 2011-03-25 | -0.3% | -0.8% | +7.0% | +3.6% | -2.0% |
| GM | 2011-05-23 | +0.7% | -0.7% | -3.9% | -28.9% | -15.7% |
| Facebook | 2012-11-14 | +1.7% | +12.6% | +35.0% | +37.8% | +10.5% |
| Hilton | 2014-06-12 | -0.8% | -1.4% | +6.6% | +10.8% | +2.7% |
| Alibaba | 2015-09-21 | -3.6% | -2.8% | +5.7% | +25.7% | +2.4% |
| Snap | 2017-08-14 | -22.5% | +6.5% | +27.0% | +7.9% | +5.8% |
| Moderna | 2019-06-05 | -28.2% | -9.1% | -23.2% | -23.6% | +3.7% |
| Lyft | 2019-08-19 | -22.2% | -1.5% | -11.1% | -18.0% | +8.0% |
| Pinterest | 2019-10-15 | -10.7% | -1.4% | -24.4% | -24.3% | +10.9% |
| Zoom | 2019-10-15 | -10.2% | +0.4% | -4.3% | +4.6% | +10.9% |
| Uber | 2019-11-06 | -7.7% | -3.9% | -0.6% | +37.5% | +7.3% |
| Peloton | 2020-02-24 | -16.4% | +4.0% | -3.8% | +79.7% | -11.5% |
| Snowflake | 2021-03-05 | -18.3% | -3.7% | -4.9% | -4.2% | +11.3% |
| Unity | 2021-02-08 | -12.0% | -2.9% | -22.3% | -30.5% | +8.9% |
| DoorDash | 2021-05-18 | -10.5% | +3.6% | +23.0% | +40.3% | +7.6% |
| Airbnb | 2021-05-17 | -21.0% | -6.2% | +5.6% | +8.2% | +7.0% |
| Bumble | 2021-08-10 | -9.8% | -3.0% | +15.8% | +8.7% | +6.1% |
| Coupang | 2021-08-13 | -22.5% | -0.8% | -12.2% | -14.5% | +4.2% |
| Robinhood | 2021-12-01 | -25.6% | -7.7% | -31.5% | -54.6% | -5.7% |
| Toast | 2022-02-17 | -5.2% | -5.8% | -14.6% | -42.6% | -12.3% |
| Rivian | 2022-05-09 | -25.8% | -20.9% | +3.5% | +23.9% | +0.5% |
| Arm | 2024-03-12 | +10.0% | +2.2% | +3.5% | +10.4% | +4.7% |
| Instacart | 2024-02-15 | +14.4% | -4.0% | +31.0% | +20.2% | +6.1% |
| Reddit | 2024-08-09 | -20.8% | -3.7% | +3.5% | +139.2% | +12.3% |

**Totals (23; Visa dropped).** Visa's last release was a charter transfer restriction on class C shares, and its board freed the last of them early on Feb. 7, 2011, not a lockup expiry like the others; measured from Feb. 7 it rose on the first day. It stays in the table for reference. Month before: 19 lower, median 11% down. First day: 17 lower, median 3% down; 17 or more of 23 on a coin flip has probability 2%. A month later 11 higher; three months later 14 higher, 13 beat the S&P 500.

**Size.** Release as a share of shares outstanding is reported for some and estimated from filings for others (notes in the CSV). The 12 releases of at least four-fifths had a median first-day fall of 4%, the other 11 1% (rank correlation about -0.36; Rivian and Moderna carry much of it). The smallest main release in the set is Hilton's first third, about 28%; SpaceX's Dec. 8 step is about 6%.

**SpaceX's own steps in days of trading** (release over average volume of the 30 sessions before): Aug. 6 11.2, Oct. 22 13.4, Dec. 8 7.4. First days against the Nasdaq-100 (data/macro/index_ndx_2026.csv): Aug. 6 SpaceX up 6%, index down 0%; Oct. 22 SpaceX down 9%, index down 3%, after a 8% rise on Oct. 21, the day after results.

**Limits added.** Many expiries were set by an earnings date (DoorDash, Coupang, Toast, Instacart, Reddit, Unity, Snowflake, Airbnb, Snap), so first-day moves mix lockup and results; Toast's and Bumble's dates are worked out from prospectus terms; Hilton uses the first third of Blackstone's shares; Snap uses the larger Aug. 14 wave.

### Limits
- Nine listings; overlapping market moves (2011, 2022) dominate some rows.
- Several listings had early or staggered releases, so some insider selling happened before the main date.
- A month is a choice; three months after, seven of nine were above the pivot close.
- Lockup terms for Snowflake, Airbnb and SpaceX's early tranches are tied to earnings dates, so results news overlaps the window.
- SpaceX's share counts are from the prospectus as reported; float figures differ across sources.

### Sources
- data/macro/ipo_lockups.csv (per-row URLs: SEC prospectuses, Reuters, Bloomberg, CNBC, TechCrunch, Motley Fool, TIKR)
- Yahoo Finance price histories for each ticker and ^GSPC

### Builds on and leads to
- Builds on the first version of this page (nine big listings a year after day one).
- Open: lockup returns for a larger set of IPOs; trading volume around the unlock day.

### Cite
MKViz (2026). *SpaceX lockup expiration dates and what 23 big IPOs did next.* https://mkviz.com/spacex-stock/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## spacex-lockup-schedule

Data: [spacex-lockup-schedule.csv](spacex-lockup-schedule.csv) · settings: [spacex-lockup-schedule.json](spacex-lockup-schedule.json)

![spacex-lockup-schedule](spacex-lockup-schedule.svg)

```
./engine/target/release/mkviz-engine figure hbars - --highlight 'Dec. 8' --rows 'Aug. 6, 2026:0.91;Aug. 20:0.32;Sept. 9:0.32;Sept. 10:0.06;Sept. 24:0.33;Oct. 9:0.33;Oct. 22:1.3;Oct. 24:0.33;Dec. 8:0.80;After Q4 results*:0.35;Mar. 18, 2027:0.18;After Q1 results*:0.35;May 17, 2027:0.18;June 12, 2027:6.75;After Q2 2027 results*:0.35' --title 'SpaceX shares coming free, by date (billions)' --unit B --out spacex-lockup-schedule.svg
```

## ipo-lockups

Data: [ipo-lockups.csv](ipo-lockups.csv) · settings: [ipo-lockups.json](ipo-lockups.json)

![ipo-lockups](ipo-lockups.svg)

```
./engine/target/release/mkviz-engine figure rowdots - --line '-0.028|Median first day' --marks 'Month before,First day' --rows 'Rivian 2022:-0.258,-0.209;Moderna 2019:-0.282,-0.091;SpaceX Oct. 2026:0.03,-0.091;Robinhood 2021:-0.256,-0.077;Airbnb 2021:-0.21,-0.062;Toast 2022:-0.052,-0.058;Instacart 2024:0.144,-0.04;Uber 2019:-0.077,-0.039;Reddit 2024:-0.208,-0.037;Snowflake 2021:-0.183,-0.037;Bumble 2021:-0.098,-0.03;Unity 2021:-0.12,-0.029;Alibaba 2015:-0.036,-0.028;Lyft 2019:-0.222,-0.015;Hilton 2014:-0.008,-0.014;Pinterest 2019:-0.107,-0.014;Coupang 2021:-0.225,-0.008;GM 2011:0.007,-0.007;Zoom 2019:-0.102,0.004;Arm 2024:0.1,0.022;DoorDash 2021:-0.105,0.036;Peloton 2020:-0.164,0.04;SpaceX Aug. 2026:-0.276,0.061;Snap 2017:-0.225,0.065;Facebook 2012:0.017,0.126' --title '23 big IPOs and SpaceX'\''s two big steps, around the first day insiders could sell' --out ipo-lockups.svg
```
