# [Gold Price Is Down 24%. Every Fall This Deep Took Years to Recover](https://mkviz.com/gold-price/)

## Research note

**Question.** How long do gold slumps last, and what did past falls do once they got as deep as the one under way in November 2026?

**Short answer.** Since the August 1971 end of the fixed gold price, gold's monthly average fell 20% or more from a record five times before 2026. Two stopped near 21% (1973, 2008) and set a new record six and 18 months after their peaks. Three went to 39-62% (1974, 1980, 2011) and took about 3.25, nine and 26 years. In November 2026 so far the average is 24% below February's peak, past where the two quick ones turned; none of the three that got this deep got back to its record within two years of first reaching it (fewest 31 months).

### Definitions
- Gold price: the World Bank's monthly average (Pink Sheet, US dollars per troy ounce), August 1971 to November 2026 (the November value is the World Bank's official figure, published early December; until Dec. 6 this note used the Nov. 2-23 futures average, 3,901).
- Fall: every stretch at least 20% below the prior record monthly average, followed to its lowest month and to the first month at or above the old record.
- Other definitions: the daily view (futures closes) puts the record at $5,318.40 on Jan. 29, 2026 and the Nov. 23 close 30% below it. Daily falls are deeper than monthly ones because averaging smooths spikes; the post names both and uses monthly averages for every comparison with history, since daily data does not reach back to 1971 in our set.
- Re-scan: with the monthly definition, every fall of 20% or more since August 1971 was kept: five finished (1973, 1974, 1980, 2008, 2011) and the one under way. None was dropped.

### Data
- World Bank, Commodity Price Data (Pink Sheet), monthly gold price, 1960 to November 2026 (data/macro/wb_gold.csv).
- Yahoo Finance, COMEX gold futures (GC=F), daily closes to Dec. 3, 2026 (data/macro/macro_gold.csv).
- FRED: CPIAUCSL (inflation adjustment), NASDAQCOM (crash comparison below).

### Method

```
python -m msci.cli worldbank gold Gold
(head -1 wb_gold.csv; rows from 1971-08) > gold-monthly-input.csv   # the shared input also carries a December month-to-date futures row
grep -v gcf-mtd gold-monthly-input.csv > gold-monthly-official.csv   # official World Bank months only, through November 2026
./engine/target/release/mkviz-engine figure underwater gold-monthly-official.csv --lines 0.2 --out gold-underwater.svg
./engine/target/release/mkviz-engine figure paths gold-monthly-official.csv --dates 1973-07-01,1974-12-01,1980-01-01,2008-03-01,2011-09-01,2026-02-01 --days 1100 --labels "1973,1974,1980,2008,2011,2026" --out gold-after-peaks.svg
```
(The paths end-label spacing was added to the engine for this note.)

### Results

| Record month | Low | Depth | Months record to first 22% below | Months record to back at or above the record |
|---|---|---|---|---|
| Jul. 1973 | Nov. 1973 | -20.8% | never got that deep | 6 |
| Dec. 1974 | Aug. 1976 | -40.2% | 10 | 39 |
| Jan. 1980 | Jul. 1999 | -62.1% | 3 | 316 |
| Mar. 2008 | Nov. 2008 | -21.4% | never got that deep | 18 |
| Sep. 2011 | Dec. 2015 | -39.3% | 21 | 106 |
| Feb. 2026 | (under way) | -23.9% so far | 9 | not yet |

From first reaching 22% to back at the record: 1974 fall 29 months (Oct. 1975 to Mar. 1978, when the monthly average matched the 1974 record; it topped it in July 1978), 2011 fall 85 months, 1980 fall 313 months (matched May 2006, topped April 2007).

After inflation (CPI), gold's January 1980 peak was not topped until 2025, about 45 years later.

