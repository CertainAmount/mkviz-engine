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

### How investment booms have ended (added 2026-11-29)
**Question.** The post's first answer was "only known afterward". How often have US business-investment booms like this one ended with spending cut back hard, measured from the point a reader could first see the boom (not from the top, which only hindsight finds)?

**Definition.** Seven BEA private fixed investment types, each divided by nominal GDP, quarterly from 1947: homes (PRFI), business structures (B009), oil and gas wells (mining exploration, shafts and wells, E318; inside structures), transport equipment (A681), industrial equipment (A680), computers and peripherals (B935; inside information equipment), information processing equipment (Y034). Total equipment (Y033) was also scanned and had no boom by this test. A boom becomes visible in the first quarter its share is 40% or more above its lowest share in the prior 16 quarters. Its top is the highest share in the next 24 quarters, searched further four quarters at a time while it is still making new highs (up to 72). Its fall is to the lowest share in the 24 quarters after the top. A new boom in the same series is looked for only from a low after the last boom ended (its first 20% fall from the top, or the end of its fall window).
- Re-scan: all 319 quarters of each series; 25 finished booms, 4 open (transport, wells, computers, information equipment). Two engine fixes came from the author's interview question ("how far from the top is the fall measured?"): the first version measured the fall only inside the six years after the boom became visible, which cut off late tops (dot-com computers showed -19%, the full fall is -39%); and it counted the tail of a falling boom as a new boom (wells 1982). Both are fixed and tested (`booms_test`).

**Command.**
```
./engine/target/release/mkviz-engine booms "info=data/macro/bea_info_share_gdp.csv;computers=data/macro/bea_computers_share_gdp.csv;structures=…;residential=…;transport=…;industrial=…;mining=…;equipment=…"
./engine/target/release/mkviz-engine figure boomfalls - --rows "Oil and gas wells:-0.87,…|open;…;Computers:-0.152,-0.294,-0.389@Dot-com|open;…" --line -0.2
```

**Results.** 21 of 25 finished booms ended with the share at least 20% below its top; 15 in current dollars (the highest dollar value within a year either side of the share's top, then the lowest in the six years after; the dot-com figure in the post is from the dollar series' own peak, Q3 2000, which gives 27.5% against 26.9% by the one-year rule). From the visible quarter, the top came a median 17 quarters later and 20% higher. Computers and information equipment: two of five fell 20% as a share, one in dollars (dot-com: computer spending fell 28% from Q3 2000 to Q4 2002; the broader information equipment fell 24% in dollars, though by the 40% test the 1990s build-up never counted as a boom because it rose too slowly). Today: computers' share is 3.0 times its Q3 2023 low and 2.1 times its level when it passed the test; information equipment is 67% above its Q3 2023 low.

| Kind | Visible | Top | Quarters to top | Top vs visible | Share fall after top | Dollar fall after top |
|---|---|---|---|---|---|---|
| Information equipment | 1957-04 | 1966-10 | 38 | +46% | -11% | -1% |
| Information equipment | 1979-01 | 1984-10 | 23 | +37% | -19% | -3% |
| Computers | 1963-01 | 1966-10 | 15 | +154% | -15% | -8% |
| Computers | 1977-04 | 1984-10 | 30 | +214% | -29% | -9% |
| Computers | 1995-04 | 1999-04 | 16 | +21% | -39% | -27% |
| Business structures | 1981-04 | 1981-10 | 2 | +13% | -39% | -21% |
| Business structures | 2007-04 | 2008-10 | 6 | +14% | -40% | -37% |
| Business structures | 2014-10 | 2015-01 | 1 | -2% | -18% | -10% |
| Homes | 1951-01 | 1955-04 | 17 | -2% | -26% | -18% |
| Homes | 1972-01 | 1973-01 | 4 | +5% | -36% | -24% |
| Homes | 1977-04 | 1978-07 | 5 | +5% | -46% | -28% |
| Homes | 1983-07 | 1986-10 | 13 | +13% | -34% | -17% |
| Homes | 2015-01 | 2022-01 | 28 | +43% | -26% | -12% | (fall window not complete)
| Transport equipment | 1955-07 | 1957-07 | 8 | -5% | -36% | -35% |
| Transport equipment | 1959-07 | 1966-01 | 26 | +7% | -27% | -9% |
| Transport equipment | 1973-04 | 1979-01 | 23 | +12% | -39% | -21% |
| Transport equipment | 1994-01 | 1999-07 | 22 | +27% | -40% | -31% |
| Transport equipment | 2010-01 | 2015-07 | 22 | +140% | -51% | -46% |
| Industrial machinery | 1951-07 | 1956-07 | 20 | +20% | -27% | -19.9% (not counted) |
| Oil and gas wells | 1974-04 | 1981-10 | 30 | +435% | -87% | -81% |
| Oil and gas wells | 1991-01 | 1991-04 | 1 | -4% | -45% | -37% |
| Oil and gas wells | 1997-04 | 2001-07 | 17 | +38% | -30% | -28% |
| Oil and gas wells | 2004-01 | 2008-10 | 19 | +149% | -50% | -51% |
| Oil and gas wells | 2010-07 | 2014-10 | 17 | +64% | -79% | -74% |
| Oil and gas wells | 2017-04 | 2018-07 | 5 | +14% | -61% | -60% |

Open booms: Information equipment (visible 2026-01, 1.14 times that level by 2026 Q3); Computers (visible 2025-01, 2.11 times that level by 2026 Q3); Transport equipment (visible 2023-01, 1.00 times that level by 2026 Q3); Oil and gas wells (visible 2022-01, 1.05 times that level by 2026 Q3).

**Limits.** The 2015-2022 homes boom is counted as finished though its six-year window after the 2022 top closes in 2028 (it had already fallen 26% as a share). Booms overlap across series (computers inside information equipment, wells inside structures), so the 25 are not independent. Five tech booms is a small sample. The share falls partly because GDP keeps growing; the dollar column shows that part, and dollars flatter falls when prices rise (computer prices fall, which works the other way). The 40%, 16-quarter and 24-quarter settings are choices. Base rates say how often, not whether this one will; no forecast.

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

## ai-boom-falls

Data: [ai-boom-falls.csv](ai-boom-falls.csv) · settings: [ai-boom-falls.json](ai-boom-falls.json)

![ai-boom-falls](ai-boom-falls.svg)

```
./engine/target/release/mkviz-engine figure boomfalls - --line -0.2 --line-label 'A fifth below the top' --rows 'Oil and gas wells:-0.87,-0.447,-0.295,-0.5,-0.787,-0.606|open;Homes:-0.263,-0.355,-0.458,-0.336,-0.265;Business structures:-0.386,-0.402,-0.179;Transport equipment:-0.36,-0.275,-0.391,-0.405,-0.506|open;Industrial machinery:-0.273;Computers:-0.152,-0.294,-0.389@Dot-com|open;Information equipment:-0.106,-0.189|open' --title 'How far spending fell after each US investment boom' --out ai-boom-falls.svg
```
