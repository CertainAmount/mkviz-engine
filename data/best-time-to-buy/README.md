# [The Best Time to Buy Almost Anything, Month by Month](https://mkviz.com/best-time-to-buy/)

## Research note

**Question.** For things people time their purchases around, which calendar month is cheapest once each item's own price trend is set aside, how much cheaper is it, and how reliably?

**Short answer.** For most goods the month barely matters. The cheapest month is less than 1.5% below the item's usual price for TVs, phones, computers, toys, appliances, new cars, furniture and tires. The month matters for things you rent or burn: hotel rooms are about 8.7% below trend in December (below it in all 30 Decembers), gasoline 7.0% in December, airfares 3.6% in January, and clothing 2.9% in July.

### Definitions
- Price: the CPI-U item index, U.S. city average, not seasonally adjusted (BLS). It prices the same quality of item over time and averages prices collected across the whole month, so it shows the season, not a single sale day or a single store.
- Month effect: each month's index divided by a centered 2x12 moving average (classical ratio-to-moving-average), minus 1. This removes the item's own trend (TVs fall about 10.7% a year, new cars rise), leaving what is particular to that month.
- Cheapest month: the calendar month with the lowest median month effect across all years since January 1995. "Years it was the lowest" counts full calendar years (12 month effects) in which that month was the lowest of the twelve.
- Other definitions: the same CPI series seasonally adjusted would erase exactly what we measure. Sale-tracker sites (single models, single stores) see door-buster prices the index averages away; they answer "what did this TV cost on Nov. 28", we answer "is this month usually cheaper for this kind of thing".
- Re-scan: all 13 series were measured over the same window (1995 on; major appliances, computers and phones start Dec. 1997/1998 at BLS). Gasoline, footwear and new vehicles go back to 1935-1947 on FRED; they were cut to 1995 so every row covers the same years. October 2025 is missing (2025 shutdown); moving-average windows that include it are skipped by the engine, so 2025 counts as a partial year for "years lowest". No item was dropped.

### Data
- BLS CPI-U, not seasonally adjusted, U.S. city average: SEHB02 other lodging away from home incl. hotels and motels, SETG01 airline fares, SAA apparel, SETA02 used cars and trucks, SEHK01 major appliances, SEEE01 computers, peripherals and smart home assistants, SERA01 televisions, SERE01 toys, SEEE04 telephone hardware, calculators and other consumer information items, SEHJ01 bedroom furniture (data/macro/bls_CUUR0000*.csv).; added 2026-12-07 after a reader asked about tires and furniture: SEHJ02 living room, kitchen and dining room furniture (from December 1997), SETC01 tires (BLS API)
- Same, via FRED: SETB01 gasoline (all types), SEAE footwear, SETA01 new vehicles (data/macro/fred_CUUR0000*.csv). Data through October 2026.

### Method

