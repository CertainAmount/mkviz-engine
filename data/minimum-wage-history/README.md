# [Minimum Wage History by Year Shows $7.25 Worth the Least Since 1949](https://mkviz.com/minimum-wage-history/)

## Research note

**Question.** How has the US minimum wage changed since 1938, what is it worth after inflation, and what minimum actually applies to American jobs once state laws are counted?

**Short answer.** The federal minimum ($7.25 since July 24, 2009) buys less in November 2026 than in any month from January 1950 to August 2026; it was lower only in September and October 2026 (by up to 3 cents) and before the January 1950 raise ($5.70 in December 1949, in November 2026 dollars). Averaged across jobs, the minimum that applies was $12.01 in January 2026 and will be $12.28 on January 1, 2027.

### Definitions
- Federal minimum: the Fair Labor Standards Act rate for jobs covered by the 1938 act (Labor Department history chart; FRED FEDMINNFRWG by month). Jobs first covered by the 1966 amendments had lower rates until 1977-78 ($1.15 in February 1968).
- Average minimum across jobs: for each state and D.C., the higher of the federal rate and the state's own on January 1, weighted by nonfarm payroll jobs in that state and month. It measures the law where jobs are, not what anyone is paid. It leaves out city and county minimums, so it understates the minimum in places like Seattle or Denver.
- Today's dollars: consumer price index, all urban consumers, not seasonally adjusted (CPIAUCNS), November 2026 = 1. January 2027 is shown in November 2026 dollars, the latest month published.
- Re-scan: all 50 states and D.C. in every year from 1968. Alabama, Louisiana, Mississippi, South Carolina and Tennessee have no state minimum and count at the federal rate; Georgia and Wyoming have a lower one and count at the federal rate. No state dropped.
- The average runs from 1998. Earlier state data skip years (1989-90 carry 1988 rates) and include rates that covered only some workers (California in 1968-72), so we don't publish them.
- State rates: FRED's January 1 series, compared cell by cell with the Labor Department's table for 1998, 2007, 2010, 2021 and 2024. Corrections: Virginia, Florida, Connecticut, Nevada, Oregon and D.C. for January 2021, where the source lists a rate that began later or earlier in the year; New York and Oregon from 2024, where FRED switches to the highest regional rate; California 2017-2022, where FRED lists the rate for employers with 25 or fewer workers and we use the one for larger employers. We use the standard statewide rate in every year. In other years a few states' rates began in the middle of the year, so single years can be off by a few cents.
- Florida went to $15 on Sept. 30, 2026.

### Data
FRED: FEDMINNFRWG, STTMINWG** (45 states and D.C.), **NAN (payroll jobs, 50 states and D.C.), CPIAUCNS, PCEPI, AHETPI. January 1, 2027 rates: Polsinelli's list of November 30, 2026, cross-checked with Nextep (November 12, 2026); current rates checked with the Labor Department's state page (November 5, 2026).

### Method
```
./engine/target/release/mkviz-engine floors fred_FEDMINNFRWG.csv --states "AL,AK,...,WY" --rates "fred_STTMINWG{}.csv" --jobs "fred_{}NAN.csv" --cpi fred_CPIAUCNS.csv --from 1968 --to 2027 --at "1968=2,1972=2" --next "2017:CA=10.50;2018:CA=11.00;2019:CA=12.00;2020:CA=13.00;2022:CA=15.00;2021:CA=14.00,VA=7.25,FL=8.65,CT=12.00,NV=9.00,DC=15.00,OR=12.00;2024:NY=15.00,OR=14.20;2025:NY=15.50,OR=14.70;2026:NY=16.00,OR=15.05;2027:NY=16.00,OR=15.55,FL=15.00,AZ=15.65,CA=17.40,CO=15.71,CT=17.48,ME=15.70,MI=15.00,MN=11.87,MT=11.20,NE=15.26,NJ=16.48,OH=11.40,RI=17.00,SD=12.30,VT=14.91,VA=13.75,WA=17.73"
./engine/target/release/mkviz-engine figure floors ... --avg-from 1998 --names "Average job,Federal" --out minimum-wage-floors.svg
./engine/target/release/mkviz-engine figure tiles - --unit usd --breaks "8,12,15,17" --rows "AL:7.25;..." --out minimum-wage-states-2027.svg
```
New in the engine for this page: `floors` (the job-weighted minimum, the loss between raises, the places at or above the federal peak), `figure floors`, `figure tiles --unit usd`.

