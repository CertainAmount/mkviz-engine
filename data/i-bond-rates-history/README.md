# [I Bond Rates History Since 1998, and How Each Rate Turned Out](https://mkviz.com/i-bond-rates-history/)

## Research note

**Question.** What has every I bond rate since 1998 gone on to earn, and could a buyer tell on the day of purchase whether the bond would beat an ordinary Treasury?

**Short answer.** We followed all 280 purchase months from September 1998 through December 2021 for five years. The I bond beat a five-year Treasury bought the same month in 217 of them, and one-year Treasuries renewed every year in all 280. The five-year Treasury yield minus the bond's fixed rate on the purchase date (the hurdle) sorted the results: under 1.5 points 110 of 110 won, from there to three points 107 of 138, at three or more zero of 32. In December 2026 it stands at 3.4, higher than in 96% of the purchase months tested.

### Definitions
- I bond: US Series I savings bond. Composite rate = fixed rate + 2 x half-year inflation rate + fixed rate x half-year inflation rate, never below zero, rounded to 0.01% (TreasuryDirect). The fixed rate is set at purchase for life; the inflation rate is the one in force in the month of purchase and again every six months from that month. Interest is added to principal twice a year.
- Hurdle: the monthly average five-year Treasury yield (constant maturity) in the purchase month minus the bond's fixed rate, in percentage points. It is roughly the average inflation needed for the two to tie. With the first half-year's rate already announced, the average needed after that is slightly different: for a bond bought now, 3.3% a year rather than 3.4%.
- Five-year Treasury: bought at the month's average yield, held to maturity, interest reinvested at the same yield. One-year Treasuries: bought again every 12 months at that month's average yield. CDs: FDIC national average rates (12 and 60 months, non-jumbo), 2009 method joined to the current one in April 2021.
- Other definitions: a break-even against five-year TIPS (real yield minus the fixed rate) answers a different question, which inflation-linked bond pays more, and is reported separately below. Measuring from the first of the month or using month-end yields instead of averages moves single months, not the zone counts at 1.5 and 3 points by more than a few.
- Re-scan: every purchase month with five complete years (September 1998 to December 2021) is included, 280 in all; none was dropped. Months from January 2022 on are reported as unfinished.

### Data
US Treasury Fiscal Data, I Bonds Interest Rates (fixed, half-year inflation and combined rates for every issue month; data/series/treasury_ibond_fixed.csv, treasury_ibond_semi.csv). FRED: DGS5, DGS1, DFII5, CPIAUCNS, CD12NRNJ, NDR12MCD, CD60NRNJ, NDR60MCD. Treasury yields through December 22, 2026 (December is a month to date).

### Method
```
python -m msci.cli ibonds      # official fixed and half-year inflation rates since 1998
./engine/target/release/mkviz-engine ibonds data/series/treasury_ibond_fixed.csv --semi data/series/treasury_ibond_semi.csv --cpi data/series/fred_CPIAUCNS.csv --nominal data/series/fred_DGS5.csv --one data/series/fred_DGS1.csv --to 2026-12 --hold 5 --cuts 1.5,3 --since 1950-01,1983-01,1998-09 --tips data/series/fred_DFII5.csv --against "Average 5-year CD=data/series/fred_CD60NRNJ.csv+data/series/fred_NDR60MCD.csv@hold;Average 1-year CD=data/series/fred_CD12NRNJ.csv+data/series/fred_NDR12MCD.csv@roll"
./engine/target/release/mkviz-engine ibonds … --hold 1|2|3|4       # shorter holds, last three months of interest lost
./engine/target/release/mkviz-engine figure ibond-rates … --out ibond-rates-history.svg
./engine/target/release/mkviz-engine figure hurdle … --hold 5 --cuts 1.5,3 --out ibond-hurdle.svg
```
New in the engine for this page: `ibonds`, `figure ibond-rates`, `figure hurdle`.

