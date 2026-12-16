# [Grocery Prices History Since 1948: Do They Ever Go Down?](https://mkviz.com/grocery-prices-history/)

# Grocery prices history since 1948: does the bill ever go down?

**Question.** How often have US grocery prices fallen, by how much, and what did single staples cost in 1980 compared with today, after inflation and in minutes of work?

**Short answer.** The food-at-home price index ended a year lower than the year before in 12 years since 1948, four of them since 1962, the last in 2016; the largest fall was 3.7% (1949). Since 1981 the index was below its level a year earlier in 6% of months, while single items were below a year earlier far more often (eggs 45%, coffee 50%). At the average hourly wage of production and nonsupervisory workers, the grocery index takes 23.7% fewer minutes of work than in 1980.

## Data
- Food-at-home CPI, US city average, not seasonally adjusted (BLS CUUR0000SAF11), monthly from 1947: data/macro/fred_CUUR0000SAF11.csv.
- All-items CPI (CPIAUCSL), seasonally adjusted, for inflation adjustment.
- BLS average prices, US city average: eggs grade A large per dozen (APU0000708111), ground beef 100% beef per lb (APU0000703112, from 1984), ground coffee per lb (APU0000717311), white bread per lb (APU0000702111), whole fresh chicken per lb (APU0000706111), white sugar per lb (APU0000715211), bananas per lb (APU0000711211), fresh whole milk per gallon (APU0000709112, from July 1995).
- Average hourly earnings of production and nonsupervisory employees, total private (AHETPI), from 1964.
- NBER recession indicator (USREC) for shading.
All through November 2026, released Dec. 10, 2026.

## Method
- Yearly change: December index over the previous December. 2026 is shown through November (December 2025 to November 2026). Engine: `figure yearchange fred_CUUR0000SAF11.csv --flag fred_USREC.csv --from 1948 --marks 2 --label-last 1 --decimals 1 --neg "Orange: prices fell"` (the frame gained `--flag` and `--neg` today).
- Decade averages: compound yearly change from the December before the decade to its last December (2020-25 runs to December 2025).
- Months below a year earlier, and months 10% or more above: every month from January 1981 (or the first month with a year-earlier value) to November 2026.
- 1980 vs today: 1980 value = average of the twelve monthly prices; items without a full 1980 use their first full year (beef 1984, milk 1996). After inflation = (price now / CPI now) / (start-year average price / start-year average CPI) - 1.
- Minutes of work: price / hourly wage x 60, month by month; a year is the average of its months. Engine: `figure worktime fred_AHETPI.csv --items "…" --at "1980,2019-12,2026-11"` (new frame, 2026-12-16).

## Results

### Falling years (December to December)
| Year | Change |
|---|---|
| 1948 | -1.1% |
| 1949 | -3.7% |
| 1952 | -1.3% |
| 1953 | -1.6% |
| 1954 | -2.3% |
| 1955 | -1.0% |
| 1959 | -1.3% |
| 1961 | -1.6% |
| 1976 | -0.8% |
| 2009 | -2.4% |
| 2015 | -0.5% |
| 2016 | -2.0% |

Recession years among them (NBER indicator, any month in recession): 1948, 1949, 1953, 1954, 1961, 2009 = six.

### Decades
| Years | Average yearly rise | Falling years |
|---|---|---|
| 1950-59 | +1.7% | 5 |
| 1960-69 | +2.4% | 1 |
| 1970-79 | +7.9% | 1 |
| 1980-89 | +4.2% | 0 |
| 1990-99 | +2.7% | 0 |
| 2000-09 | +2.6% | 1 |
| 2010-19 | +1.3% | 2 |
| 2020-25 | +4.6% | 0 |

### Items: how often below / 10% above a year earlier, minutes of work
| Item | Below a year earlier | 10%+ above | Minutes, start year | Dec. 2019 | Nov. 2026 | After inflation since start |
|---|---|---|---|---|---|---|
| Eggs, dozen | +45% | +32% | 7.4 minutes | 3.9 minutes | 4.2 minutes | -33% |
| Ground beef, lb (1984) | +28% | +23% | 9.1 minutes | 9.7 minutes | 12.3 minutes | +62% |
| Coffee, lb | +50% | +23% | 27.6 minutes | 10.2 minutes | 17.0 minutes | -27% |
| White bread, lb | +31% | +14% | 4.5 minutes | 3.4 minutes | 3.4 minutes | -10% |
| Whole chicken, lb | +37% | +12% | 6.2 minutes | 3.6 minutes | 3.7 minutes | -31% |
| Sugar, lb | +40% | +12% | 3.7 minutes | 1.5 minutes | 1.7 minutes | -47% |
| Bananas, lb | +44% | +8% | 3.0 minutes | 1.4 minutes | 1.2 minutes | -54% |
| Whole milk, gallon (1996) | +41% | +15% | 13.1 minutes | 8.0 minutes | 7.6 minutes | -26% |
| All groceries (index) | +6% | +3% | | | | |

