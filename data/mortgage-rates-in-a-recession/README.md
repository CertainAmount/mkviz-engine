# [Do Mortgage Rates Go Down in a Recession? 6 of the Last 7 Times](https://mkviz.com/mortgage-rates-in-a-recession/)

## Research note

**Question.** Does the US 30-year fixed mortgage rate fall in recessions, by how much, when, and is the fall any different from what the rate does in ordinary months?

**Short answer.** The monthly average was lower in the last month of a recession than in the month the economy peaked in six of seven recessions since the survey began in April 1971. The median change was -0.54 points. By size that is ordinary: the change was outside the usual range of same-length stretches once. By direction it isn't: ordinary stretches fell about half the time. Since 1990 the rate has fallen 5.8 points in total in recessions and the 12 months on each side of them, and risen 3.1 in all other months, all of that rise since 2021. A one-year wait to buy the same house since 1987 ended with a lower payment in 76% of the waits with a recession in them and 37% of the waits without one; 18% of waits had one.

### Definitions
- Mortgage rate: Freddie Mac's Primary Mortgage Market Survey, 30-year fixed, weekly since April 2, 1971 (FRED MORTGAGE30US), averaged by month. The recession of December 1969 to November 1970 came before the survey and is left out.
- Recession: NBER's monthly dates (FRED USREC). Start = the peak month, the month before the first flagged month; end = the trough month, the last flagged month. 1980 and 1981-82 are two recessions in NBER's table and count as two here.
- During: rate in the end month minus rate in the start month. Before: start month minus the highest month of the previous 24 (not earlier than the end of the previous recession). After: the lowest month within 60 months of the end (not later than the start of the next recession) minus the end month.
- Ordinary stretch: every window of the same number of months with no flagged month from first to last. Windows overlap.
- Ordinary month: a month with no recession month in it or in the 12 that follow. A half-point drop counts if any of those 12 months averaged at least 0.50 lower.
- Other ways to measure it: first weekly reading to last weekly reading (moves with single weeks), or the average of the recession months against the year before (hides the drop inside). We keep month to month because a reader's question is about the start and the end.
- Near a recession: months from 11 before the start month through 12 after the end month; the change in a month is that month's average minus the month before.
- Wait: buying the same house 12 months later, for every month from January 1987 to September 2025. House price: Case-Shiller national index. Payment: principal and interest on a 30-year loan at that month's average rate, same share down. A wait has a recession in it if any month from its first to its last is a recession month. The start of 1987 is where the national index starts.
- Rate at an announcement: the last weekly reading before the day of the announcement. For December 1, 2008 that is 5.97%; the reading published that week was 5.53%. Measured from the reading published that week, all six were still followed by a week at least half a point lower.
- Highest unemployment: from the start month to two years after the end, or to the start of the next recession if sooner (for 1980 the full two years would give 9.8%).
- Re-scan: all seven recessions with a mortgage rate in both months are in. None is dropped. The last four are shown apart because each began with inflation under 5% (the first three began above 8%), not because of their results.