Checks. The composite formula reproduces the combined rate in the Treasury file for all but six of 10,034 rows, each off by 0.01 point from rounding. Rebuilding the half-year inflation rate from today's CPI matches every setting except May and November 2000, when that year's CPI was later corrected; we use Treasury's published rates. Values rebuilt for bonds bought in September 1998, November 2001, November 2006, May 2016 and May 2022 come within 0.15% of the redemption values listed at eyebonds.info for December 2026 (the difference is rounding on $25 units).

### Results

| Hurdle at purchase | Purchase months | I bond ahead of the five-year Treasury |
|---|---|---|
| Under 1.5 points | 110 | 110 |
| 1.5 to 3 points | 138 | 107 |
| Above 3 points | 32 | 0 |

- The cut-offs were chosen after looking at the data. The highest hurdle that still won was 3.00 points (April 2005, by 0.04 point a year); moving the upper line to 2.75 gives 7 of 44. The lowest that lost was 1.52 (August 2013, by 0.06 point a year).
- The 32 months above 3 points fall in January to March and May 2000, March 2005, October 2005 to August 2007 and May to August 2008. Neighbouring months share most of their five years, so these are about three independent episodes, each followed by five years of inflation between 1.2% and 2.5% a year.
- May 2006 to April 2007, when the fixed rate was also 1.40%: the I bond trailed in all 12 months (median 4.0% a year against 4.8%); inflation averaged 2.2%.

| Fixed rate at purchase | Purchase months | I bond ahead of the five-year Treasury | Ahead if the note's interest goes into one-year Treasuries |
|---|---|---|---|
| 0% | 86 | 72 | 72 |
| 0.1% to 0.9% | 78 | 67 | 70 |
| 1% to 1.9% | 66 | 40 | 44 |
| 2% to 2.9% | 12 | 10 | 11 |
| 3% or more | 38 | 28 | 36 |

The fixed rate alone doesn't sort winners from losers; the Treasury yield on the same day has to come in, which is what the hurdle does.

Reinvestment: a note's five-year return depends on what its interest earns. We use the note's own yield, the usual yield to maturity. If the interest goes into one-year Treasuries bought again each year instead, the I bond is ahead in 233 of 280 months rather than 217. In the 32 months with a hurdle above 3 points, four near-ties flip (March and May 2000, March and October 2005, by 0.01 to 0.15 point a year), and the notes of May 2006 to April 2007 earn 4.4% rather than 4.8%, still ahead of the I bond in all 12 months.

| Held | Purchase months | I bond ahead of one-year Treasuries |
|---|---|---|
| 1 year | 328 | 209 |
| 2 years | 316 | 240 |
| 3 years | 304 | 265 |
| 4 years | 292 | 278 |
| 5 years | 280 | 280 |

The same test, still running: 23 purchase months from June 2022 through December 2025 also had a hurdle above 3 points. In December 2026, nine of them were ahead of the five-year Treasury's yield (June, August, September, October and December 2022; January, March, April and June 2023), helped by the inflation of 2022 and 2023.

Unfinished holds: bonds bought in every month from June 2022 through November 2023 (18 months), and from April through July 2024, are worth less in December 2026 than one-year Treasuries bought and renewed from the same month.

Inflation needed today, 3.4% a year for five years, against history (every starting month, CPI-U not seasonally adjusted, the missing October 2025 reading filled with the geometric mean of its neighbours): since 1950 350 of 863 stretches were higher, since 1983 142 of 467, since September 1998 58 of 279.

TIPS: the five-year real yield averaged 2.69% in December 2026, 1.3 points above the fixed rate; the gap was smaller in 96% of 288 months since January 2003. In 112 of those months the I bond's fixed rate was the higher one.

What $10,000 bought in December 2026 becomes after five years, if inflation runs at a steady rate (arithmetic, not a forecast). The first six months pay the published 5.51%; every later half-year pays the fixed 1.40% plus that inflation. The five-year Treasury at 4.81% becomes $12,680.

