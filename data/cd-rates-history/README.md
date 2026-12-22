# [Do CDs Beat Inflation? Six Decades of CD Rates History](https://mkviz.com/cd-rates-history/)

## Research note

**Question.** What have CDs, savings accounts and Treasury bills paid since the 1960s, how often did they beat inflation, and how much of each Federal Reserve move did the rates savers actually get follow?

**Short answer.** The national average 12-month bank CD pays 1.81% (November 2026), higher than in 98% of weeks and months since May 2009, yet after 12-month inflation of 3.72% (September 2026) it loses 1.99% a year, worse than 80% of the time since 2009. The 3-month Treasury bill (what money market funds mostly hold) pays 4.12% and was 0.22% above inflation in September. Bank deposit rates follow the Fed slowly: in the four completed cycles since 2015 the average 12-month CD moved 5% to 30% of the Fed's move by the last change, savings accounts 0% to 7%, the T-bill 65% to 95%.

### Definitions
- Bank CD rate: the FDIC national rate on 12-month CDs (and 6-month CDs, savings accounts), non-jumbo deposits. Two FDIC series: May 2009 to March 2021 (weekly, simple average of branches, CD12NRNJ, SAVNRNJ) and April 2021 on (monthly, weighted by each bank's deposits, NDR12MCD, SNDR). We join them without rescaling: at the join the old series read 0.14% (March 29, 2021) and the new 0.1356% (April 2021), so the levels meet. The new method weights big banks more, which pull the average down; a top online bank pays far more than the average.
- Market CD rate: the 6-month negotiable CD, secondary market (Federal Reserve H.15, CD6M), June 1964 to June 2013, when the Fed stopped publishing it. These are large wholesale CDs traded between institutions; they track money market rates, not what a branch offers a household. We show it as the long history of what CD money earned in the market and do not join it to the FDIC averages (different instruments).
- Cash in the market: the 3-month Treasury bill, secondary market (TB3MS), monthly since 1934. Money market funds hold mostly short Treasury and repo paper, so their yields sit close to this rate.
- Inflation: the 12-month change in the CPI-U, seasonally adjusted (CPIAUCSL). October 2025 was never published (government shutdown), so the latest 12-month figure is September 2026 (3.72%); after-inflation comparisons use September 2026.
- After inflation: the rate minus 12-month inflation in the same month (the approximate real rate). After tax: the rate times (1 - 0.22), an illustrative 22% federal bracket on interest, then minus inflation. State tax and the T-bill's state exemption are ignored.
- Other definitions: a forward-looking real rate would subtract expected inflation (surveys or TIPS) instead of the past 12 months; for the question "did my CD keep up last year" the past 12 months is the reader's measure. Year averages use the 12 monthly values (yearly table).
- Re-scan: every Fed cycle the engine finds in the joined target series (DFEDTAR 1982-2008, DFEDTARU 2008-) was kept when the follower covers its start: 16 T-bill cycles, 13-14 market CD cycles, 5 bank cycles (2015, 2019, 2022, 2024, 2026). None dropped. The 2026 cycle (one hike, Sept. 17) is open and kept out of the medians.

### Data
FRED: TB3MS, DGS1, MMNDR, NDR1MCD-NDR60MCD, CD6M, CD3M, CD12NRNJ, NDR12MCD, NDR6MCD, SAVNRNJ, SNDR, MMNRNJ, CPIAUCSL, DFEDTAR, DFEDTARU. Data through November 2026 (rates) and September 2026 (12-month inflation).

### Method

```
./engine/target/release/mkviz-engine position fred_NDR12MCD.csv --prepend fred_CD12NRNJ.csv                     # nominal rank since 2009
./engine/target/release/mkviz-engine position fred_NDR12MCD.csv --prepend fred_CD12NRNJ.csv --minus fred_CPIAUCSL.csv --minus-pct-change 12 --to 2026-09-30   # after inflation
./engine/target/release/mkviz-engine position fred_TB3MS.csv --from 1950-01-01 --minus fred_CPIAUCSL.csv --minus-pct-change 12 --to 2026-09-30
./engine/target/release/mkviz-engine position fred_TB3MS.csv --times 0.78 --minus fred_CPIAUCSL.csv --minus-pct-change 12 --from 1964-06-01 --to 2026-09-30   # after a 22% tax
./engine/target/release/mkviz-engine yearly fred_CD6M.csv --times 0.78 --minus fred_CPIAUCSL.csv --minus-pct-change 12   # after-tax years won, also TB3MS
./engine/target/release/mkviz-engine yearly fred_TB3MS.csv --minus fred_CPIAUCSL.csv --minus-pct-change 12         # also CD6M, NDR12MCD, CD12NRNJ, SNDR, SAVNRNJ
./engine/target/release/mkviz-engine beta fred_DFEDTAR.csv,fred_DFEDTARU.csv --follower fred_CD12NRNJ.csv,fred_NDR12MCD.csv --after 0,182,365   # also savings, T-bill, CD6M
./engine/target/release/mkviz-engine figure lines fred_CD6M.csv --minus fred_CPIAUCSL.csv --minus-pct-change 12 --name "Market CD, to 2013" --series "fred_CD12NRNJ.csv,fred_NDR12MCD.csv|Bank CD|real=fred_CPIAUCSL.csv" --to 2026-09-30   # lead chart
./engine/target/release/mkviz-engine figure lines fred_TB3MS.csv --minus fred_CD12NRNJ.csv,fred_NDR12MCD.csv --from 2009-06-01   # T-bill minus bank CD
./engine/target/release/mkviz-engine figure lines fred_DFEDTARU.csv --name "Fed rate" --series "fred_DGS1.csv|1-yr rate;fred_CD12NRNJ.csv,fred_NDR12MCD.csv|Bank CD" --from 2021-06-01 --to 2023-12-31 --mark "2022-03-17|First hike"
./engine/target/release/mkviz-engine figure lines fred_TB3MS.csv --name T-bill --series "fred_CD12NRNJ.csv,fred_NDR12MCD.csv|Bank CD;fred_CPIAUCSL.csv|Inflation|pct=12;fred_CD6M.csv|Market CD, to 2013" --from 1964-06-01
```
Added to the engine for this page: `beta` (deposit beta per policy cycle), `yearly --minus-pct-change`, `--prepend`, `lines` joining old,new files and `|pct=12`, `rowdots --unit share`, `lines` series option `real=<cpi.csv>` (rate minus 12-month inflation), `--minus old.csv,new.csv` (joined), `yearly --times k` and `yearly --prepend`, and year ticks that continue past the first series when a later series runs longer. While joining the FDIC series we found and fixed a bug in `--splice`: when the old series ends before the new one starts, the ratio was taken from the new series' whole average (it inflated the 2009-2021 bank CD about ninefold). Past pages that used `--splice` were re-run: values unchanged (their old series overlap the new, and the Fed second-hike chart uses only day counts).

### Update, December 22, 2026

Rates through December 2026 (FDIC, posted by the third Monday; Treasury yields averaged Dec. 1-18) and 12-month inflation through November 2026 (3.73%).

| Rate | December 2026 | Change since September | After November inflation |
|---|---|---|---|
| Savings | 0.43% | +0.06 | -3.34% |
| Money market account | 0.64% | +0.01 | -3.09% |
| 12-month CD | 1.84% (higher than 99% of weeks/months since 2009) | +0.11 | -1.92% |
| 3-month T-bill | 4.26% | +0.32 | +0.39% |
| 1-year Treasury | 4.70% | +0.33 | +0.79% |

**The start of three hiking cycles** (change from the day before the first hike):

| First hike | 3 months: Fed / average CD | 12 months: Fed / average CD |
|---|---|---|
| Dec. 2015 | +0.25 / +0.01 | +0.50 / +0.02 |
| Mar. 2022 | +1.50 / +0.10 | +4.50 / +1.34 |
| Sept. 2026 | +0.50 / +0.11 (22%) | open |

Three cycles are few, and the paths depend on what the Fed does next. FDIC monthly rates carry the first day of the month as their date.

**By term since September:** 1- and 3-month 0.00, 6-month -0.01, 12-month +0.11, 2-year +0.03, 3-, 4- and 5-year +0.11. The 2- to 5-year averages (1.64%, 1.47%, 1.39%, 1.49%) are the highest since the series began in April 2021. Numbers further down are from the December 7 calculation.

```
./engine/target/release/mkviz-engine figure climbs fred_DFEDTARU.csv --prepend fred_DFEDTAR.csv --since 2015 --follower fred_CD12NRNJ.csv,fred_NDR12MCD.csv --years 1 --labels "2015-16,2022-23,Now" --out cd-since-first-hike.svg
```

### Results

**Now.**

| Rate | Nominal | After 12-month inflation (Sept. 2026) | After a 22% tax and inflation |
|---|---|---|---|
| Savings, national average | 0.39% (Nov.) | -3.35% (lower than 93% of months since 2009) | |
| 12-month CD, national average | 1.81% (Nov.; higher than 98% of weeks/months since 2009; record 1.88% Sept. 2024) | -1.99% (lower than 80% since 2009) | -2.37% |
| 3-month T-bill | 4.12% (Nov.) | +0.22% (41% of months since 1950 lower; median +0.79%) | -0.64% (41% of months since June 1964 lower; median since June 1964: -0.20%; since 1950: -0.04%) |

**How often cash beat inflation (yearly averages).** 6-month market CD: 37 of 48 years (1965-2012). T-bill: 50 of 78 years (1948-2025); by decade 1950s 6/10, 1960s 10/10, 1970s 4/10, 1980s 9/10, 1990s 10/10, 2000s 6/10, 2010s 1/10, 2020-25 3/6. Bank 12-month CD average: 1 of 16 full years (2015, by 0.07 points); savings average: 0 of 16 (2010-2025).

6-month market CD by decade (years it beat inflation): 1960s 5/5 (from 1965), 1970s 6/10, 1980s 9/10, 1990s 10/10, 2000s 7/10. Bank average: 2010s 1/10, 2020-25 0/6.

**After a 22% federal tax.** Market CD 30 of 48 years (1965-2012, against 37 before tax). T-bill 25 of 61 years (1965-2025, against 38 before tax).

**How much of the Fed's move savers got (day before the first move to the last move).**

| Cycle | Fed | T-bill | Bank 12-month CD | Savings |
|---|---|---|---|---|
| Dec. 2015-Dec. 2018 hikes | +2.25 | +2.14 (95%) | +0.40 (18%) | +0.03 (1%) |
| Aug. 2019-Mar. 2020 cuts | -2.25 | -1.81 (80%) | -0.11 (5%); -0.43 a year after the last cut | 0.00 (0%) |
| Mar. 2022-Jul. 2023 hikes | +5.25 | +4.81 (92%) | +1.57 (30%) | +0.36 (7%) |
| Sept. 2024-Dec. 2025 cuts | -1.75 | -1.13 (65%) | -0.25 (14%) | -0.07 (4%) |
| Sept. 2026 hike (open) | +0.25 | +0.18 to Nov. | +0.08 to Nov. | +0.02 to Nov. |

Median across cycles since 1982: T-bill 61% of hikes and 67% of cuts by the last move (16 cycles each; T-bills often move before the Fed, so the measured window misses part of it); 6-month market CD 93% of hikes and 76% of cuts (13-14 cycles, 1982-2013).

**Does the bank average follow the 1-year market rate or the Fed?** (testing the author's rule "check one-year market rates, not the decision date"). Three-month changes in the national average 12-month CD (2009-2026, monthly) against three-month changes k months earlier: Fed target (upper) correlation 0.75 at k=0, 0.81 at k=1-2, 0.78 at 3, falling after; 1-year Treasury (DGS1) 0.51 at 0, 0.72 at 2, 0.75 at 3, 0.73 at 5. The average follows the Fed's own moves more closely and sooner; the 1-year rate leads the Fed. Before the 2022 hikes the 1-year Treasury rose from 0.07% (Sept. 1, 2021) to 1.28% (March 15, 2022, the day before the first hike was announced; 1.35% on announcement day); the average 12-month CD went from 0.14% to 0.15%. The rule holds for market rates, not for the national average.

**Now (November 2026), five places cash sits.** Savings 0.39% (+0.02 since September, -3.35% after September inflation); money market account 0.64% (+0.01, -3.09%; FRED MMNDR); 12-month CD 1.81% (+0.08, -1.99%); 3-month T-bill 4.12% (+0.18, +0.22%); 1-year Treasury 4.52% November average (+0.16 from the September average, +0.65%).

**CD rates by term (FDIC national averages, November 2026; series from April 2021).** 1-month 0.23% (high 0.26%, May 2023), 3-month 1.14% (1.69%, Feb. 2024), 6-month 1.40% (1.82%, Aug. 2024), 12-month 1.81% (1.88%, Sept. 2024), 2-year 1.60% (1.61%, Sept. 2026), 3-year 1.42% (1.44%, June 2024), 4-year 1.33% (1.36%, June 2024), 5-year 1.44% (its high, Nov. 2026). After September inflation (3.72%) every term loses: from -3.49% (1-month) to -1.99% (12-month). The 12-month pays the most; longer terms pay less a year, though the 2- and 5-year are at or near their highs since 2021. FRED NDR1MCD … NDR60MCD.

**Gap between market cash and the bank average.** T-bill minus 12-month bank CD: 2.31 points now; median 2.41 since April 2021; median -0.16 from June 2009 to March 2021, when the T-bill sat near zero, except 2018-19 (yearly about +1.5).

**Peaks.** 6-month market CD 17.98% (August 1981), low 0.26% (April 2013), median 5.70% (1964-2013). T-bill 16.30% (May 1981).

### Limits
National averages, not the best rate a saver can find: online banks and credit unions paid well above the average throughout. Market CDs (to 2013) and bank CDs (from 2009) are different instruments. Tax is one illustrative bracket; it ignores state tax and that T-bill interest is exempt from state and local income tax. Past inflation is not the inflation a new CD will face.

### Sources
- FDIC national rates and rate caps: https://www.fdic.gov/national-rates-and-rate-caps
- FRED series pages: https://fred.stlouisfed.org/series/NDR12MCD, https://fred.stlouisfed.org/series/CD6M, https://fred.stlouisfed.org/series/TB3MS, https://fred.stlouisfed.org/series/CPIAUCSL, https://fred.stlouisfed.org/series/SNDR
- IRS tax brackets: https://www.irs.gov/filing/federal-income-tax-rates-and-brackets
- IRS Topic 403, interest received: https://www.irs.gov/taxtopics/tc403
- TreasuryDirect, Treasury bills: https://www.treasurydirect.gov/marketable-securities/treasury-bills/
- Investor.gov, money market funds: https://www.investor.gov/introduction-investing/investing-basics/investment-products/mutual-funds-and-exchange-traded-1

### Cite
MKViz, "CD rates history since 1964," research note, December 2026, https://mkviz.com/cd-rates-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## cd-after-inflation

Data: [cd-after-inflation.csv](cd-after-inflation.csv) · settings: [cd-after-inflation.json](cd-after-inflation.json)

![cd-after-inflation](cd-after-inflation.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_CD6M.csv --colors '#2563eb,#eb6834' --minus data/series/fred_CPIAUCSL.csv --minus-pct-change 12 --name 'Market CD, to 2013' --series 'data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv|Bank CD|real=data/series/fred_CPIAUCSL.csv' --title 'CD rates after inflation since 1964' --to 2026-11-30 --out cd-after-inflation.svg
```

## cd-since-first-hike

Data: [cd-since-first-hike.csv](cd-since-first-hike.csv) · settings: [cd-since-first-hike.json](cd-since-first-hike.json)

![cd-since-first-hike](cd-since-first-hike.svg)

```
./engine/target/release/mkviz-engine figure climbs data/series/fred_DFEDTARU.csv --follower data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv --labels 2015-16,2022-23,Now --prepend data/series/fred_DFEDTAR.csv --since 2015 --title 'Average 12-month bank CD, change in percentage points since the first Fed hike' --years 1 --out cd-since-first-hike.svg
```

## cd-rates-history

Data: [cd-rates-history.csv](cd-rates-history.csv) · settings: [cd-rates-history.json](cd-rates-history.json)

![cd-rates-history](cd-rates-history.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_TB3MS.csv --colors '#0f172a,#eb6834,#16a34a,#2563eb' --from 1964-06-01 --name T-bill --series 'data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv|Bank CD;data/series/fred_CPIAUCSL.csv|Inflation|pct=12;data/series/fred_CD6M.csv|Market CD, to 2013' --title 'CD rates, Treasury bills and inflation since 1964' --out cd-rates-history.svg
```

## cd-beat-inflation

Data: [cd-beat-inflation.csv](cd-beat-inflation.csv) · settings: [cd-beat-inflation.json](cd-beat-inflation.json)

![cd-beat-inflation](cd-beat-inflation.svg)

```
./engine/target/release/mkviz-engine figure hbars - --highlight '2010s (bank)' --line '0.5|Half the years' --rows '1960s:1.0;1970s:0.6;1980s:0.9;1990s:1.0;2000s:0.7;2010s (bank):0.1;2020-25 (bank):0.0' --title 'Years a CD beat inflation, by decade' --unit share --out cd-beat-inflation.svg
```

## cd-fed-follow

Data: [cd-fed-follow.csv](cd-fed-follow.csv) · settings: [cd-fed-follow.json](cd-fed-follow.json)

![cd-fed-follow](cd-fed-follow.svg)

```
./engine/target/release/mkviz-engine figure rowdots - --line '1|All of the Fed'\''s move' --marks 'T-bill,Bank CD,Savings' --rows '2015-18 hikes:0.95,0.18,0.01;2019-20 cuts:0.80,0.05,0.00;2022-23 hikes:0.92,0.30,0.07;2024-25 cuts:0.65,0.14,0.04' --title 'How much of each Fed move savers'\'' rates followed' --unit share --out cd-fed-follow.svg
```

## cd-moves-early

Data: [cd-moves-early.csv](cd-moves-early.csv) · settings: [cd-moves-early.json](cd-moves-early.json)

![cd-moves-early](cd-moves-early.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_DFEDTARU.csv --colors '#64748b,#0f172a,#eb6834' --from 2021-06-01 --mark '2022-03-17|First hike' --name 'Fed rate' --series 'data/series/fred_DGS1.csv|1-yr rate;data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv|Bank CD' --title 'In 2022 the 1-year rate moved first, the bank CD last' --to 2023-12-31 --out cd-moves-early.svg
```

## cd-tbill-gap

Data: [cd-tbill-gap.csv](cd-tbill-gap.csv) · settings: [cd-tbill-gap.json](cd-tbill-gap.json)

![cd-tbill-gap](cd-tbill-gap.svg)

```
./engine/target/release/mkviz-engine figure lines data/series/fred_TB3MS.csv --colors '#0f172a' --from 2009-06-01 --minus data/series/fred_CD12NRNJ.csv,data/series/fred_NDR12MCD.csv --name Gap --title 'How much more a Treasury bill paid than the average bank CD' --out cd-tbill-gap.svg
```
