# [AI Bubble vs. Dot-Com: Far Behind in Stocks, Already There in Spending](https://mkviz.com/ai-stocks/)

## Research note

**Question.** How big is the AI boom next to the dot-com boom, measured the same way on more than one yardstick: stock prices, business spending on the equipment, and how that spending is paid for?

**Short answer.** On prices, the Nasdaq-100 is up 122% from ChatGPT's launch (Nov. 30, 2022) to Nov. 27, 2026, against 718% from Netscape's debut (Aug. 9, 1995) to the March 27, 2000 peak: about 17% of the dot-com run. At the same age (1,458 days) the dot-com run was up 284%. On spending, US business investment in information processing equipment was 2.84% of GDP in the third quarter of 2026, 98% of its record 2.91% (fourth quarter of 2000); since ChatGPT's launch (fourth quarter of 2022, 1.77%) it climbed 1.07 percentage points in 3.75 years, against 0.47 percentage points in 5.25 years from Netscape's debut (third quarter of 1995, 2.45%) to the record. On who pays, the four biggest builders' buybacks fell from 45% of their operating cash in 2022 to 4%, and net borrowing rose to 40%.

### Definitions
- Stock prices: Nasdaq-100 daily close (FRED NASDAQ100), prices only, no dividends. The dot-com run is measured from Netscape's first trading day, Aug. 9, 1995, to the index's record close on March 27, 2000; the AI run from ChatGPT's public launch, Nov. 30, 2022 (first close on or before each date). "Same age" uses the same number of calendar days.
- Spending: BEA private fixed investment in information processing equipment (FRED Y034RC1Q027SBEA: computers and peripherals, communication equipment, instruments, office equipment), nominal, divided by nominal GDP. This is all US business spending on that equipment, not only AI. Communication equipment was the core of the 1990s telecom build-out, so this is the like-for-like yardstick.
- Clock: both measures start on the same events, Netscape's debut (third quarter of 1995) and ChatGPT's launch (fourth quarter of 2022). A first draft started the spending clock at each boom's low (1991, 2023); a blind design review pointed out that mixed two clocks and made the 1990s climb look slower, so it was changed.
- Measures against dot-com (engine `figure versus`): AI stock run / dot-com run at the same age; AI stock run / full dot-com run (a finished run against an unfinished one, shown only beside the same-age figure); spending share now / record share. Ratios of percentage gains understate compounding (2.22x against 8.18x is about 38% of the way in log terms); the page reports the gains themselves next to each ratio.
- Who pays: Microsoft, Alphabet, Amazon and Meta, four-quarter sums from 10-Q and 10-K cash-flow statements: buybacks and net borrowing (debt issued minus repaid) divided by operating cash flow. Definitions and limits are in the [AI spending tracker research note](https://mkviz.com/ai-spending-tracker/).
- Re-scan: the price comparison uses every daily close from Aug. 9, 1995 to March 27, 2000 and from Nov. 30, 2022 to Nov. 27, 2026; no days dropped. The spending share uses all 319 quarters from 1947 . The who-pays series uses all 34 consecutive four-quarter windows from June 2018.

- Cloud profit: segment operating income of Amazon Web Services and Google Cloud, read from the XBRL instance of each 10-Q and 10-K (the segment axis; companyfacts carries only company totals). Fourth quarters are the annual value minus nine months. When a later filing restates a period, the latest filing wins. Google Cloud segment profit is available on this basis from 2022. Microsoft's Intelligent Cloud segment ends in June 2026; from the September 2026 quarter Microsoft reports a new 'Agents and Infra' segment that is broader, so Microsoft is left out of the cloud-profit sum (its new segment's operating income was $40.6 billion in the September 2026 quarter, up 24% from the recast year-earlier quarter). Spending set against it is Amazon + Alphabet capital spending (all property and equipment; Amazon's includes warehouses).

### Data
- Nasdaq-100 via FRED (NASDAQ100) to Nov. 27, 2026. BEA via FRED (Y034RC1Q027SBEA, GDP) to the third quarter of 2026 (first estimate). SEC EDGAR XBRL company facts for the four companies, synced Nov. 29, 2026.

### Method

```
./engine/target/release/mkviz-engine figure paths data/macro/fred_NASDAQ100.csv --dates 1995-08-09,2022-11-30 --days 1692 --labels "Dot-com,AI era"
./engine/target/release/mkviz-engine figure versus - --rows "Stock rise at the same age:1.222,2.844,…;Stock rise vs the whole dot-com run:1.222,7.175,…;Spending on IT gear vs its 2000 peak:2.84,2.91,…" --ref "Dot-com = 100%"
./engine/target/release/mkviz-engine position data/macro/fred_Y034RC1Q027SBEA.csv --per data/macro/fred_GDP.csv
python tools/big4_ttm.py   # then buybacks and net borrowing / operating cash (data/macro/sec_big4_*_share_pct.csv)
./engine/target/release/mkviz-engine figure lines data/macro/sec_big4_buyback_share_pct.csv --series "data/macro/sec_big4_borrow_share_pct.csv|Borrowing"
```

### Results

| Measure | AI boom now | Dot-com | AI as share of dot-com |
|---|---|---|---|
| Nasdaq-100 rise from the start | 122% | 718% (to the peak) | 17% |
| Nasdaq-100 rise at the same age (1,458 days) | 122% | 284% | 43% |
| Spending, share of GDP | 2.84% | 2.91% | 98% |
| Rise in that share since the launch event | 1.07 percentage points in 3.75 years | 0.47 percentage points in 5.25 years | 2.3 times |

Other start dates (robustness): from the first trading day of 1996 the dot-com run was up 432% at the same age; from the first trading day of 2023 the AI run is up 146%. Three years in, the two runs were 137% and 111%.

After 2000: the Nasdaq-100 fell 82.9% from the March 2000 peak to the October 2002 low and regained the peak about 15 years later (2015); the spending measure fell 24.4% in dollars over two years and regained its 2000 level in 2007.

Who pays (four companies, share of operating cash, four quarters): buybacks peaked near 51% in mid-2022 (calendar 2022: 45%) and were 4% in the year to September 2026; net borrowing ranged from about -6% to 9% from 2018 to 2025 and was 40%. Capital spending grew 87% and revenue 19% over the year.

**Cloud profit against spending (AWS + Google Cloud, Amazon + Alphabet; four quarters to September):**

| Four quarters to | Cloud revenue | Cloud operating profit | Capital spending | Profit per dollar of spending |
|---|---|---|---|---|
| Sept. 2023 | $119.1B | $23.3B | $83.6B | 28% |
| Sept. 2024 | $143.4B | $41.3B | $119.0B | 35% |
| Sept. 2025 | $174.9B | $54.5B | $198.0B | 28% |
| Sept. 2026 | $254.6B | $92.9 billion | $375 billion | 25% |

Command: `python -m msci.cli us segments AMZN GOOGL MSFT --since 2017-01-01` (writes data/fundamentals/US_segments.csv), then data/macro/sec_cloud_oi_ttm_bn.csv and sec_amzn_googl_capex_ttm_bn.csv.

### Limits
- Prices only; with dividends both runs are a little larger, the dot-com one less so (lower yields then).
- Start dates are choices; the robustness pair above gives a similar gap.
- The spending share is all US business investment in this equipment; AI is most of the recent rise but not all of it. Data-center buildings are counted separately by BEA (structures) and are not included.
- No valuation measure: the long-run price-to-earnings data we hold ends in 2024, too old to use.
- No forecast: the measures say where things stand against 2000, not what comes next.

### Moved out of the post (2026-11-29)
Five reader rounds showed the post carried too many measures. The post keeps the dot-com comparison bars, cloud profit against spending and the 401(k) table. Kept here and given their own questions on the site map:
- Nasdaq-100 paths from Netscape and from ChatGPT (`ai-vs-dotcom.svg`) → long-tail cell 'Are AI stocks rising faster than dot-com stocks did?' (/ai-stocks-vs-dot-com/)
- Spending share of GDP on one clock from each launch (`ai-spending-eras.svg`) → the AI spending tracker's next update
- Buybacks and borrowing as shares of operating cash (`ai-who-pays.svg`) → long-tail cell 'Is Big Tech borrowing to pay for AI?' (/big-tech-borrowing-ai/)
- How much of a 401(k) sits in the largest AI companies (readers asked in every round) → long-tail cell 'How much of your 401(k) rides on AI stocks?' (/ai-stocks-401k/)

### Cite
MKViz, "AI bubble vs. dot-com" research note, Nov. 29, 2026, https://mkviz.com/ai-stocks/. Data and code: the public engine repository (CC BY 4.0).

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ai-bubble-versus

Data: [ai-bubble-versus.csv](ai-bubble-versus.csv) · settings: [ai-bubble-versus.json](ai-bubble-versus.json)

![ai-bubble-versus](ai-bubble-versus.svg)

```
./engine/target/release/mkviz-engine figure versus - --ref 'Dot-com = 100%' --rows 'Stock rise, same number of days from the start:1.222,2.844,+122% vs +284%;Business spending on IT gear, share of GDP:2.84,2.91,2.84% vs 2.91%' --title 'The AI boom next to dot-com: stock prices and business spending (100% = dot-com)' --out ai-bubble-versus.svg
```

## ai-vs-dotcom

Data: [ai-vs-dotcom.csv](ai-vs-dotcom.csv) · settings: [ai-vs-dotcom.json](ai-vs-dotcom.json)

![ai-vs-dotcom](ai-vs-dotcom.svg)

```
./engine/target/release/mkviz-engine figure paths data/series/fred_NASDAQ100.csv --dates 1995-08-09,2022-11-30 --days 1692 --labels 'Dot-com,AI era' --title 'The Nasdaq-100 after Netscape'\''s IPO in 1995 (to its 2000 peak) and after ChatGPT'\''s launch in 2022' --out ai-vs-dotcom.svg
```

## ai-spending-eras

Data: [ai-spending-eras.csv](ai-spending-eras.csv) · settings: [ai-spending-eras.json](ai-spending-eras.json)

![ai-spending-eras](ai-spending-eras.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## ai-cloud-profit

Data: [ai-cloud-profit.csv](ai-cloud-profit.csv) · settings: [ai-cloud-profit.json](ai-cloud-profit.json)

![ai-cloud-profit](ai-cloud-profit.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.

## ai-who-pays

Data: [ai-who-pays.csv](ai-who-pays.csv) · settings: [ai-who-pays.json](ai-who-pays.json)

![ai-who-pays](ai-who-pays.svg)

Drawn from market prices we don't redistribute; the chart data is in the CSV.
