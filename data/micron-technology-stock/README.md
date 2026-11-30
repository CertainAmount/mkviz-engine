# [Memory Shortage: After Every Past Boom, RAM Prices Roughly Halved](https://mkviz.com/micron-technology-stock/)

## Research note

**Question.** Why is Micron's stock down so far while its sales are at a record, and what did the stock do around each past top and bottom in its sales?

**Short answer.** Micron's quarterly revenue was a record $54.2 billion in the quarter to Sept. 3, 2026, 4.8 times a year earlier and 14.7 times its March 2023 low; its stock closed 47% below its June 25, 2026 record on Nov. 27, 2026. Since 2008 revenue fell 20% or more from a record four times; in all four the stock's low came before revenue's low. In the 2014, 2018 and 2022 cycles the stock topped 0 to 4.60 months months before revenue and was at most 23% below its high when revenue topped; in 2010 it topped 5.5 months after. Earlier booms ran 1.8 times to 2.9 times from low to record.

### Definitions
- Revenue cycle: every fall of 20% or more in Micron's quarterly revenue from its prior record (engine `drawdowns --threshold 0.2` on the revenue series), from the record quarter to the lowest quarter, ended when revenue sets a new record.
- Stock top for a cycle: the highest daily close from 730 days before the revenue record quarter's end date to 183 days after it. Stock low: the lowest close from that top until revenue set a new record (engine `leadlag`, `--lookback 730`).
- Months: days between dates divided by 30.44, counted from the end date of the record revenue quarter. Revenue is quarterly, so a top inside a quarter can be off by up to three months; the stock is daily.
- Open row: revenue's latest quarter is a record, so there is no known top yet; the stock's top is the highest close since 730 days before that quarter, and the fall is to the latest close.
- Boom size: the latest record against the lowest quarter before it (2012 low to 2014 high, 2016 low to 2018 high, 2019 low to 2022 high; now the 2023 low), from the AI spending tracker note.
- Stock falls of 40% or more (second table): daily closes since 1990, peak to low, ended at a new record (engine `drawdowns --threshold 0.4`), as in the first version of this page.
- Re-scan: all 69 quarters of revenue from December 2008 to September 2026 were used; four falls of 20% or more qualify (2010-12, 2014-16, 2018-19, 2022-23); two shallower dips (2014, 3%; 2025, 8%) are below the threshold. The stock series covers every trading day from Jan. 2, 1990 to Nov. 27, 2026. No cycle was dropped.

### Data
- Micron quarterly revenue, SEC EDGAR XBRL company facts (10-Q, 10-K; the fiscal fourth quarter is the year minus the first three quarters), through the quarter to Sept. 3, 2026 → `data/macro/sec_mu_revenue_q.csv`.
- Micron daily close, Yahoo Finance (adjusted for splits), Jan. 2, 1990 to Nov. 27, 2026 → `data/macro/stock_mu.csv`.
- Guidance: Micron's fiscal fourth quarter 2026 press release (8-K): revenue of $61.5 billion, plus or minus $1.5 billion, for the quarter to late November 2026.

### Method

```
./engine/target/release/mkviz-engine drawdowns data/macro/sec_mu_revenue_q.csv --threshold 0.2
./engine/target/release/mkviz-engine leadlag data/macro/stock_mu.csv --other data/macro/sec_mu_revenue_q.csv
./engine/target/release/mkviz-engine figure leadlag data/macro/stock_mu.csv --other data/macro/sec_mu_revenue_q.csv --out micron-tops.svg
./engine/target/release/mkviz-engine drawdowns data/macro/stock_mu.csv --threshold 0.4
```

### Results

| Revenue cycle | Revenue top | Stock top (months before revenue top) | Stock at revenue top, from its high | Stock low | Stock fall | Revenue low | Revenue fall | Stock low before revenue low (months) |
|---|---|---|---|---|---|---|---|---|
| 2010-12 | Sept. 2010 | Feb. 2011 (-5.5) | -42% (top came later) | Oct. 2011 | -63% | Nov. 2012 | -26% | 13.9 |
| 2014-16 | Dec. 2014 | Dec. 2014 (0) | -1% | May 2016 | -74% | June 2016 | -37% | 0.7 |
| 2018-19 | Aug. 2018 | May 2018 (3.1) | -16% | Dec. 2018 | -54% | May 2019 | -43% | 5.2 |
| 2022-23 | June 2022 | Jan. 2022 (4.6) | -23% | Sept. 2022 | -50% | March 2023 | -57% | 5.2 |
| Now | Sept. 2026 (latest, record) | June 2026 (2.3) | -21% | | -47% so far (Nov. 27) | | | |