### Data
FRED: MORTGAGE30US, USREC, CPIAUCSL, UNRATE, FEDFUNDS, DPRIME, TB3MS (three-month Treasury bills), TERMCBAUTO48NS, TERMCBPER24NS, TERMCBCCALLNS, GS10, DRTSPM, SUBLPDHMSENQ, CSUSHPISA (Case-Shiller national home price index, from 1987, chained to Robert Shiller's long-run series before that). NBER announcement dates. Data through December 24, 2026 (mortgage rate), November 2026 (CPI, unemployment), September 2026 (home prices).

### Method
```
./engine/target/release/mkviz-engine phases fred_MORTGAGE30US.csv --flag fred_USREC.csv --cpi fred_CPIAUCSL.csv \
  --official 1980-06-03,1982-01-06,1991-04-25,2001-11-26,2008-12-01,2020-06-08 --since 1990-01 \
  --loan 400000 --now 7.21 --drop 0.5 --within 12 --near 12 --price fred_CSUSHPISA.csv,shiller_home.csv --wait 12 --wait-from 1987-01
./engine/target/release/mkviz-engine phases fred_MORTGAGE30US.csv --flag fred_USREC.csv --since 1990-01 --until 2021-04 \
  --price fred_CSUSHPISA.csv,shiller_home.csv --wait-from 1971-04 --wait-to 1986-12
./engine/target/release/mkviz-engine figure usual  fred_MORTGAGE30US.csv --flag fred_USREC.csv --out recession-usual.svg
./engine/target/release/mkviz-engine figure phases fred_MORTGAGE30US.csv --flag fred_USREC.csv --since 1990-01 --out recession-phases.svg
./engine/target/release/mkviz-engine figure waits  fred_MORTGAGE30US.csv --flag fred_USREC.csv --price fred_CSUSHPISA.csv --wait 12 --wait-from 1987-01 --out recession-wait.svg
./engine/target/release/mkviz-engine figure during-rates - --series "The Fed's rate=fred_FEDFUNDS.csv;..." --flag fred_USREC.csv --from 1973-01 --out recession-rates.svg
./engine/target/release/mkviz-engine recessions fred_USREC.csv --with fred_UNRATE.csv --after 24
```
New in the engine for this page: `phases` and the `usual`, `phases`, `during-rates` and `waits` frames.

### Results

**Each recession.** Monthly averages.

| Recession | First to last month | Inflation at the start | High of the two years before | Start | Highest during | End | Lowest later | Months from end to low |
|---|---|---|---|---|---|---|---|---|
| 1973-75 | Nov. 1973 to March 1975 | 8.3% | 8.82% | 8.58% | 9.98% | 8.90% | 8.67% (February) | 23 |
| 1980 | Jan. 1980 to July 1980 | 13.9% | 12.90% | 12.88% | 16.33% | 12.19% | 12.19% (July) | 0 |
| 1981-82 | July 1981 to Nov. 1982 | 10.8% | 16.83% | 16.83% | 18.45% | 13.83% | 9.04% (March) | 52 |
| 1990-91 | July 1990 to March 1991 | 4.8% | 11.05% | 10.04% | 10.18% | 9.50% | 6.83% (October) | 31 |
| 2001 | March 2001 to Nov. 2001 | 3.0% | 8.52% | 6.95% | 7.16% | 6.66% | 5.23% (June) | 19 |
| 2007-09 | Dec. 2007 to June 2009 | 4.1% | 6.76% | 6.10% | 6.48% | 5.42% | 3.35% (December) | 42 |
| 2020 | Feb. 2020 to April 2020 | 2.3% | 4.87% | 3.47% | 3.47% | 3.31% | 2.68% (December) | 8 |

**Against ordinary stretches of the same length.** Points.

| Recession | Change | Range of eight in ten ordinary stretches | Ordinary stretches that fell | Fell more than in this recession |
|---|---|---|---|---|
| 1973-75 | 0.32 points | -1.22 points to 1.41 points | 52% | 65% |
| 1980 | -0.69 points | -0.75 points to 0.85 points | 51% | 12% |
| 1981-82 | -3.01 points | -1.22 points to 1.41 points | 52% | 1% |
| 1990-91 | -0.54 points | -0.87 points to 0.99 points | 52% | 20% |
| 2001 | -0.29 points | -0.87 points to 0.99 points | 52% | 36% |
| 2007-09 | -0.68 points | -1.21 points to 1.47 points | 50% | 24% |
| 2020 | -0.16 points | -0.36 points to 0.46 points | 52% | 32% |

The change was outside the ordinary range once, in 1981-82.

**Half a point lower, by how long you give it.**

| Within | From the month a recession began | From ordinary months |
|---|---|---|
| 6 months | 2 of 7 | 25% of 547 |
| 12 months | 4 of 7 | 42% of 499 |
| 18 months | 6 of 7 | 50% of 457 |
| 24 months | 6 of 7 | 53% of 415 |

The post quotes the 18-month line because the recession's edge shows only after a year. Since January 1990 the 12-month share for ordinary months is 45% of 353. Counting only one start month a year, so that no two 12-month windows overlap, the share runs from 36% to 48% across the 12 possible start months.

**Months near a recession and all the others, since January 1990.**

| Months counted on each side | Near a recession, points | All other months, points |
|---|---|---|
| 0 (recession months only) | -1.7 (36 months) | -1.0 (407) |
| 6 | -4.5 (84) | +1.8 (359) |
| 12 | -5.8 (126) | +3.1 (317) |
| 18 | -7.8 (168) | +5.1 (275) |
| 24 | -4.6 (210) | +1.9 (233) |

The +3.1 in the other months comes from the 2021-23 rise: from February 1990 through April 2021 the other 249 months took one point off the rate. From April 2021 to December 2026 the rate rose 4.1 points with no recession. Per recession since 1990, year before to year after, the fall was 0.9 to 2.2 points, 1.5 on average. Since April 1971 the same split at 12 months gives -1.2 and +1.1, because rates were climbing into the first three recessions: around those, year before to year after, the rate rose 1.2 to 6.4 points.

**A one-year wait to buy the same house, January 1987 to September 2025 starts.**

| The wait | Waits | Payment lower at the end |
|---|---|---|
| A recession came | 84 | 64 (76%) |
| No recession came | 381 | 140 (37%) |

All waits together: 44% ended lower. Before 1987, with Shiller's home prices (April 1971 to December 1986 starts), 20% of 74 waits with a recession in them ended lower and 20% of 115 without; those three recessions began with inflation above 8%. Of the 241 waits since 1987 that had no recession and cost more, 160 also ended with a higher rate. Since 1987, drops of more than a point beat home prices in all 58 waits that had one (all 96 since 1971), and drops of half a point to a point in 89 of 105.

By recession: 1990-91 16 of 20 waits ended lower, 2001 eight of 20, 2007-09 29 of 30, 2020 11 of 14. The good odds rest on four recessions, not 84 separate cases. The median change in the payment was -4.6% with a recession and +3.8% without one. The rate itself was lower a year later in 77 of 84 waits with a recession and 219 of 381 without.

**When the drop came.** For the four recessions since 1990, 35% of the fall from the high to the low came before the start, 13% during and 52% after. The same three parts took 30%, 19% and 52% of the months. The high and the low are picked afterward, which makes "before" and "after" look large by construction. Without picking them, the average change a month was -0.04 points over the 12 months before the start, -0.05 points during and -0.04 points over the 12 months after the end.

**The four lead-ups.** From the high of the two years before to the start: 15, 10, 17 and 15 months, and 0.67 points to 1.56 points points.

**Other rates, median change during a recession since 1973.** Fed funds -4.03 points (seven of seven fell); three-month Treasury bills -2.55 points (seven of seven); prime -3.22 points (seven of seven); 30-year mortgage -0.54 points (six of seven); 48-month new car loans -0.16 points (five of seven). The average credit card rate rose 0.96 points from November 2007 to August 2009 while prime fell.

**The payment on the same house.** Home prices from the national index, principal and interest on a 30-year loan, same share down.

| Recession | Mortgage rate, points | Home prices | Payment | Highest unemployment, to two years after |
|---|---|---|---|---|
| 1973-75 | 0.32 points | +13.4% | +16.7% | 9.0% |
| 1980 | -0.69 points | +4.5% | -0.6% | 7.8% |
| 1981-82 | -3.01 points | +1.3% | -16.0% | 10.8% |
| 1990-91 | -0.54 points | -2.0% | -6.4% | 7.8% |
| 2001 | -0.29 points | +4.3% | +1.2% | 6.3% |
| 2007-09 | -0.68 points | -15.1% | -21.1% | 10.0% |
| 2020 | -0.16 points | +0.4% | -1.5% | 14.8% |

**After the official word.** Weekly readings.

| Announced | Recession | Rate that week | Change a year later |
|---|---|---|---|
| June 3, 1980 | 1980 | 13.20% | 3.60 points |
| Jan. 6, 1982 | 1981-82 | 17.04% | -3.47 points |
| April 25, 1991 | 1990-91 | 9.47% | -0.62 points |
| Nov. 26, 2001 | 2001 | 6.75% | -0.72 points |
| Dec. 1, 2008 | 2007-09 | 5.97% | -1.19 points |
| June 8, 2020 | 2020 | 3.18% | -0.19 points |

Lower a year later: five of six. Of all 2,378 weeks since June 1980, 63% were followed by a lower rate a year later. At some point within a year, the weekly average was at least half a point below the last reading before the announcement after all six; of 1,883 weeks since June 1980 with no recession in the following year, 54% were followed by such a week. By monthly averages it is four of six.

**The 10-year Treasury yield when each recession began, against a year earlier.** 1973 +0.45, 1980 +1.70, 1981 +4.03, 1990 +0.45, 2001 -1.37, 2007 -0.46, 2020 -1.18.

**Lenders.** Net share of banks tightening standards: 74% on prime mortgages in the July 2008 survey, 55% on mortgages Fannie Mae and Freddie Mac buy in July 2020, 0% in October 2026. The survey's categories changed in 2015, so the two peaks aren't the same question.

**First-time buyers.** 47% of home sales in July 2008-June 2009, the highest in the National Association of Realtors' survey back to 1981; the previous high was 44% in 1991. A federal tax credit for first-time buyers was in force in 2009.

**Arithmetic for today.** At 7.21% a $400,000 30-year loan costs $2,718 a month; half a point lower, $2,584, or $134 less. Closing costs of 2% take 60 months to earn back at that saving. $50,000 in Treasury bills earns $106 less a month after a fall of 2.55 points.

### What the numbers can't show
Seven recessions is a small sample and no two began alike. Nobody waiting knows whether a recession will come, so the two waiting figures can't be used as odds for one decision without also asking how likely a recession is. 2020 lasted two months and the Fed bought mortgage bonds in it. The comparison with ordinary stretches says how unusual each move was, not what caused it.

### Sources
Freddie Mac PMMS via FRED (MORTGAGE30US); NBER US business cycle dates and committee announcements; Federal Reserve H.15, G.19 and Senior Loan Officer Opinion Survey via FRED; BLS via FRED; S&P Cotality Case-Shiller via FRED; Robert Shiller, *Irrational Exuberance* data; National Association of Realtors, 2009 Profile of Home Buyers and Sellers (press release, November 2009); DeFusco and Mondragon, "No Job, No Money, No Refi: Frictions to Refinancing in a Recession," *Journal of Finance* 75(5), 2020.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## recession-usual

Data: [recession-usual.csv](recession-usual.csv) · settings: [recession-usual.json](recession-usual.json)

![recession-usual](recession-usual.svg)

```
./engine/target/release/mkviz-engine figure usual data/series/fred_MORTGAGE30US.csv --flag data/series/fred_USREC.csv --title 'Change in the 30-year mortgage rate during each recession against ordinary stretches of the same length' --out recession-usual.svg
```

## recession-phases

Data: [recession-phases.csv](recession-phases.csv) · settings: [recession-phases.json](recession-phases.json)

![recession-phases](recession-phases.svg)

```
./engine/target/release/mkviz-engine figure phases data/series/fred_MORTGAGE30US.csv --flag data/series/fred_USREC.csv --since 1990-01 --title 'Points the 30-year mortgage rate fell before, during and after each recession since 1971' --out recession-phases.svg
```

## recession-rates

Data: [recession-rates.csv](recession-rates.csv) · settings: [recession-rates.json](recession-rates.json)

![recession-rates](recession-rates.svg)

```
./engine/target/release/mkviz-engine figure during-rates - --flag data/series/fred_USREC.csv --from 1973-01 --series 'The Fed'\''s rate=data/series/fred_FEDFUNDS.csv;3-month Treasury bill=data/series/fred_TB3MS.csv;Prime rate (base for HELOCs)=data/series/fred_DPRIME.csv;30-year mortgage=data/series/fred_MORTGAGE30US.csv;48-month new car loan=data/series/fred_TERMCBAUTO48NS.csv' --title 'Change in five interest rates during each US recession since 1973' --out recession-rates.svg
```

## recession-wait

Data: [recession-wait.csv](recession-wait.csv) · settings: [recession-wait.json](recession-wait.json)

![recession-wait](recession-wait.svg)

```
./engine/target/release/mkviz-engine figure waits data/series/fred_MORTGAGE30US.csv --flag data/series/fred_USREC.csv --price data/series/fred_CSUSHPISA.csv --title 'One-year waits to buy the same house since 1987: how often the payment ended lower, with and without a recession' --wait 12 --wait-from 1987-01 --out recession-wait.svg
```