| Inflation a year | I bond | Difference from the Treasury | Five-year stretches since 1983 with more inflation |
|---|---|---|---|
| 2% | $11,960 | -$720 | 80% |
| 3% | $12,500 | -$180 | 34% |
| 4% | $13,050 | +$370 | 16% |
| 5% | $13,630 | +$950 | 0% |

Since 1950, 147 of 863 five-year stretches (17%) averaged more than 5%. The highest since 1983 was 4.6%.

Newest rates, with the inflation part set in November 2026 (2.04% a half-year): bonds with 3.00% to 3.60% fixed pay 7.14% to 7.75%; 2.00% pays 6.12%; 1.00% to 1.60% pays 5.10% to 5.71%; 0% to 0.70% pays 4.08% to 4.79%; 0.90% to 1.30% pays 5.00% to 5.41%. Of the 30 settings from May 2008 to November 2022, only November 2008 is above the 4.71% one-year Treasury.

### Limits
- Before tax. I bond and Treasury interest are both free of state and local income tax; the I bond's federal tax can be deferred, which favors it a little more than shown.
- Average CD rates are well below what the best online banks pay.
- The period is one stretch of mostly low short-term real rates; the perfect record against one-year Treasuries depends on that.
- Purchase limits ($10,000 a person a year online) and the 12-month lock-up are not in the returns.

### Sources
- TreasuryDirect, I bonds interest rates: https://treasurydirect.gov/savings-bonds/i-bonds/i-bonds-interest-rates/
- US Treasury Fiscal Data: https://fiscaldata.treasury.gov/datasets/i-bonds-interest-rates/
- FRED: https://fred.stlouisfed.org/series/DGS5 ; https://fred.stlouisfed.org/series/DGS1 ; https://fred.stlouisfed.org/series/DFII5 ; https://fred.stlouisfed.org/series/CPIAUCNS ; https://fred.stlouisfed.org/series/NDR12MCD ; https://fred.stlouisfed.org/series/NDR60MCD
- Eyebonds.info, I bond values by issue month (value check only): http://eyebonds.info/ibonds/

### Builds on and leads to
- Builds on [CD rates since 1964](https://mkviz.com/cd-rates-history/) (what savers earned after inflation).
- Open: when to cash an old I bond with a 0% fixed rate; I bonds against TIPS held to maturity.

### Cite
MKViz (2026). *I bond rates history since 1998, and how each rate turned out.* https://mkviz.com/i-bond-rates-history/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/i-bond-rates-history

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## ibond-rates-history

Data: [ibond-rates-history.csv](ibond-rates-history.csv) · settings: [ibond-rates-history.json](ibond-rates-history.json)

![ibond-rates-history](ibond-rates-history.svg)

```
./engine/target/release/mkviz-engine figure ibond-rates data/series/treasury_ibond_fixed.csv --cpi data/series/fred_CPIAUCNS.csv --nominal data/series/fred_DGS5.csv --one data/series/fred_DGS1.csv --semi data/series/treasury_ibond_semi.csv --title 'First rate on a new I bond at each setting since 1998, split into the fixed rate and the inflation part' --to 2026-12 --out ibond-rates-history.svg
```

## ibond-hurdle

Data: [ibond-hurdle.csv](ibond-hurdle.csv) · settings: [ibond-hurdle.json](ibond-hurdle.json)

![ibond-hurdle](ibond-hurdle.svg)

```
./engine/target/release/mkviz-engine figure hurdle data/series/treasury_ibond_fixed.csv --cpi data/series/fred_CPIAUCNS.csv --cuts 1.5,3 --hold 5 --labels '2020-21:0.55,4.35;2006-07:3.72,-1.93' --nominal data/series/fred_DGS5.csv --one data/series/fred_DGS1.csv --semi data/series/treasury_ibond_semi.csv --title 'I bond minus five-year Treasury, yearly return over five years, by how high inflation had to run at purchase' --to 2026-12 --out ibond-hurdle.svg
```