**Quarterly revenue growth from the quarter before:** 75% (to Feb. 2026), 74% (May), 31% (Sept.); the guidance midpoint $61.5 billion implies 13% for the quarter to late November.

**Stock falls of 40% or more since 1990:** six finished; two years after the peak the stock was still below it in three (1995, 2000, 2022; corrected from four on 2026-11-30); the 2000 fall (98%) took about 21 years to regain; the 2024 fall (58%) regained its June 18, 2024 high on Sept. 12, 2025.

### Limits
- Four revenue cycles, three of them with the stock topping first; any rule from this is thin.
- Quarterly revenue dates are fiscal quarter ends (late in the quarter), so "months before" is approximate.
- The open row's top is not a revenue top; revenue may keep rising for more quarters, which would make today's fall look even earlier than past ones.
- Stock prices exclude dividends; Micron paid none for most of the period.
- Memory prices are from TrendForce press releases (reported), not a series we hold.

### Sources
- Micron Technology filings, SEC EDGAR: https://www.sec.gov/edgar/browse/?CIK=723125
- Micron fiscal Q4 2026 press release (8-K): https://www.sec.gov/Archives/edgar/data/0000723125/000072312526000018/a2026q4ex991-pressrelease.htm
- Yahoo Finance, MU history: https://finance.yahoo.com/quote/MU/history/
- TrendForce, Sept. 30, 2026 press release: https://www.trendforce.com/presscenter/news/20260930-13258.html
- Micron 10-K for fiscal 2025, risk factors: https://www.sec.gov/Archives/edgar/data/723125/000072312525000028/mu-20250828.htm

### Builds on and leads to
- Builds on the Micron revenue busts in the [AI spending tracker note](https://mkviz.com/ai-spending-tracker/) and the boom base rates on the [AI stocks page](https://mkviz.com/ai-stocks/).
- Open: the same lead-lag test for SK Hynix and Samsung memory revenue, and for the Philadelphia Semiconductor Index against industry sales (SIA).

### Cite
MKViz (2026). *Micron stock and sales: every memory cycle since 2010, tops and bottoms.* https://mkviz.com/micron-technology-stock/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/micron-technology-stock

### How the booms ended, in quarters (added 2026-11-30, pivot to the shortage question)

**Question.** Will the memory shortage end soon? Micron sells almost only memory (DRAM and NAND, 10-K), so its quarterly sales stand in, roughly, for memory prices times bits shipped. No official long-run DRAM price index exists (the BLS semiconductor PPIs mix products).

**Definition.** Quarterly growth = sales over the quarter before. For each revenue top (above), the last quarter at or before the top with growth of 10% or more, and the number of quarters from it to the top; then the quarters from the top to the revenue low.

| Top | Last 10%+ quarter | Quarters to top | Quarters falling | Fall |
|---|---|---|---|---|
| Sept. 2010 | June 2010 | 1 | 9 | 26% |
| Dec. 2014 | Nov. 2013 | 4 | 6 | 37% |
| Aug. 2018 | Nov. 2017 | 3 | 3 | 43% |
| June 2022 | June 2022 | 0 | 3 | 57% |

Now: growth 75%, 74%, 31%, guided 13%; not yet below 10%.

- Re-scan: all 67 consecutive quarterly growth rates from March 2010 to September 2026 were read; the 10% line is a choice (at 5% the counts change: 2014 would be 0 quarters, the Aug. 2014 quarter grew 6%).
- Limits: four cycles; sales are price times volume, so a sales top can lag a price top when volumes still grow; makers' own forecasts (Micron: not before 2028; SK Hynix: 2030) are reported, not tested.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## dram-falls

Data: [dram-falls.csv](dram-falls.csv) · settings: [dram-falls.json](dram-falls.json)

![dram-falls](dram-falls.svg)

```
./engine/target/release/mkviz-engine figure diverge - --highlight 'Fiscal 2026 rise' --rows 'After the 2010 top (est.):-71;After the 2014 top:-48;After the 2018 top (at least):-52;After the 2022 top:-56;Fiscal 2026 rise:180' --title 'Micron'\''s DRAM selling price: the fall after each past top, and this year'\''s rise' --unit '%' --out dram-falls.svg
```