The months the whole index ran 10% or more above a year earlier: January to March 1981 and March 2022 to February 2023.

### Since December 2019
Food at home 33.8%; all items 30.4%; average hourly earnings (production and nonsupervisory) 37.8%.

## Test of the author's yardstick
The author watches the unit prices of a few staples and pauses at a jump of about 10% (interview, Dec. 16, 2026). Applied to the record, a 10% year-over-year jump is common for single items (eggs in about a third of months) and rare for the whole index (two stretches since 1981). The rule therefore flags item swings, which have tended to reverse more often than the bill, and does not by itself signal a rising bill.

### Definitions
- What is measured: the price of groceries bought for home, as the BLS food-at-home index (a fixed-weight basket, US city average, not seasonally adjusted so December-to-December is clean). Other yardsticks: the all-food index (CPIUFDSL) adds restaurant meals, which rose faster and almost never fall; USDA ERS reports the same food-at-home CPI in its Food Price Outlook. This page uses food at home because the question is the grocery bill.
- Single items: BLS average prices are mean prices for a defined item and size across sampled stores, not a household's receipt; item definitions are fixed but stores and brands in the sample change, so long comparisons are approximate.
- Pay: production and nonsupervisory workers' average hourly earnings, about four-fifths of private employment; it does not include benefits or non-workers.
- Re-scan: with "a fall = December below the previous December" applied to every year 1948-2025, 12 years qualify (listed above); none excluded. 2026 is not counted because December is not out. Annual averages would date some falls a year differently; December to December is kept so a year means the same as the yearly change usually quoted.

## Limits
- The index and the average prices are national; regions and single stores differ.
- 1980 averages smooth monthly swings; eggs in particular move a lot within a year.
- Minutes of work use one wage series for everyone; households whose pay rose less see the rise as larger.
- Falling years are a base rate, not a forecast.

## Sources
- BLS Consumer Price Index, food at home (CUUR0000SAF11) via FRED: https://fred.stlouisfed.org/series/CUUR0000SAF11
- BLS Consumer Price Index, all items (CPIAUCSL) via FRED: https://fred.stlouisfed.org/series/CPIAUCSL
- BLS average price data via FRED (e.g. eggs): https://fred.stlouisfed.org/series/APU0000708111
- BLS average hourly earnings, production and nonsupervisory (AHETPI) via FRED: https://fred.stlouisfed.org/series/AHETPI
- NBER recession indicator via FRED: https://fred.stlouisfed.org/series/USREC
- USDA ERS Food Dollar Series: https://www.ers.usda.gov/data-products/food-dollar-series

## Cite
MKViz (2026). *Grocery prices history since 1948: do they ever go down?* https://mkviz.com/grocery-prices-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## grocery-years

Data: [grocery-years.csv](grocery-years.csv) · settings: [grocery-years.json](grocery-years.json)

![grocery-years](grocery-years.svg)

```
./engine/target/release/mkviz-engine figure yearchange data/series/fred_CUUR0000SAF11.csv --decimals 1 --flag data/series/fred_USREC.csv --from 1948 --label-last 1 --marks 2 --neg 'Orange: prices fell' --title 'Grocery prices: change from year end to year end' --out grocery-years.svg
```

## grocery-worktime

Data: [grocery-worktime.csv](grocery-worktime.csv) · settings: [grocery-worktime.json](grocery-worktime.json)

![grocery-worktime](grocery-worktime.svg)

```
./engine/target/release/mkviz-engine figure worktime data/series/fred_AHETPI.csv --at 1980,2019-12,2026-11 --items 'Eggs (dozen)=data/series/fred_APU0000708111.csv;Ground beef (lb)=data/series/fred_APU0000703112.csv;Coffee (lb)=data/series/fred_APU0000717311.csv;Whole milk (gallon)=data/series/fred_APU0000709112.csv;White bread (lb)=data/series/fred_APU0000702111.csv;Whole chicken (lb)=data/series/fred_APU0000706111.csv;Sugar (lb)=data/series/fred_APU0000715211.csv;Bananas (lb)=data/series/fred_APU0000711211.csv' --marks '1980,Dec. 2019,Nov. 2026' --title 'Minutes of work to buy each item, at the average wage' --out grocery-worktime.svg
```
