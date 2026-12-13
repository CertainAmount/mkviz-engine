# [How Much Is Big Tech Spending on AI? 91 Cents of Every Cash Dollar](https://mkviz.com/ai-spending-tracker/)

## Research note

**Question.** How much of their own cash are the four biggest AI builders putting into data centers and equipment, how are they paying for the part their cash doesn't cover, how does the whole economy's spending on computers compare with the dot-com peak, and where does the memory-chip cycle stand?

**Short answer.** Over the four quarters to Sept. 30, 2026, Microsoft, Alphabet, Amazon and Meta spent $615 billion on property and equipment, 91% of the $677 billion their operations brought in as cash. The median for every four-quarter window since mid-2018 is 43%; the highest before 2025 was 55% (2022). Over the same four quarters they borrowed a net $269.5 billion and bought back $26.9 billion of stock, against -$16.9 billion and $109.9 billion in calendar 2024. US business investment in computers and peripheral equipment reached 1.55% of GDP in the third quarter of 2026, the highest in the series since 1959 (dot-com high 1.05%, second quarter of 1999). The broader category, information processing equipment, was 2.84% of GDP against its record 2.91% (fourth quarter of 2000). Micron's quarterly revenue is 14.7 times its 2023 low; its three earlier booms since 2012 ran 1.8 times to 2.9 times.

