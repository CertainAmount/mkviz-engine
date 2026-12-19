# [Will the Fed Raise Rates in December? After a Hold, Second Hikes Came Late](https://mkviz.com/how-long-fed-pauses/)

## Research note

**Question.** After the Fed's first rate hike in a new tightening run, how long did it wait for the second one, and what do the past runs say about a second hike on Dec. 9, 2026, after the Sept. 16 hike and the October hold?

**Short answer.** Since 1994, when the Fed began announcing its decisions, it started six hiking runs before this one. In four the second hike came at the very next meeting, 41 to 55 days after the first. In the other two (1997 and 2015) the Fed held at the next meeting, as it did on Oct. 28, 2026; the 2015 second hike came 364 days later and the 1997 run never got one. On Dec. 2, 2026 the wait stood at 77 days; a hike on Dec. 9 would make it 84, the pace of the slow 2016-18 run rather than the every-meeting pace of 1994, 2004 or 2022.

### Definitions
- Hike: an increase in the Fed's target, DFEDTAR (single target, to Dec. 15, 2008) spliced with DFEDTARU (top of the range, after). Dates are FRED's effective dates, usually the day after the announcement; day counts between two hikes are the same either way.
- Hiking run (cycle): consecutive target changes in the same direction (engine `cycles`). A cut starts a new run.
- Second hike gap: days from the first hike of a run to its second (engine `cycles` field `second_days`, added Dec. 2, 2026).
- Back-to-back gap: days between any two consecutive hikes inside a run since 1994.
- Other definitions: counting in meetings rather than days gives the same split (the four quick runs hiked at the next meeting; 1997 and 2015 held). Starting in 1988 adds one more quick run (40 days); we start in 1994 because earlier targets were changed between meetings without announcements.
- Re-scan: all target changes from Feb. 4, 1994 to Nov. 27, 2026 were used. Seven hiking runs start in that span (1994, 1997, 1999, 2004, 2015, 2022, 2026); none dropped.

### Data
- Federal Reserve via FRED: DFEDTAR (1982-2008) and DFEDTARU (2008-) to Nov. 27, 2026.
- FOMC statement Oct. 28, 2026 (vote 10-2): https://www.federalreserve.gov/newsevents/pressreleases/monetary20261028a.htm
- FOMC calendar: https://www.federalreserve.gov/monetarypolicy/fomccalendars.htm
- FOMC statement Jan. 27, 2016 (the hold after the December 2015 hike): https://www.federalreserve.gov/newsevents/pressreleases/monetary20160127a.htm
- Futures odds, as reported: CME FedWatch about 77% after Oct. 28 (Norada, Oct. 29, 2026); about 95% on Nov. 18 (24/7 Wall St.).

### Method

```
./engine/target/release/mkviz-engine cycles data/macro/fred_DFEDTAR.csv,data/macro/fred_DFEDTARU.csv
./engine/target/release/mkviz-engine figure moves data/macro/fred_DFEDTARU.csv --splice data/macro/fred_DFEDTAR.csv --from 1994 --next "2026-12-09|Dec. 9?" --out fed-second-hike.svg
```
(`second_days` on `cycles` and the `moves` figure frame were added to the engine on Dec. 2, 2026.) Back-to-back gaps: consecutive positive changes in the spliced target since 1994.

### Results

| Run | First hike | Second hike | Days | Hikes in the run |
|---|---|---|---|---|
| 1994 | Feb. 4, 1994 | Mar. 22, 1994 | 46 | 7 |
| 1997 | Mar. 25, 1997 | none (held, then cut in 1998) | — | 1 |
| 1999 | June 30, 1999 | Aug. 24, 1999 | 55 | 6 |
| 2004 | June 30, 2004 | Aug. 10, 2004 | 41 | 17 |
| 2015 | Dec. 16, 2015 | Dec. 14, 2016 | 364 | 9 |
| 2022 | Mar. 17, 2022 | May 5, 2022 | 49 | 11 |
| 2026 | Sept. 17, 2026 | Dec. 9? | 84 if so | 1 so far |

| Measure | Value |
|---|---|
| Back-to-back hike gaps since 1994 | 45 |
| Median gap | 49 days |
| Within 60 days (next meeting) | 31 |
| 84 days or longer | 12; eight of them in the 2015-18 run, two in 1994, one each in 1999 and 2023 |

### Past tests
- The two runs that held at the meeting after the first hike both had an outside shock in view: global market turmoil in early 2016 (the January 2016 statement said the Fed was "closely monitoring global economic and financial developments") and, in 1997, the Asian financial crisis that began that July. In 2026 inflation was 3.7% in September and two of twelve voters dissented in favor of a hike in October, so the setting differs.

### Limits
- Six runs is a small sample; the split (four quick, two slow) says what happened, not a probability.
- Futures odds are from news reports, not our own reading of futures prices.

### Cite as
MKViz, "How long the Fed waited for a second hike, 1994-2026," research note, Dec. 2, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## fed-second-hike

Data: [fed-second-hike.csv](fed-second-hike.csv) · settings: [fed-second-hike.json](fed-second-hike.json)

![fed-second-hike](fed-second-hike.svg)

```
./engine/target/release/mkviz-engine figure moves data/series/fred_DFEDTARU.csv --csv-out /tmp/claude-1000/s/271762901062/moves.csv --from 1994 --splice data/series/fred_DFEDTAR.csv --title 'Fed rate hikes: days from the first hike to each one' --out fed-second-hike.svg
```

## fed-hike-passthrough

Data: [fed-hike-passthrough.csv](fed-hike-passthrough.csv) · settings: [fed-hike-passthrough.json](fed-hike-passthrough.json)

![fed-hike-passthrough](fed-hike-passthrough.svg)

```
./engine/target/release/mkviz-engine figure hbars - --highlight 'Fed'\''s rate' --rows 'Credit card:7.2;Fed'\''s rate:5.25;New-car loan:3.88;12-month CD:1.74;Savings account:0.41' --title 'How far each rate rose in the 2022-23 hikes (points)' --unit ' pt' --out fed-hike-passthrough.svg
```