```
./engine/target/release/mkviz-engine seasonal <item>.csv --detrend --profile --from 1995-01-01   # per item: median month effect by month, share of years lowest
./engine/target/release/mkviz-engine seasonal <item>.csv --detrend --profile --from 2014-07-01   # since 2015 (2015 to Oct 2026; for gasoline, 2015-2025 alone gives December -8.6% vs January -7.7%)
./engine/target/release/mkviz-engine figure swing - --rows "Hotels:…,Gasoline:…,…" --from 1995-01-01 --note "Each month vs. the item's own trend, median 1995-2026" --out bt-swing.svg
```
`--profile` and the `swing` frame were added to the engine for this page. Robustness checks (each item's cheapest month, year by year; medians without the three deepest years) were run on the same moving-average ratios in Python and match the engine medians to 0.1 point.

### Results

| Item | Cheapest month | vs trend | Priciest month | vs trend | Years it was the lowest | Cheapest since 2015 |
|---|---|---|---|---|---|---|
| Hotels | Dec | -8.7% | Jul | +5.3% | +93% | Dec (-9.6%) |
| Gasoline | Dec | -7.0% | May | +5.4% | +40% | Jan (-9.2%) |
| Airfares | Jan | -3.6% | Jun | +4.0% | +31% | Dec (-5.1%) |
| Clothing | Jul | -2.9% | Oct | +2.8% | +45% | Dec (-3.1%) |
| Shoes | Jan | -1.5% | Oct | +1.6% | +35% | Dec (-1.6%) |
| Used cars | Feb | -1.2% | Aug | +1.8% | +13% | Jan (-2.2%) |
| Major appliances | Nov | -1.4% | Apr | +0.6% | +42% | Nov (-2.6%) |
| Computers | Nov | -0.9% | Apr | +0.8% | +12% | Dec (-1.1%) |
| TVs | Dec | -1.0% | Jun | +0.6% | +28% | Dec (-1.6%) |
| Toys | Dec | -1.0% | Mar | +0.5% | +28% | Dec (-1.2%) |
| Phones | Nov | -0.7% | Feb | +0.5% | +15% | Dec (-1.0%) |
| New cars | Sep | -0.7% | Jan | +0.5% | +37% | Sep (-0.4%) |
| Bedroom furniture | Dec | -0.2% | Jul | +0.3% | +17% | Dec (-0.5%) |
| Living, kitchen and dining room furniture (from 1998) | Nov | -0.5% | Jun | +0.3% | +8% | Aug (-0.6%) |
| Tires | Jun | -0.2% | Feb | +0.2% | +14% | Nov (-0.5%) |

Year-by-year checks of the cheapest month (month effect below zero, of years measured): hotels December 30 of 30; gasoline December 28 of 31; airfares January 28 of 30; clothing July 30 of 30; TVs December 26 of 30; appliances November 19 of 27; new cars September 27 of 31; used cars February 25 of 31.

Gasoline test (does one crash carry December?): the deepest December was 2008 (-35.6% vs trend, the oil collapse), then 2001 and 2005. Without those three, the December median is still -5.9%.

TVs vs their trend: from 2016 to 2025 the TV index fell about 10.7% a year, about 0.9% a month, about the size of the December effect itself. Phones similar; computers fell only about 0.2% a month, so for them the month (November) matters more than the wait.

### Holiday sale months (added Dec. 6, 2026)

Readers asked whether the named sales (Presidents' Day mattresses, Memorial Day and Labor Day appliances, Labor Day cars, Black Friday TVs) show up in prices. Method: the same detrended monthly series; for each sale month, the median vs trend and the share of years that month was below its trend (engine `seasonal --detrend --profile` now reports `share_below` per month, added for this question). Bedroom furniture includes mattresses and foundations (CPI entry level item HJ011, https://www.bls.gov/cpi/additional-resources/entry-level-item-descriptions.htm).

| Sale month | Item | vs trend (median) | Years below trend |
|---|---|---|---|
| February | Bedroom furniture incl. mattresses | -0.2% | 77% |
| May | Major appliances | +0.3% | 42% |
| July | Apparel | -2.9% | 100% |
| September | New vehicles | -0.7% | 87% |
| September | Major appliances | +0.2% | 41% |
| November | Major appliances | -1.4% | 70% |
| November | Televisions | -0.6% | 77% |

Reading: sales that reset prices for weeks (July clearance, model-year changeover, Black Friday into December) show up; the May and September appliance sales do not (above trend in most years). CPI prices are collected over the whole month in three pricing periods (https://www.bls.gov/opub/hom/cpi/concepts.htm), so a weekend sale is diluted in the monthly figure; this measures what the month costs, not what a sale weekend costs.

Open question (map cell C2.4): the best time to *sell* a used car (used-car index peaks in August, +1.8% vs trend); the author's sale scene (e0272) belongs there.

### Limits
- National averages for broad categories. A given model, store or city can move differently; door-buster prices on single days are averaged away.
- Same-quality pricing: when a new model replaces an old one, BLS adjusts for quality, so the index can fall while sticker prices hold.
- Hotel and airfare indexes are quoted in the collection month for travel a set number of weeks ahead (BLS factsheets: airline fares are 'priced as if the consumer booked airfare in the current month'; about half of hotel quotes are for stays within five weeks). They show the season, not exact travel dates.
- Medians over 30 years; small month effects (under 1%) are within year-to-year noise for several items (TVs, phones, computers, furniture: the cheapest month was the lowest of the year in well under half the years).
- New cars: the CPI includes dealer discounts and rebates in transaction prices where captured.

### Sources
- U.S. Bureau of Labor Statistics, CPI databases (series pages linked in Data): https://www.bls.gov/cpi/data.htm
- BLS, Handbook of Methods, Consumer Price Index: https://www.bls.gov/opub/hom/cpi/
- FRED, CPI-U item series (CUUR0000SETB01, CUUR0000SEAE, CUUR0000SETA01): https://fred.stlouisfed.org/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## bt-swing

Data: [bt-swing.csv](bt-swing.csv) · settings: [bt-swing.json](bt-swing.json)

![bt-swing](bt-swing.svg)

```
./engine/target/release/mkviz-engine figure swing - --from 1995-01-01 --note 'Each month vs. the item'\''s own trend, median 1995-2026' --rows 'Hotels:../../macro/bls_CUUR0000SEHB02.csv,Gasoline:../../macro/fred_CUUR0000SETB01.csv,Airfares:../../macro/bls_CUUR0000SETG01.csv,Clothing:../../macro/bls_CUUR0000SAA.csv,Shoes:../../macro/fred_CUUR0000SEAE.csv,Used cars:../../macro/bls_CUUR0000SETA02.csv,Appliances:../../macro/bls_CUUR0000SEHK01.csv,Computers:../../macro/bls_CUUR0000SEEE01.csv,TVs:../../macro/bls_CUUR0000SERA01.csv,Toys:../../macro/bls_CUUR0000SERE01.csv,Phones:../../macro/bls_CUUR0000SEEE04.csv,New cars:../../macro/fred_CUUR0000SETA01.csv,Living and dining furniture:../../macro/bls_CUUR0000SEHJ02.csv,Bedroom furniture:../../macro/bls_CUUR0000SEHJ01.csv,Tires:../../macro/bls_CUUR0000SETC01.csv' --title 'The cheapest and priciest month for 15 things' --out bt-swing.svg
```