### Definitions
- Big Four: Microsoft, Alphabet, Amazon, Meta, the four largest builders of AI data centers that report quarterly in US dollars. Oracle is left out of the totals because its fiscal quarters end a month earlier (May, August, November, February) and would mix periods; its own ratio is in the company table of the open data.
- Capital spending: cash paid for property and equipment from each cash-flow statement (XBRL `PaymentsToAcquirePropertyPlantAndEquipment`; Amazon `PaymentsToAcquireProductiveAssets`, the gross "purchases of property and equipment" line, before proceeds and incentives). It is all capital spending, not only AI: companies don't report an AI-only number. Equipment taken on finance leases is not cash spending and is left out, so the totals are lower than the "capex including finance leases" some companies quote (Microsoft most of all).
- Operating cash flow: `NetCashProvidedByUsedInOperatingActivities`. 10-Q filings report it year to date; quarters are differences of the year-to-date figures (adapter `msci/adapters/us_edgar.py`).
- Four quarters: the sum of the latest four quarters for each company, only when the four quarters are consecutive (a window spanning 265-280 days from first to last quarter end). The first complete window ends June 30, 2018: earlier filings leave gaps (Microsoft mid-2016, Amazon mid-2017).
- Net borrowing: cash from issuing debt minus cash used to repay debt, from each cash-flow statement. Alphabet: `ProceedsFromDebtNetOfIssuanceCosts` minus `RepaymentsOfDebtAndCapitalLeaseObligations` (repayments include finance-lease principal, so its net borrowing is slightly understated). Amazon: long-term debt only (`ProceedsFromIssuanceOfLongTermDebt` minus `RepaymentsOfLongTermDebt`); its short-term borrowing and repayment, which nets to little over a year, is left out. Microsoft: debt maturing in more than three months. Meta: `ProceedsFromIssuanceOfLongTermDebt`; Meta reported no repayments in the period. When a company leaves a cash-flow line out of its first-quarter report (nothing to report) and it first appears in the six-month total, the first quarter counts as zero (Meta's April 2026 bonds, $24.9 billion, and May 2023 bonds); a claim check found the April 2026 issue missing before this rule. Financing that sits outside the balance sheet, such as joint ventures that own a data center and lease it back, is not counted.
- Buybacks: `PaymentsForRepurchaseOfCommonStock`. Amazon reported none in the period.
- Computers share of GDP: BEA private fixed investment in computers and peripheral equipment (FRED B935RC1Q027SBEA), nominal, seasonally adjusted annual rate, divided by nominal GDP (FRED GDP), quarterly from 1959. Servers bought for AI data centers fall in this category.
- Information processing equipment share: the same with FRED Y034RC1Q027SBEA (computers and peripherals, communication equipment, medical and other instruments, office equipment), quarterly from 1947. Communication equipment was the center of the 1990s telecom build-out, which is why this is the closer like-for-like yardstick for 2000.
- Micron busts: every fall of 20% or more in quarterly revenue from its prior record, followed to the low and to a new record (engine `drawdowns --threshold 0.2`). Booms are low to next record.
- Dividends: `PaymentsOfDividendsCommonStock`, `PaymentsOfDividends` or `PaymentsOfOrdinaryDividends` (Alphabet switched names in mid-2026; the adapter fills a quarter left empty by the switch from the combined concepts). Amazon pays none.
- Era start: the lowest quarter of the information processing equipment share before each boom, found in the data, not chosen: first quarter of 1991 (2.08%) and third quarter of 2023 (1.70%).
- Re-scan: with these definitions all 34 consecutive four-quarter windows from June 2018 to September 2026 were used; windows before mid-2018 were dropped because a quarter is missing for Microsoft (mid-2016) or Amazon (mid-2017), not because of their values. All 319 GDP quarters (1947-2026) and 271 computer quarters (1959-2026) were used. Micron: all 69 quarters from December 2008; four falls of 20% or more, none dropped; two shallower dips (2014, 3%; 2025, 8%) are below the threshold and not counted as busts.

### Data
- SEC EDGAR XBRL company facts for MSFT (CIK 789019), GOOGL (1652044), AMZN (1018724), META (1326801), MU (723125), NVDA (1045810), ORCL (1341439), synced Nov. 29, 2026. Latest quarters: Sept. 30, 2026 for the Big Four, Sept. 3, 2026 for Micron (fiscal fourth quarter, derived as the fiscal year minus the first three quarters), July 26, 2026 for Nvidia.
- BEA via FRED: GDP, B935RC1Q027SBEA, Y034RC1Q027SBEA to the third quarter of 2026 (advance estimate, revised in later releases).

### Method

```
./engine/target/release/mkviz-engine position data/macro/sec_big4_capex_ttm.csv --per data/macro/sec_big4_ocf_ttm.csv
./engine/target/release/mkviz-engine position data/macro/sec_big4_capex_ttm.csv --per data/macro/sec_big4_ocf_ttm.csv --to 2024-12-31
./engine/target/release/mkviz-engine position data/macro/fred_B935RC1Q027SBEA.csv --per data/macro/fred_GDP.csv
./engine/target/release/mkviz-engine position data/macro/fred_Y034RC1Q027SBEA.csv --per data/macro/fred_GDP.csv
./engine/target/release/mkviz-engine drawdowns data/macro/sec_mu_revenue_q.csv --threshold 0.2
python tools/big4_ttm.py   # four-quarter sums: capex, ocf, buybacks, dividends, net borrowing
./engine/target/release/mkviz-engine figure uses data/macro/sec_big4_ocf_ttm_bn.csv --borrow data/macro/sec_big4_netborrow_ttm_bn.csv --capex data/macro/sec_big4_capex_ttm_bn.csv --buybacks data/macro/sec_big4_buybacks_ttm_bn.csv --dividends data/macro/sec_big4_dividends_ttm_bn.csv --dates 2019-12-31,…,2025-12-31,2026-09-30
./engine/target/release/mkviz-engine figure eras data/macro/bea_infoequip_share_gdp.csv --starts 1991-01-01,2023-07-01 --years 14 --suffix % --decimals 2
./engine/target/release/mkviz-engine figure underwater data/macro/sec_mu_revenue_q.csv --lines 0.2
```

`tools/big4_ttm.py` builds the four-quarter sums from `data/fundamentals/US.csv` (34 windows, June 2018 to September 2026). New in the engine for this note: `figure uses` (money in vs money out per period), `figure eras` (two booms as levels on one clock from the low before each), `--times` (scale a ratio), and a billions-of-dollars unit for `arrows` and `lines`.

### Results

**1. Spending against cash.** Big Four capital spending as a share of operating cash flow, four quarters to:

| Window ends | Capital spending | Operating cash | Share | Cash left | Buybacks | Net borrowing |
|---|---|---|---|---|---|---|
| Sept. 2026 | $615B | $677B | 91% | $61B | $27B | $270B |
| June 2026 | $511B | $660B | 77% | $150B | $43B | $199B |
| March 2026 | $434B | $617B | 70% | $183B | $66B | $152B |
| Dec. 2025 | $376B | $581B | 65% | $204B | $94B | $67B |
| Sept. 2025 | $330B | $537B | 61% | $207B | $102B | $5B |
| Dec. 2024 | $228B | $458B | 50% | $230B | $110B | -$17B |
| Dec. 2023 | $147B | $360B | 41% | $213B | $101B | $16B |
| Dec. 2022 | $151B | $273B | 55% | $122B | $122B | $23B |
| Dec. 2021 | $128B | $280B | 46% | $152B | $124B | $11B |
| Dec. 2019 | $69B | $183B | 38% | $114B | $42B | -$4B |

Lowest share: 38% (2019). Median of all 34 windows: 43%. Latest is the highest (rank 1 of 34). By company, four quarters to Sept. 30, 2026: Amazon 128%, Alphabet 89%, Meta 78%, Microsoft 69% (cash purchases only; Microsoft also adds large finance leases). Calendar-year net borrowing 2019-2024 ranged from -$16.9 billion to $22.7 billion.

What the 2022 bump was: operating cash flow fell that year (Amazon's turned weak) while spending kept rising, so the ratio rose without a jump in spending. The 2025-26 rise is the opposite: cash flow grew $676.8 billion vs $458.1 billion in 2024, and spending grew much faster.

**1b. Each dollar of cash earned (engine `figure uses --per-dollar`).** Out of each dollar of operating cash, four quarters to Sept. 30, 2026: capital spending 91%, buybacks and dividends 10% (2022: 52%), net borrowing 40% (highest calendar year 2019-2024: 8%, 2022). Spending grew 87% over the year to the third quarter of 2026 while revenue grew 19% (2024: 39% vs 15%; 2025: 66% vs 14%).

**2. The dot-com yardstick.** Share of GDP:

| | Computers and peripherals | Information processing equipment |
|---|---|---|
| Q2 1999 | 1.05% (high before 2025) | |
| Q4 2000 | 1.00% | 2.91% (record) |
| Q4 2002 | 0.69% | 2.08% |
| Q3 2024 | 0.66% | 1.80% |
| Q3 2026 | 1.55% (record) | 2.84% (rank 4 of 319 quarters) |

Information processing equipment spending grew 41.7% in the year to the third quarter of 2026; the fastest year in 1995-2000 was 16.9%. After the fourth quarter of 2000 it fell 24.4% in dollars over two years (to the fourth quarter of 2002) and first got back above the 2000 level in the first quarter of 2007. Computers and peripherals grew 73.5% in the latest year.

**3. Memory-chip cycle (Micron quarterly revenue).**

| Bust | Peak quarter | Peak | Low quarter | Fall | Years back to peak |
|---|---|---|---|---|---|
| 2010-12 | Sept. 2010 | $2.5B | Nov. 2012 | 26.4% | 3.0 |
| 2014-16 | Dec. 2014 | $4.6B | June 2016 | 36.6% | 2.2 |
| 2018-19 | Aug. 2018 | $8.4B | May 2019 | 43.3% | 3.8 |
| 2022-23 | June 2022 | $8.6B | March 2023 | 57.3% | 2.5 |

Booms, low to next peak: 2012-14 2.5 times, 2016-18 2.9 times, 2019-22 1.8 times, 2023-26 14.7 times so far (6.3 times the 2022 record). Each of the four busts was deeper than the one before. Fiscal 2026 revenue: $133.2 billion. Nvidia revenue, four quarters to July 2026: $303 billion.

### Limits
- All capital spending, not only AI. The share going to AI data centers is not disclosed; company statements put most of the increase there.
- Four companies are not the whole AI build-out (Oracle, CoreWeave, xAI, sovereign and private-credit projects are outside). The GDP measure covers all US businesses but not data-center buildings (structures), and it is the BEA's first estimate for the third quarter.
- Net borrowing is gross issuance minus repayment as each company tags it; definitions differ slightly (see above). Off-balance-sheet financing is not counted, so borrowing tied to the build-out is if anything understated.
- Eight booms and busts in one company's revenue is a small sample; Micron's history in machine-readable filings starts in 2008.
- No forecast is made here. The tables say where each measure stands against its own history.

### Next
- Update after the Big Four's fourth-quarter 2026 reports (late January to early February 2027) and the BEA's fourth-quarter GDP release.
- Add depreciation growth against revenue growth (the author's third check) and Oracle's own row in the table.
- Micron results (section 3) move to the memory-chip-cycle long-tail page (site map C4.3); both round-1 readers read them as a detour from the spending question. The author's volume-or-price check and 2018 memory-kit receipt (e0215) are kept for that page.
- Add data-center construction spending (Census) as a structures counterpart to the equipment measure.

### Cite
MKViz, "AI spending tracker" research note, Nov. 29, 2026, https://mkviz.com/ai-spending-tracker/. Data and code: the public engine repository (CC BY 4.0).

### Merged from /ai-stocks/ (2026-12-13, 301)

The cloud payback, the 25 finished investment booms since 1947 and the Nasdaq-100 clock moved here with the page. Their definitions, data and engine commands stay in the [ai-stocks research note](ai-stocks.md). Refreshed for this page:
- Nasdaq-100 from Nov. 30, 2022 to Dec. 11, 2026: 119% over 1,472 days, against 302% at the same age from Aug. 9, 1995; 15.7% below the Oct. 6, 2026 record (FRED NASDAQ100).
- Computers' share of GDP since the boom crossed the 40% mark (2025 Q1, 0.736%) to 2026 Q3 (1.552%): up 111%, against a median further rise of 20% for finished booms (same starting point, so the two compare).
- Tech booms (computers and information equipment): two of five fell a fifth or more against GDP, one in dollars (dot-com).
- Not moved: the retirement-account loss table (outside this page's question) and the DRAM paragraph (the memory-chip-cycle page owns it; the Micron merge is on hold for the user's decision).

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ai-cash-dollar

Data: [ai-cash-dollar.csv](ai-cash-dollar.csv) · settings: [ai-cash-dollar.json](ai-cash-dollar.json)

![ai-cash-dollar](ai-cash-dollar.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## ai-cloud-profit

Data: [ai-cloud-profit.csv](ai-cloud-profit.csv) · settings: [ai-cloud-profit.json](ai-cloud-profit.json)

![ai-cloud-profit](ai-cloud-profit.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## ai-dotcom-eras

Data: [ai-dotcom-eras.csv](ai-dotcom-eras.csv) · settings: [ai-dotcom-eras.json](ai-dotcom-eras.json)

![ai-dotcom-eras](ai-dotcom-eras.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## ai-boom-falls

Data: [ai-boom-falls.csv](ai-boom-falls.csv) · settings: [ai-boom-falls.json](ai-boom-falls.json)

![ai-boom-falls](ai-boom-falls.svg)

```
./engine/target/release/mkviz-engine figure boomfalls - --line -0.2 --line-label 'A fifth below the top' --rows 'Oil and gas wells:-0.87,-0.447,-0.295,-0.5,-0.787,-0.606|open;Homes:-0.263,-0.355,-0.458,-0.336,-0.265;Business structures:-0.386,-0.402,-0.179;Transport equipment:-0.36,-0.275,-0.391,-0.405,-0.506|open;Industrial machinery:-0.273;Computers:-0.152,-0.294,-0.389@Dot-com|open;Information equipment:-0.106,-0.189|open' --title 'How far spending fell after each US investment boom' --out ai-boom-falls.svg
```
