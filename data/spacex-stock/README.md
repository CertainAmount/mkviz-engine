# [SpaceX Lockup Expiration: What 9 Big IPOs Did When Insiders Could Sell](https://mkviz.com/spacex-stock/)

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
MKViz (2026). *SpaceX lockup expiration: what nine big IPOs did when insiders could sell.* https://mkviz.com/spacex-stock/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ipo-lockups

Data: [ipo-lockups.csv](ipo-lockups.csv) · settings: [ipo-lockups.json](ipo-lockups.json)

![ipo-lockups](ipo-lockups.svg)

```
./engine/target/release/mkviz-engine figure rowdots - --marks 'Month before,First day,Three months after' --rows 'Visa 2011:-0.003,-0.008,0.036;GM 2011:0.007,-0.007,-0.289;Facebook 2012:0.017,0.126,0.378;Alibaba 2015:-0.036,-0.028,0.257;Uber 2019:-0.077,-0.039,0.375;Snowflake 2021:-0.183,-0.037,-0.042;Airbnb 2021:-0.210,-0.062,0.082;Rivian 2022:-0.258,-0.209,0.239;Arm 2024:0.100,0.022,0.104' --title 'Nine big IPOs around the day insiders could first sell' --out ipo-lockups.svg
```