Gold during big stock falls (moved here from the post's first version; its own question): over 14 Nasdaq falls of 20% or more since 1971 (2007-09 included), gold rose over the same months in eight, median change +0.9%; it rose +22.4% in 2007-09 and fell -24.2% in the 1981-82 fall, when interest rates were very high.

Selling costs and US tax (moved here from the post's first version): coins and bars sell below the quoted price plus dealer fees; physical-gold funds charge a yearly fee; long-term gains on physical gold and grantor-trust gold funds are taxed as collectibles at up to +28%, against a top +20% on most stocks (IRS Topic 409; SPDR Gold Trust 10-K). IRAs generally can't hold collectibles, but certain US gold coins and bullion held by the trustee are an exception.

### Limits
- Five finished falls, three of them past today's depth: too few for a rule.
- Monthly averages blur the exact turn; the November figure is a partial-month futures average, not the World Bank's number.
- Prices in dollars, not adjusted for inflation except where stated.

### Sources
- World Bank, Commodity Markets (Pink Sheet): https://www.worldbank.org/en/research/commodity-markets
- Yahoo Finance, Gold futures (GC=F) history: https://finance.yahoo.com/quote/GC%3DF/history/
- FRED, CPIAUCSL: https://fred.stlouisfed.org/series/CPIAUCSL ; NASDAQCOM: https://fred.stlouisfed.org/series/NASDAQCOM
- Federal Reserve History, Nixon ends convertibility of US dollars to gold: https://www.federalreservehistory.org/essays/gold-convertibility-ends
- IRS, Topic no. 409: https://www.irs.gov/taxtopics/tc409 ; IRS, Investments in collectibles in individually directed qualified plan accounts: https://www.irs.gov/retirement-plans/investments-in-collectibles-in-individually-directed-qualified-plan-accounts
- SPDR Gold Trust 10-K: https://www.sec.gov/Archives/edgar/data/1222333/000143774925036305/gld20250930_10k.htm

### Builds on and leads to
- Builds on [Is the dollar getting weaker?](https://mkviz.com/dollar-weaker-2026/) (the dollar side of gold).
- Open: a gold data page with the record and every fall (C5.2); gold in recessions; gold and Fed rate cuts.

### Cite
MKViz (2026). *How long do gold slumps last?* https://mkviz.com/gold-price/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/gold-price

### Update, Dec. 6, 2026 (World Bank November average)

- November 2026 official average $3,821, -23.9% from the February peak (5,020). The futures close on Dec. 3 was $3,729.70, -29.9% from the Jan. 29 record close.
- Depth nine months after each record (monthly averages; 1973's fall had already ended):

| Record month | Nine months later | Depth then |
|---|---|---|
| Jul. 1973 | Apr. 1974 | above the record (new high) |
| Dec. 1974 | Sep. 1975 | -21.7% |
| Jan. 1980 | Oct. 1980 | -2.1% |
| Mar. 2008 | Dec. 2008 | -15.7% |
| Sep. 2011 | Jun. 2012 | -9.8% |
| Feb. 2026 | Nov. 2026 | -23.9% |

- Months from first reaching today's 24% depth to a new record: 1974 fall 31 (Dec. 1975 to Jul. 1978), 2011 fall 85 (Jun. 2013 to Jul. 2020), 1980 fall 314 (Feb. 1981 to Apr. 2007). The two quick falls (1973, 2008) never got this deep.
- What moved alongside, February to November 2026 monthly averages (FRED): 10-year TIPS real yield +1.82% to +2.77%; broad dollar index (DTWEXBGS) +4.1%; S&P 500 +7.2%; 2-year Treasury yield 3.47% to 4.68%.
- Cushion test: Oct. 6 to Dec. 3, 2026, the S&P 500 (FRED SP500) fell 1% or more on nine trading days; gold futures (GC=F) closed higher on three. Correlation of daily changes over the same days 0.58 (0.42 since Feb. 1). Daily gold history in our store starts Sep. 2025, so no long base rate here; the long real-yield test is on the gold price history note.
- Limits: nine months is one point on each path; the 1974 fall was nearly as deep at that age. Six falls are not a distribution.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## gold-underwater

Data: [gold-underwater.csv](gold-underwater.csv) · settings: [gold-underwater.json](gold-underwater.json)

![gold-underwater](gold-underwater.svg)

```
./engine/target/release/mkviz-engine figure underwater gold-monthly-official.csv --lines 0.2 --out gold-underwater.svg
```

## gold-after-peaks

Data: [gold-after-peaks.csv](gold-after-peaks.csv) · settings: [gold-after-peaks.json](gold-after-peaks.json)

![gold-after-peaks](gold-after-peaks.svg)

```
./engine/target/release/mkviz-engine figure paths gold-monthly-official.csv --dates 1973-07-01,1974-12-01,1980-01-01,2008-03-01,2011-09-01,2026-02-01 --days 1100 --labels 1973,1974,1980,2008,2011,2026 --out gold-after-peaks.svg
```
