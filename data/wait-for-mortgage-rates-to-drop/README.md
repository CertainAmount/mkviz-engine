# [Waiting for Mortgage Rates to Drop: The Payment Fell Only 4 Years in 10](https://mkviz.com/wait-for-mortgage-rates-to-drop/)

## Research note

**Question.** If you wait for mortgage rates to drop before buying, does the monthly payment on the home you want actually go down?

**Short answer.** Since 1987, across 463 one-year waits, the 30-year rate fell in 64% of them but the monthly payment on a typical home fell in only 44%: home prices rose a median 5% a year and erased small rate drops. When the rate fell more than a point in a year, the payment fell every time (58 of 58); 0.5 to 1 point, 89 of 105; up to half a point, 54 of 133. Over two-year waits the payment fell in 35%.

### Definitions
- Payment on a typical home: the S&P CoreLogic Case-Shiller US National Home Price Index (FRED CSUSHPINSA, monthly, not seasonally adjusted) times the 30-year fixed monthly payment factor at that month's average Freddie Mac rate (MORTGAGE30US averaged by month): index × r/(1-(1+r)^-360), r = rate/12. It tracks a constant-quality home bought with the same share borrowed; taxes, insurance and down-payment size are left out.
- Wait: every month from January 1987 to the latest month with both series (August 2026), compared with the same month 12 (or 24) months later; overlapping windows.
- Rate-move groups: change in the monthly average rate over the window, in points: more than 1 lower, 0.5 to 1 lower, up to 0.5 lower, up to 0.5 higher, 0.5 to 1 higher, more than 1 higher.
- Re-scan: all 463 one-year and 451 two-year windows with both series were counted; none dropped. The latest window (to August 2026) is reported but not counted in the groups.

### Data
- S&P CoreLogic Case-Shiller US National Home Price Index via FRED (CSUSHPINSA), January 1987 to August 2026.
- Freddie Mac PMMS 30-year fixed, weekly via FRED (MORTGAGE30US), monthly averages.

### Method

```
./engine/target/release/mkviz-engine cond data/macro/fred_CSUSHPINSA.csv --x data/macro/fred_MORTGAGE30US.csv --months 12 --at 1 --payment 1
./engine/target/release/mkviz-engine cond data/macro/fred_CSUSHPINSA.csv --x data/macro/fred_MORTGAGE30US.csv --months 24 --at 1 --payment 1
./engine/target/release/mkviz-engine figure condbars data/macro/fred_CSUSHPINSA.csv --x data/macro/fred_MORTGAGE30US.csv --months 12 --payment 1 --edges "-1,-0.5,0,0.5,1" --out wait-payment.svg
./engine/target/release/mkviz-engine payment --loan 400000 --rates 7.21,6.21
./engine/target/release/mkviz-engine payment --loan 418000 --rates 7.21,6.21
./engine/target/release/mkviz-engine payment --loan 436700 --rates 6.21
```

### Results

| Rate over the year | Windows | Payment fell |
|---|---|---|
| Fell more than 1 point | 58 | 58 |
| Fell 0.5 to 1 point | 105 | 89 |
| Fell up to 0.5 point | 133 | 54 |
| Rose up to 0.5 point | 71 | 3 |
| Rose 0.5 to 1 point | 52 | 0 |
| Rose more than 1 point | 44 | 0 |
| All | 463 | 204 |

Two-year waits: 451 windows; the payment fell in 156 (rate down more than a point: 102 of 125; between: 54 of 273; up more than a point: 0 of 53).

**Worked example ($400,000 loan, 30 years):** $2,717.86 at 7.21% today. A year later with prices up 4.5% (loan $418,000): $2,840.16 at the same rate, $2,562.83 a point lower. Two years later, prices up 4.5% a year (loan about $436,700) and a point lower: $2,678.16.

### Limits
- A constant-quality price index, not the home a given buyer would buy; local prices differ widely.
- Overlapping monthly windows are not independent; the counts describe how often, not odds for a new window.
- 4.5% a year is the median since 1987; prices fell in 2007-2011 and rose faster in 2020-2022.
- Rent saved while waiting, taxes, insurance and down payment are not in the payment series.

### Sources
- FRED, CSUSHPINSA: https://fred.stlouisfed.org/series/CSUSHPINSA
- FRED, MORTGAGE30US: https://fred.stlouisfed.org/series/MORTGAGE30US

### Builds on and leads to
- Builds on [Will mortgage rates go down?](https://mkviz.com/will-mortgage-rates-go-down/) (how often forecasts are right) and the [mortgage rate history page](https://mkviz.com/mortgage-rates-history/).
- Open: the same test by metro area; adding rent paid while waiting from the CPI rent index.

### Cite
MKViz (2026). *Should you wait for mortgage rates to drop? The payment on a typical home since 1987.* https://mkviz.com/wait-for-mortgage-rates-to-drop/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/wait-for-mortgage-rates-to-drop

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## wait-payment

Data: [wait-payment.csv](wait-payment.csv) · settings: [wait-payment.json](wait-payment.json)

![wait-payment](wait-payment.svg)

```
./engine/target/release/mkviz-engine figure condbars data/series/fred_CSUSHPINSA.csv --edges -1,-0.5,0 --months 12 --payment 1 --title 'How often a one-year wait lowered the payment on a typical home, by how far the rate moved, 1987-2026' --x data/series/fred_MORTGAGE30US.csv --out wait-payment.svg
```
