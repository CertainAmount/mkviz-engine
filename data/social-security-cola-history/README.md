# [Social Security COLA History by Year: Has It Kept Up With Prices?](https://mkviz.com/social-security-cola-history/)

# Social Security COLA history: did it keep up with inflation? (research note, 2026-12-20)

Page: /social-security-cola-history/ (C2.1 long). Data through November 2026 CPI; COLA through the 3.6% raise effective December 2026 (paid January 2027).

## Question
How big has each Social Security cost-of-living adjustment been, and has the check kept up with prices: the index the law uses (CPI-W), prices for older Americans (BLS research index R-CPI-E), and Medicare Part B, which is taken out of most checks?

## Method
- COLA series: SSA Office of the Chief Actuary table (ssa.gov/OACT/COLA/colaseries.html; the live page refuses automated fetches, read from the Internet Archive copy of 2026-12-13). 1975-1982 COLAs took effect in June; from 1983 in December, paid in January checks. The page labels raises by the year they are paid ("2027 COLA" = SSA's December 2026 row).
- Check: our own recomputation of every COLA since 1984 from CPI-W (third-quarter average over the last third quarter that produced a COLA, rounded to 0.1) matches SSA in every year except two where SSA used CPI as first published (December 1990: SSA 5.4, ours 5.3; December 1998: SSA 1.3, ours 1.4).
- Cumulative: a check raised by every COLA from December 1983 through December 2025 against CPI-W, CPI-U (not seasonally adjusted) and R-CPI-E from December 1982 (R-CPI-E's base) to November 2026; then with the January 2027 raise.
- Year paid: each COLA against inflation from December before the checks rise to the next December (for the raise paid in 2026, to November 2026).
- Erosion: from each January (check fixed for the year) to the month that year with the highest CPI-W.
- Figure lagsteps: CPI-W monthly and a check set to 100 in January 2020, rising each January by that year's COLA. Months where prices are above the check are shaded. The start month is arbitrary: the check is always set from last year's third-quarter prices, so prices lead it in most months by design; what matters is how wide the gap gets.
- Part B: standard monthly premium, Medicare Trustees Report 2026, Table III.C2 (calendar years 1985, 1990-2026); 2027 from the CMS notice (Nov. 17, 2026; Federal Register public inspection 2026-23601). The premium's share of a COLA-indexed check changes by premium growth / COLA growth, whatever the check's size.

## Results
- 52 automatic COLAs, 1975-2026: average 3.73%, median 2.95%; since 2000 average 2.63%. Highest 14.3% (1980); none in three years (raises effective December 2009, 2010, 2015, i.e. no raise in January 2010, 2011, 2016).
- Cumulative from December 1982 to November 2026: check x3.267 (x3.385 with January 2027), CPI-W x3.356, CPI-U x3.443, R-CPI-E x3.677. With the 2027 raise the check is level with CPI-W and about 7.9% behind R-CPI-E.
- Year paid (43 COLAs, December 1983-December 2025): below CPI-W inflation in the year paid in 22, below R-CPI-E in 23. R-CPI-E rose faster than CPI-W in 32 of 43 years.
- Erosion within the year: median 2.45% since 1985; worst 6.8% (2021), 5.7% (2022), 4.8% (1990).
- Low point since 2020: October 2022, the check bought 8.0% less than in January 2020; the 8.7% raise in January 2023 closed most of it.
- Part B premium $28.60 (1990) to $209.40 (2027): x7.32; a COLA-indexed check x2.67 over the same raises (January 1991 through January 2027). Premium share of the check x2.75. Premium rose by a larger percent than the COLA in 25 of 37 years (1991-2027). 2027: premium +3.2% against COLA 3.6%, the first year since 2023 the premium rose less.

### By decade (raises by year paid)
| Paid | Average | High | Low | Below CPI-W in year paid |
|---|---|---|---|---|
| 1975-1979 | 7.3 | 9.9 (1979) | 5.9 (1977) | not compared |
| 1980s | 5.8 | 14.3 (1980) | 1.3 (1987) | 5 of 6 |
| 1990s | 3.1 | 5.4 (1991) | 1.3 (1999) | 4 of 10 |
| 2000s | 3.0 | 5.8 (2009) | 1.4 (2003) | 5 of 10 |
| 2010s | 1.4 | 3.6 (2012) | 0.0 (2010, 2011, 2016) | 4 of 10 |
| 2020s | 3.7 | 8.7 (2023) | 1.3 (2021) | 4 of 7 |

### Every year
| SSA year (effective) | Paid from | COLA % | CPI-W in year paid % | R-CPI-E in year paid % | Part B premium in year paid $ |
|---|---|---|---|---|---|
| 1975 | Jun 1975 | 8.0 |  |  |  |
| 1976 | Jun 1976 | 6.4 |  |  |  |
| 1977 | Jun 1977 | 5.9 |  |  |  |
| 1978 | Jun 1978 | 6.5 |  |  |  |
| 1979 | Jun 1979 | 9.9 |  |  |  |
| 1980 | Jun 1980 | 14.3 |  |  |  |
| 1981 | Jun 1981 | 11.2 |  |  |  |
| 1982 | Jun 1982 | 7.4 |  |  |  |
| 1983 | Jan 1984 | 3.5 | 3.6 | 4.1 |  |
| 1984 | Jan 1985 | 3.5 | 3.6 | 4.1 |  |
| 1985 | Jan 1986 | 3.1 | 0.6 | 1.8 |  |
| 1986 | Jan 1987 | 1.3 | 4.5 | 4.5 |  |
| 1987 | Jan 1988 | 4.2 | 4.4 | 4.5 |  |
| 1988 | Jan 1989 | 4.0 | 4.5 | 5.2 |  |
| 1989 | Jan 1990 | 4.7 | 6.1 | 6.6 | 28.6 |
| 1990 | Jan 1991 | 5.4 | 2.8 | 3.4 | 29.9 |
| 1991 | Jan 1992 | 3.7 | 2.9 | 3.0 | 31.8 |
| 1992 | Jan 1993 | 3.0 | 2.5 | 3.1 | 36.6 |
| 1993 | Jan 1994 | 2.6 | 2.7 | 2.7 | 41.1 |
| 1994 | Jan 1995 | 2.8 | 2.5 | 2.8 | 46.1 |
| 1995 | Jan 1996 | 2.6 | 3.3 | 3.4 | 42.5 |
| 1996 | Jan 1997 | 2.9 | 1.5 | 1.8 | 43.8 |
| 1997 | Jan 1998 | 2.1 | 1.6 | 1.9 | 43.8 |
| 1998 | Jan 1999 | 1.3 | 2.7 | 2.8 | 45.5 |
| 1999 | Jan 2000 | 2.5 | 3.4 | 3.6 | 45.5 |
| 2000 | Jan 2001 | 3.5 | 1.3 | 1.9 | 50.0 |
| 2001 | Jan 2002 | 2.6 | 2.4 | 2.6 | 54.0 |
| 2002 | Jan 2003 | 1.4 | 1.6 | 2.1 | 58.7 |
| 2003 | Jan 2004 | 2.1 | 3.4 | 3.4 | 66.6 |
| 2004 | Jan 2005 | 2.7 | 3.5 | 3.6 | 78.2 |
| 2005 | Jan 2006 | 4.1 | 2.4 | 2.7 | 88.5 |
| 2006 | Jan 2007 | 3.3 | 4.3 | 4.0 | 93.5 |
| 2007 | Jan 2008 | 2.3 | -0.5 | 0.5 | 96.4 |
| 2008 | Jan 2009 | 5.8 | 3.4 | 2.2 | 96.4 |
| 2009 | Jan 2010 | 0.0 | 1.7 | 1.4 | 110.5 |
| 2010 | Jan 2011 | 0.0 | 3.2 | 2.8 | 115.4 |
| 2011 | Jan 2012 | 3.6 | 1.7 | 1.8 | 99.9 |
| 2012 | Jan 2013 | 1.7 | 1.5 | 1.6 | 104.9 |
| 2013 | Jan 2014 | 1.5 | 0.3 | 1.3 | 104.9 |
| 2014 | Jan 2015 | 1.7 | 0.4 | 1.0 | 104.9 |
| 2015 | Jan 2016 | 0.0 | 2.0 | 2.3 | 121.8 |
| 2016 | Jan 2017 | 0.3 | 2.2 | 2.2 | 134.0 |
| 2017 | Jan 2018 | 2.0 | 1.8 | 2.0 | 134.0 |
| 2018 | Jan 2019 | 2.8 | 2.3 | 2.4 | 135.5 |
| 2019 | Jan 2020 | 1.6 | 1.4 | 1.4 | 144.6 |
| 2020 | Jan 2021 | 1.3 | 7.8 | 6.4 | 148.5 |
| 2021 | Jan 2022 | 5.9 | 6.3 | 6.7 | 170.1 |
| 2022 | Jan 2023 | 8.7 | 3.3 | 3.7 | 164.9 |
| 2023 | Jan 2024 | 3.2 | 2.8 | 3.1 | 174.7 |
| 2024 | Jan 2025 | 2.5 | 2.6 | 2.9 | 185.0 |
| 2025 | Jan 2026 | 2.8 | 3.7 | 3.6 | 202.9 |
| 2026 | Jan 2027 | 3.6 |  |  | 209.4 |

### Definitions
- COLA: the automatic percentage raise in Social Security and SSI benefits, set from CPI-W third-quarter averages.
- CPI-W: consumer price index for urban wage earners and clerical workers (not seasonally adjusted), the index the law uses.
- R-CPI-E: BLS research index weighted to households with a reference person or spouse 62 or older; BLS calls conclusions from it tentative (small sample, same prices as the CPI).
- Year paid: the calendar year the raised checks arrive.
- Re-scan: with these definitions every COLA in the SSA table (1975-2026) was used; nothing was left out. Year-paid comparisons start with the December 1983 raise because R-CPI-E starts December 1982 and the 1975-1982 June raises followed a different quarter rule.

## Tests
- Base month: starting in December 1989 instead of December 1982 gives the same order: with the 2027 raise the check is x2.666, CPI-W x2.640, R-CPI-E x2.799 (check about 1% above CPI-W, about 4.8% behind R-CPI-E).
- CPI-U instead of CPI-W: the check trails CPI-U by about 1.7% after the 2027 raise; the gap is mainly the seniors' index.
- Hold-harmless: by law most people's Part B premium can't rise by more dollars than their COLA, so in zero-COLA years (2010, 2011, 2016 paid) most enrollees paid less than the standard premium; the share figure uses the standard premium, an upper bound for those years.

## Limits
- R-CPI-E is experimental and uses the same prices as the CPI (no senior discounts, same outlets).
- A real check also changes with Part D, Medigap and income-related Part B surcharges (about 9% of enrollees in 2027, per CMS), not counted.
- October 2025 CPI was not published (lapse in appropriations); monthly series skip it.

## Sources
- SSA, Cost-of-Living Adjustments (colaseries), Internet Archive copy 2026-12-13
- BLS CPI-W (CWUR0000SA0) via FRED and BLS; CPI-U (CPIAUCNS) via FRED
- BLS R-CPI-E data (r-cpi-e-data.xlsx), https://www.bls.gov/cpi/research-series/r-cpi-e-home.htm
- 2026 Medicare Trustees Report, Table III.C2, https://www.cms.gov/oact/tr/2026
- CMS 2027 Part B premium notice, https://public-inspection.federalregister.gov/2026-23601.pdf

## 2027 in dollars (added 2026-12-20)
- SSA estimate as reported (CPA Practice Advisor, Oct. 14, 2026): average retired worker benefit $2,095 → $2,170 (+$75/month).
- Part B standard premium $202.90 → $209.40 (+$6.50; Federal Register 2026-23601). Raise left after the premium for a typical enrollee: $68.50.
- The 8.0% R-CPI-E gap since Dec 1982 (unrounded 7.96%) applied to $2,170 ≈ $174 a month. Illustration only: the average 2027 check is not a 1982 benefit carried forward.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## cola-check-vs-prices

Data: [cola-check-vs-prices.csv](cola-check-vs-prices.csv) · settings: [cola-check-vs-prices.json](cola-check-vs-prices.json)

![cola-check-vs-prices](cola-check-vs-prices.svg)

```
./engine/target/release/mkviz-engine figure lagsteps /tmp/claude-1000/s/271762901062/cpiw.csv --csv-out data/content/figures/cola-check-vs-prices.csv --from 2020-01 --names 'Prices|Check' --steps '2021-01=1.3;2022-01=5.9;2023-01=8.7;2024-01=3.2;2025-01=2.5;2026-01=2.8' --title 'Social Security check vs. prices for wage earners (CPI-W), January 2020 = 100' --out cola-check-vs-prices.svg
```

## cola-vs-prices-by-year

Data: [cola-vs-prices-by-year.csv](cola-vs-prices-by-year.csv) · settings: [cola-vs-prices-by-year.json](cola-vs-prices-by-year.json)

![cola-vs-prices-by-year](cola-vs-prices-by-year.svg)

```
./engine/target/release/mkviz-engine figure rowdots /tmp/claude-1000/s/271762901062/cpiw.csv --csv-out data/content/figures/cola-vs-prices-by-year.csv --marks 'COLA,Prices that year' --rows '1984:0.035,0.036;1985:0.035,0.036;1986:0.031,0.006;1987:0.013,0.045;1988:0.042,0.044;1989:0.040,0.045;1990:0.047,0.061;1991:0.054,0.028;1992:0.037,0.029;1993:0.030,0.025;1994:0.026,0.027;1995:0.028,0.025;1996:0.026,0.033;1997:0.029,0.015;1998:0.021,0.016;1999:0.013,0.027;2000:0.025,0.034;2001:0.035,0.013;2002:0.026,0.024;2003:0.014,0.016;2004:0.021,0.034;2005:0.027,0.035;2006:0.041,0.024;2007:0.033,0.043;2008:0.023,-0.005;2009:0.058,0.034;2010:0.000,0.017;2011:0.000,0.032;2012:0.036,0.017;2013:0.017,0.015;2014:0.015,0.003;2015:0.017,0.004;2016:0.000,0.020;2017:0.003,0.022;2018:0.020,0.018;2019:0.028,0.023;2020:0.016,0.014;2021:0.013,0.078;2022:0.059,0.063;2023:0.087,0.033;2024:0.032,0.028;2025:0.025,0.026;2026:0.028,0.037' --title 'Each COLA vs. CPI-W in the year it was paid, 1984-2026' --out cola-vs-prices-by-year.svg
```

## cola-check-vs-senior-prices

Data: [cola-check-vs-senior-prices.csv](cola-check-vs-senior-prices.csv) · settings: [cola-check-vs-senior-prices.json](cola-check-vs-senior-prices.json)

![cola-check-vs-senior-prices](cola-check-vs-senior-prices.svg)

```
./engine/target/release/mkviz-engine figure lagsteps data/series/bls_RCPIE.csv --csv-out data/content/figures/cola-check-vs-senior-prices.csv --from 1983-01 --names 'Prices, 62+|Check' --steps '1984-01=3.5;1985-01=3.5;1986-01=3.1;1987-01=1.3;1988-01=4.2;1989-01=4.0;1990-01=4.7;1991-01=5.4;1992-01=3.7;1993-01=3.0;1994-01=2.6;1995-01=2.8;1996-01=2.6;1997-01=2.9;1998-01=2.1;1999-01=1.3;2000-01=2.5;2001-01=3.5;2002-01=2.6;2003-01=1.4;2004-01=2.1;2005-01=2.7;2006-01=4.1;2007-01=3.3;2008-01=2.3;2009-01=5.8;2010-01=0.0;2011-01=0.0;2012-01=3.6;2013-01=1.7;2014-01=1.5;2015-01=1.7;2016-01=0.0;2017-01=0.3;2018-01=2.0;2019-01=2.8;2020-01=1.6;2021-01=1.3;2022-01=5.9;2023-01=8.7;2024-01=3.2;2025-01=2.5;2026-01=2.8' --title 'Social Security check vs. prices for Americans 62 and older (R-CPI-E), January 1983 = 100' --out cola-check-vs-senior-prices.svg
```