### Results
**Every raise.**

| Raised | Federal minimum | In November 2026 dollars | Months it lasted | Buying power lost by the end |
|---|---|---|---|---|
| July 2009 | $7.25 | $11.31 | 209 so far | 36% |
| July 2008 | $6.55 | $10.01 | 12 | none |
| July 2007 | $5.85 | $9.44 | 12 | 5% |
| Sept. 1997 | $5.15 | $10.74 | 118 | 23% |
| Oct. 1996 | $4.75 | $10.08 | 11 | 2% |
| April 1991 | $4.25 | $10.56 | 66 | 14% |
| April 1990 | $3.80 | $9.91 | 12 | 5% |
| Jan. 1981 | $3.35 | $12.94 | 111 | 32% |
| Jan. 1980 | $3.10 | $13.39 | 12 | 10% |
| Jan. 1979 | $2.90 | $14.27 | 12 | 11% |
| Jan. 1978 | $2.65 | $14.25 | 12 | 8% |
| Jan. 1976 | $2.30 | $13.90 | 24 | 10% |
| Jan. 1975 | $2.10 | $13.54 | 12 | 6% |
| May 1974 | $2 | $13.83 | 8 | 6% |
| Feb. 1968 | $1.60 | $15.72 | 75 | 29% |
| Feb. 1967 | $1.40 | $14.30 | 12 | 4% |
| Sept. 1963 | $1.25 | $13.68 | 41 | 7% |
| Sept. 1961 | $1.15 | $12.88 | 24 | 2% |
| March 1956 | $1 | $12.54 | 66 | 10% |
| Jan. 1950 | 75 cents | $10.72 | 74 | 12% |
| Oct. 1945 | 40 cents | $7.43 | 51 | 23% |
| Oct. 1939 | 30 cents | $7.20 | 72 | 23% |
| Oct. 1938 | 25 cents | $6.00 | 12 | 1% |

**States above the federal rate.**

| January | States and D.C. above the federal minimum | Share of jobs there | Their average minimum, November 2026 dollars |
|---|---|---|---|
| 1998 | 7 | 6% | $11.36 |
| 2007 | 30 | 69% | $11.46 |
| 2010 | 15 | 32% | $12.24 |
| 2021 | 30 | 60% | $14.83 |
| 2027 | 31 | 63% | $15.28 |

**Since January 2021.** The average across jobs went from $12.62 to $12.28 in November 2026 dollars (-2.7%). The federal rate lost +22.2%, and +37% of jobs are in states where it applies.

**Which price index.** With the PCE price index (from 1959, through October 2026), the February 1968 rate is worth $11.93, not $15.72. The federal rate is still at its lowest since that series starts. Places at or above the 1968 peak in January 2027: eight by the CPI, 26 by the PCE index. The average across jobs went from $12.37 in January 2021 to $12.29. What holds on both: the federal rate is at its low, the current stretch is the costliest, and the average is within 3% of its January 2021 value. What does not: how high 1968 was.

**Against pay.** The federal minimum was +54% of average hourly pay of production and nonsupervisory workers in February 1968 and is +22% now.

**State rates without a scheduled January 2027 raise and set by 2025.**

