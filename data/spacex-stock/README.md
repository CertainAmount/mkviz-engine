# [SpaceX Lockup Expiration: Big IPOs Fell Before the Unlock, Not After](https://mkviz.com/spacex-stock/)

## Research note

**Question.** What happens to a big IPO's stock when its main lockup ends, and where does SpaceX stand before its Dec. 8, 2026 unlock?

**Short answer.** For nine big US listings since 2008 with a dated main lockup expiry, the stock fell in the 30 days before the unlock in seven (median fall 11%) and rose in the 30 days after in seven (median 8%); seven beat the S&P 500 over those 30 days. SpaceX closed at $137 on Nov. 30, 15% below its first-day close; its last scheduled tranche of the 180-day lockup, about 797.6 million shares (about 6% of shares outstanding), is released on Dec. 8, 2026.

### Definitions
- Main lockup expiry: the date the bulk of insider shares became free to sell, from the prospectus or company filings, or reputable reports (data/macro/ipo_lockups.csv, one row per release wave with sources). Visa's main expiry is the class C transfer date three years after its 2008 IPO, not a 180-day lockup; GM's is the date reported by Reuters; Facebook and Alibaba had several waves and the largest is used.
- Before / after: change in the closing price from the last close on or before 30 calendar days before the expiry to the expiry date, and from the expiry date to 30 (and 90) days after (engine `events`, which uses the last close on or before each date). The S&P 500 over the same windows from the same files.
- Re-scan: all nine listings in the earlier version of this page have a dated main expiry and were kept; SpaceX's own unlock has not happened and is reported separately.

### Data
- Daily closes from Yahoo Finance for V, GM, META, BABA, UBER, SNOW, ABNB, RIVN, ARM, SPCX and ^GSPC (data/macro/ipo_*.csv).
- Lockup dates and SpaceX's schedule: SEC prospectuses and company filings; Reuters, Bloomberg, CNBC, TechCrunch, Motley Fool and TIKR reports as listed in the CSV.

### Method

```
./engine/target/release/mkviz-engine events data/macro/ipo_<ticker>.csv --dates <expiry minus 30 days> --forward 30
./engine/target/release/mkviz-engine events data/macro/ipo_<ticker>.csv --dates <expiry> --forward 30,90
./engine/target/release/mkviz-engine figure rowdots - --rows "Visa 2011:-0.011,0.079;GM 2011:0.004,-0.032;Facebook 2012:0.145,0.199;Alibaba 2015:-0.091,0.087;Uber 2019:-0.113,0.034;Snowflake 2021:-0.213,-0.031;Airbnb 2021:-0.208,0.126;Rivian 2022:-0.413,0.308;Arm 2024:-0.119,0.013" --marks "30 days before the unlock,30 days after" --out ipo-lockups.svg
```

### Results

| Listing | Main expiry | 30 days before | 30 days after | 90 days after | S&P 500, 30 days after |
|---|---|---|---|---|---|
| Visa | 2011-03-25 | -1.1% | +7.9% | +4.5% | +1.6% |
| GM | 2011-05-22 | +0.4% | -3.2% | -29.9% | -2.3% |
| Facebook | 2012-11-14 | +14.5% | +19.9% | +22.4% | +4.3% |
| Alibaba | 2015-09-19 | -9.1% | +8.7% | +29.7% | +2.6% |
| Uber | 2019-11-06 | -11.3% | +3.4% | +43.0% | +2.2% |
| Snowflake | 2021-03-05 | -21.3% | -3.1% | -0.5% | +6.1% |
| Airbnb | 2021-05-17 | -20.8% | +12.6% | +12.1% | +1.5% |
| Rivian | 2022-05-08 | -41.3% | +30.8% | +67.2% | +3.1% |
| Arm | 2024-03-12 | -11.9% | +1.3% | +8.0% | +0.5% |

SpaceX's 180-day lockup has been releasing in steps since August (the Oct. 22 tranche of about 1.3 billion shares was the largest); the Dec. 8 tranche is the last of that pool. Elon Musk's shares stay locked until June 12, 2027, and a separate extended pool of about 1.76 billion shares unlocks in steps through mid-2027 (prospectus, as reported).

### Limits
- Nine listings; overlapping market moves (2011, 2022) dominate some rows.
- Several listings had early or staggered releases, so some insider selling happened before the main date.
- 30 days is a choice; the 90-day column shows the direction holds at a longer window for seven of nine.
- SpaceX's share counts are from the prospectus as reported; float figures differ across sources.

### Sources
- data/macro/ipo_lockups.csv (per-row URLs: SEC prospectuses, Reuters, Bloomberg, CNBC, TechCrunch, Motley Fool, TIKR)
- Yahoo Finance price histories for each ticker and ^GSPC

### Builds on and leads to
- Builds on the first version of this page (nine big listings a year after day one).
- Open: lockup returns for a larger set of IPOs; trading volume around the unlock day.

### Cite
MKViz (2026). *What happens to big IPOs when the lockup ends? Nine listings since 2008, and SpaceX.* https://mkviz.com/spacex-stock/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ipo-lockups

Data: [ipo-lockups.csv](ipo-lockups.csv) · settings: [ipo-lockups.json](ipo-lockups.json)

![ipo-lockups](ipo-lockups.svg)

```
./engine/target/release/mkviz-engine figure rowdots - --marks '30 days before the unlock,30 days after' --rows 'Visa 2011:-0.011,0.079;GM 2011:0.004,-0.032;Facebook 2012:0.145,0.199;Alibaba 2015:-0.091,0.087;Uber 2019:-0.113,0.034;Snowflake 2021:-0.213,-0.031;Airbnb 2021:-0.208,0.126;Rivian 2022:-0.413,0.308;Arm 2024:-0.119,0.013' --title 'Big IPOs: stock change in the 30 days before and after the main lockup ended' --out ipo-lockups.svg
```
