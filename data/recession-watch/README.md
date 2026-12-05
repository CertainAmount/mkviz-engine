# [Is a Recession Coming? Jobs Fell in November, but the Warning Lights Are Off](https://mkviz.com/recession-watch/)

## Research note

**Question.** Do three early recession warnings (the Sahm rule, a 20% rise in the 4-week average of jobless claims from its one-year low, an inverted 10-year minus 3-month yield curve) say a recession is coming, how often has each been right, and do two lit together mean more?

**Short answer.** As of mid-November 2026 none is on: Sahm -0.03, claims average 194,000 near its low, model 9%. Since 1968 the claims warning lit 17 times and a recession began within a year five times. Since 1982, outside recessions and the year after each, two of the three were on together four times; two came before a recession, and the yield curve was in every pair. Claims and the Sahm rule were never on together outside that aftermath since 1968.

### Data
FRED: SAHMREALTIME, ICSA (weekly), T10Y3M (daily), UNRATE, USREC (NBER recession months).

### Method
A signal is on in a month if any reading that month crossed its line (Sahm 0.5 or more; claims 4-week average 20% or more above its 52-week low; spread below zero). Pairs are runs of months with at least two on, starting outside a recession and outside the 12 months after one ended. Lead is months from the first month of a run to the next recession start; for each recession start, whether a pair was on in the 12 months before.

```
./engine/target/release/mkviz-engine together data/series/fred_USREC.csv --signals "data/series/fred_ICSA.csv threshold=0.2 avg=4 from-low=52;data/series/fred_SAHMREALTIME.csv threshold=0.5;data/series/fred_T10Y3M.csv threshold=0 below" --k 2 --settle 12 --window 12
./engine/target/release/mkviz-engine lead data/series/fred_ICSA.csv --avg 4 --from-low 52 --threshold 0.2 --event data/series/fred_USREC.csv
```
(`together`, and the `events_checked`/`events_caught` fields of `lead`, were added to the engine for this update.)

### Results

| Two on together | Which two | Recession within a year |
|---|---|---|
| Oct. 1989 | Claims, yield curve | Aug. 1990 (10 months) |
| Nov. 2000 | Claims, yield curve | Apr. 2001 (5 months) |
| June 2023 | Claims, yield curve | None so far |
| July 2024 | Sahm rule, yield curve | None so far |

- Recessions without a pair in the 12 months before: 2008, 2020.
- Single lights, caught within 12 months before to 3 months after each recession start: claims 8 of 8 (since 1970), Sahm 7 of 8 (in 1990 it reached 0.5 in November, three months in, just past the window), yield curve 4 of 4 (since 1982).

### Limits
- Four pairs and four recessions since 1982 is a very small sample.
- Revised data, not what was known at the time (except the real-time Sahm series).
- The month rule ("any reading that month") turns daily and weekly series on more easily than a monthly average would. With monthly averages the four pairs stay the same, but the 1989 pair starts in December (8 months before the recession, not 10).

### Update, Dec. 5, 2026: months of job losses and a shrinking labor force

**Question.** Payrolls fell about 6,000 in November 2026 while unemployment fell to 4.0%. How often has a month of job losses outside a recession come before one, and why is the jobless rate falling?

**Method.** A losing month is a fall in total nonfarm payrolls (PAYEMS, today's revised data) from the month before. Months inside an NBER recession (USREC) and in the 12 months after one ended are dropped. For each remaining month, months to the next recession start. Stretches: any 12-month span outside a recession and the year after one with four or more losing months. Labor force: CLF16OV, change over 12 months.

```
# rw-lossyears-input.csv: 12 in each month PAYEMS fell (11 in 2026, which has 11 months so far), else 0; zero.csv: the same dates with 0
./engine/target/release/mkviz-engine figure years zero.csv --final rw-lossyears-input.csv --flag data/macro/fred_USREC.csv --marks 0 --out rw-lossyears.svg   # bar = months of job losses that year
```
Counts of losing months and leads were tallied from the same two files (one pass over PAYEMS and USREC).

**Results.**
- 1948-2024: 51 losing months outside recessions and the year after; a recession began within 12 months after 22. Since 1983: six of 20.
- Since January 2025: eight losing months (Jan., June, Aug., Oct. and Dec. 2025; Feb., July and Nov. 2026), no recession so far; four in the latest 12 months.
- Stretches of four or more losing months in a year outside recessions: 1948 (recession Nov. 1948), 1951-53 (recession Aug. 1953), 1957 (Sept. 1957), 2003-04 (none until the end of 2007), 2025-26: three of the four earlier stretches ended in a recession.
- Payrolls rose 760,000 (0.5%) in the 12 months to November 2026; outside recessions and the two years after one, 12-month growth this slow came only in 1952 and 2003-04.
- The labor force fell 1 million over the same 12 months while unemployment fell from 4.5% to 4.0%. Twelve-month labor-force declines outside recessions: early 1950s, 1957, 1962, 2010-11, 2013-14.
- New York Fed yield-curve model (Prob_Rec.pdf, October 2026 spread): 12% chance of a recession in October 2027; ours 9%.
- Initial claims in the week of Nov. 28, 2026 (181,000) were above only seven weeks since 1967, all in 1968-69.

**Limits.** Revised payroll data, not first estimates: a month counted as a loss today may have first been reported as a gain, and November 2026 will be revised twice. Four earlier stretches is too few for odds.

### Sources
- FRED series above: https://fred.stlouisfed.org/
- Claudia Sahm's rule, FRED SAHMREALTIME: https://fred.stlouisfed.org/series/SAHMREALTIME

### Builds on and leads to
- [Recession indicators](https://mkviz.com/recession-indicators/): whether a recession has already started, by the six numbers the NBER names.

### Cite
MKViz (2026). *Recession watch.* https://mkviz.com/recession-watch/ ; code and data: https://github.com/CertainAmount/mkviz-engine/tree/main/data/recession-watch

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## rw-board

Data: [rw-board.csv](rw-board.csv) · settings: [rw-board.json](rw-board.json)

![rw-board](rw-board.svg)

```
./engine/target/release/mkviz-engine figure board ../../macro/fred_UNRATE.csv --rows 'Sahm rule (unemployment):0.0:0.5:1.0:Below zero · lights at 0.5;Jobless claims vs. 1-year low:0.0:0.2:0.4:At the low · lights at +20%;Chance of recession within a year:0.09:0.2:0.6:9% · lights at 20-30%' --title 'Three recession warning lights, as of early December 2026' --out rw-board.svg
```

## rw-lossyears

Data: [rw-lossyears.csv](rw-lossyears.csv) · settings: [rw-lossyears.json](rw-lossyears.json)

![rw-lossyears](rw-lossyears.svg)

```
./engine/target/release/mkviz-engine figure years /tmp/claude-1000/s/271762901062/scratchpad/zero.csv --final rw-lossyears-input.csv --flag ../../macro/fred_USREC.csv --marks 0 --title 'Months each year when US payroll jobs fell, 1948-2026' --out rw-lossyears.svg
```