| State | Minimum | Unchanged since | Buying power lost |
|---|---|---|---|
| West Virginia | $8.75 | 2016 | 30% |
| Arkansas | $11 | 2021 | 22% |
| Massachusetts | $15 | 2023 | 11% |
| New Mexico | $12 | 2023 | 11% |
| Maryland | $15 | 2024 | 8% |
| Nevada | $12 | July 2024 | 6% |
| Delaware | $15 | 2025 | 5% |
| Illinois | $15 | 2025 | 5% |

**Every year.**

| January | Federal minimum | In November 2026 dollars |
|---|---|---|
| 2027 | $7.25 | $7.25 |
| 2026 | $7.25 | $7.49 |
| 2025 | $7.25 | $7.67 |
| 2024 | $7.25 | $7.90 |
| 2023 | $7.25 | $8.14 |
| 2022 | $7.25 | $8.67 |
| 2021 | $7.25 | $9.31 |
| 2020 | $7.25 | $9.44 |
| 2019 | $7.25 | $9.68 |
| 2018 | $7.25 | $9.83 |
| 2017 | $7.25 | $10.03 |
| 2016 | $7.25 | $10.28 |
| 2015 | $7.25 | $10.42 |
| 2014 | $7.25 | $10.42 |
| 2013 | $7.25 | $10.58 |
| 2012 | $7.25 | $10.75 |
| 2011 | $7.25 | $11.06 |
| 2010 | $7.25 | $11.24 |
| 2009 | $6.55 | $10.42 |
| 2008 | $5.85 | $9.31 |
| 2007 | $5.15 | $8.55 |
| 2006 | $5.15 | $8.73 |
| 2005 | $5.15 | $9.08 |
| 2004 | $5.15 | $9.34 |
| 2003 | $5.15 | $9.52 |
| 2002 | $5.15 | $9.77 |
| 2001 | $5.15 | $9.88 |
| 2000 | $5.15 | $10.25 |
| 1999 | $5.15 | $10.53 |
| 1998 | $5.15 | $10.71 |
| 1997 | $4.75 | $10.03 |
| 1996 | $4.25 | $9.25 |
| 1995 | $4.25 | $9.50 |
| 1994 | $4.25 | $9.77 |
| 1993 | $4.25 | $10.02 |
| 1992 | $4.25 | $10.34 |
| 1991 | $3.80 | $9.49 |
| 1990 | $3.35 | $8.84 |
| 1989 | $3.35 | $9.30 |
| 1988 | $3.35 | $9.73 |
| 1987 | $3.35 | $10.12 |
| 1986 | $3.35 | $10.27 |
| 1985 | $3.35 | $10.67 |
| 1984 | $3.35 | $11.05 |
| 1983 | $3.35 | $11.51 |
| 1982 | $3.35 | $11.94 |
| 1981 | $3.35 | $12.94 |
| 1980 | $3.10 | $13.39 |
| 1979 | $2.90 | $14.27 |
| 1978 | $2.65 | $14.25 |
| 1977 | $2.30 | $13.21 |
| 1976 | $2.30 | $13.90 |
| 1975 | $2.10 | $13.54 |
| 1974 | $1.60 | $11.54 |
| 1973 | $1.60 | $12.62 |
| 1972 | $1.60 | $13.08 |
| 1971 | $1.60 | $13.51 |
| 1970 | $1.60 | $14.22 |
| 1969 | $1.60 | $15.10 |
| 1968 (Feb.) | $1.60 | $15.72 |

### Limits
State law has exemptions, small-employer rates, tipped rates and youth rates that the average ignores. Cities and counties are left out. Weights are all payroll jobs, not low-wage jobs. The CPI had a different treatment of housing before 1983, which makes the 1968 value higher than under the PCE index.

### Sources
- Labor Department, history of federal minimum wage rates: https://www.dol.gov/agencies/whd/minimum-wage/history/chart
- Labor Department, changes in basic minimum wages under state law: https://www.dol.gov/agencies/whd/state/minimum-wage/history
- Labor Department, state minimum wage laws: https://www.dol.gov/agencies/whd/minimum-wage/state
- FRED: https://fred.stlouisfed.org/series/FEDMINNFRWG, https://fred.stlouisfed.org/series/CPIAUCNS, https://fred.stlouisfed.org/series/PCEPI
- BLS, hourly workers at or below the federal minimum, 2025: https://www.bls.gov/cps/cpsaat44.htm
- Polsinelli, January 1, 2027 update: https://www.polsinelli.com/polsinelli-at-work/jan-1-2027-minimum-wage-update-state-and-local-increases

### Cite
MKViz, "Minimum wage history since 1938," research note, December 2026, https://mkviz.com/minimum-wage-history/

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## minimum-wage-floors

Data: [minimum-wage-floors.csv](minimum-wage-floors.csv) · settings: [minimum-wage-floors.json](minimum-wage-floors.json)

![minimum-wage-floors](minimum-wage-floors.svg)

```
./engine/target/release/mkviz-engine figure floors data/series/fred_FEDMINNFRWG.csv --at 1968=2,1972=2 --avg-from 1998 --cpi data/series/fred_CPIAUCNS.csv --from 1968 --jobs 'data/macro/fred_{}NAN.csv' --names 'Average job,Federal' --next '2017:CA=10.50;2018:CA=11.00;2019:CA=12.00;2020:CA=13.00;2022:CA=15.00;2021:CA=14.00,VA=7.25,FL=8.65,CT=12.00,NV=9.00,DC=15.00,OR=12.00;2024:NY=15.00,OR=14.20;2025:NY=15.50,OR=14.70;2026:NY=16.00,OR=15.05;2027:NY=16.00,OR=15.55,FL=15.00,AZ=15.65,CA=17.40,CO=15.71,CT=17.48,ME=15.70,MI=15.00,MN=11.87,MT=11.20,NE=15.26,NJ=16.48,OH=11.40,RI=17.00,SD=12.30,VT=14.91,VA=13.75,WA=17.73' --rates 'data/macro/fred_STTMINWG{}.csv' --states AL,AK,AZ,AR,CA,CO,CT,DE,DC,FL,GA,HI,ID,IL,IN,IA,KS,KY,LA,ME,MD,MA,MI,MN,MS,MO,MT,NE,NV,NH,NJ,NM,NY,NC,ND,OH,OK,OR,PA,RI,SC,SD,TN,TX,UT,VT,VA,WA,WV,WI,WY --title 'The federal minimum wage since 1968 and the average minimum across all jobs since 1998, in November 2026 dollars' --to 2027 --out minimum-wage-floors.svg
```

## minimum-wage-states-2027

Data: [minimum-wage-states-2027.csv](minimum-wage-states-2027.csv) · settings: [minimum-wage-states-2027.json](minimum-wage-states-2027.json)

![minimum-wage-states-2027](minimum-wage-states-2027.svg)

```
./engine/target/release/mkviz-engine figure tiles - --breaks 8,12,15,17 --rows 'AL:7.25;AK:14;AZ:15.65;AR:11;CA:17.40;CO:15.71;CT:17.48;DE:15;DC:18.40;FL:15;GA:7.25;HI:16;ID:7.25;IL:15;IN:7.25;IA:7.25;KS:7.25;KY:7.25;LA:7.25;ME:15.70;MD:15;MA:15;MI:15;MN:11.87;MS:7.25;MO:15;MT:11.20;NE:15.26;NV:12;NH:7.25;NJ:16.48;NM:12;NY:16;NC:7.25;ND:7.25;OH:11.40;OK:7.25;OR:15.55;PA:7.25;RI:17;SC:7.25;SD:12.30;TN:7.25;TX:7.25;UT:7.25;VT:14.91;VA:13.75;WA:17.73;WV:8.75;WI:7.25;WY:7.25' --title 'Minimum wage by state on January 1, 2027' --unit usd --out minimum-wage-states-2027.svg
```
