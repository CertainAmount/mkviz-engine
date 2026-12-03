# [Home Affordability Index by Year and State, 1984 to 2026](https://mkviz.com/home-affordability-index/)

## Research note

**Question.** How much of a typical household's income does the mortgage payment on a typical home take now, how does that compare with every week since 1984 and with each year, and which states are hardest and easiest by the same measure?

**Short answer.** In the week of Nov. 25, 2026, principal and interest on the median new home ($393,300, 20% down, 30-year fixed at 7.21%) came to $2,138 a month, 29% of median household income. That is higher than in 68% of weeks since 1984 and 82% of weeks since 2000, below the October 2022 high of 38% and far below the 1984 high of 43%. By state, using each state's median listing price and median income, 28 of 50 states are at or above 30% now, against two in October 2019.

### Definitions
- Payment share (the index): monthly principal and interest on a 30-year fixed loan for 80% of the price, divided by one-twelfth of median household income. Lower is more affordable. Taxes, insurance and mortgage insurance are left out.
- National price: median sales price of new houses sold (Census, quarterly; FRED MSPUS). It is published about a month after each quarter ends and carried forward until the next quarter's figure.
- Rate: Freddie Mac's weekly 30-year fixed average (FRED MORTGAGE30US). The index is measured every survey week (engine `--on-rate`, added Dec. 3, 2026): the rate of that week, the latest quarterly price and the latest annual income published by then.
- Income: Census median household income (FRED MEHOINUSA646N, states MEHOINUS<ST>A646N), annual; 2025 is carried into 2026.
- State price: Realtor.com median listing price (FRED MEDLISPRI<ST>), monthly since July 2016. Asking prices of homes on the market, not sale prices; the District of Columbia has no series and is left out.
- Other measures of the same thing:
  - NAR Housing Affordability Index: existing-home median price, 20% down, payment at 25% of median family income; 100 means a median-income family just qualifies, higher is more affordable. It inverts our scale and uses family, not household, income.
  - Atlanta Fed Home Ownership Affordability Monitor: existing-home price, 10% down, and adds property tax, insurance and mortgage insurance, so its share runs well above ours (reported in the low 40s in 2026).
  - We chose the bare payment at 20% down because the three official inputs go back to 1984 without gaps, so every week is measured the same way. The national new-home median and the national listing median give close readings now (29% and 31%).
- Re-scan: every survey week from Jan. 6, 1984 to Nov. 25, 2026 (2,239 weeks) was measured; none dropped. All 50 states with a listing series were measured at Oct. 2026 and Oct. 2019; none dropped.

### Data
- Census median sales price of new houses sold, MSPUS, through Q3 2026.
- Freddie Mac PMMS 30-year fixed, MORTGAGE30US, through Nov. 25, 2026.
- Census median household income, MEHOINUSA646N and state series, through 2025.
- Realtor.com median listing price by state, MEDLISPRI<ST>, through Oct. 2026.

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_MSPUS.csv --afford data/macro/fred_MORTGAGE30US.csv,data/macro/fred_MEHOINUSA646N.csv --down 0.2 --on-rate [--from 2000-01-01]
./engine/target/release/mkviz-engine yearly data/macro/fred_MSPUS.csv --afford data/macro/fred_MORTGAGE30US.csv,data/macro/fred_MEHOINUSA646N.csv --down 0.2 --on-rate
./engine/target/release/mkviz-engine position data/macro/fred_MEDLISPRI<ST>.csv --afford data/macro/fred_MORTGAGE30US.csv,data/macro/fred_MEHOINUS<ST>A646N.csv --down 0.2 --on-rate [--to 2019-10-31]
./engine/target/release/mkviz-engine figure tracker data/macro/fred_MSPUS.csv --afford … --on-rate --scale 100 --suffix % --from 1984-01-01 --years 1984,low:2020,2022 --out home-affordability-index.svg
./engine/target/release/mkviz-engine figure tiles - --rows "<ST:share;…>" --breaks 0.25,0.3,0.35,0.4 --unit share --out home-affordability-states.svg
```
(`--on-rate`, `--scale`, yearly with `--afford` and the `tiles` frame were added on Dec. 3, 2026.)

### Results

| Measure | Value |
|---|---|
| Payment share now (week of Nov. 25, 2026) | +29.3% |
| Weeks since 1984 at or below now | 68% |
| Weeks since 2000 at or below now | 82% |
| Median since 1984 / since 2000 | +27.3% / +25.3% |
| Highest (July 1984) | +43.0% |
| Highest since 2000 (Oct. 2022) | +38.2% |
| Lowest (Sept. 2020) | +19.2% |

States at or above 30%: 28 now, two (Hawaii and California) in October 2019. Largest rises since October 2019: Wyoming, Montana, Idaho (about 20 points each); smallest: Colorado, Nebraska, Illinois, Texas (6 to 8 points).

### Limits
- New-home median price; most buyers buy existing homes, and new-home prices shift with the size and location of what builders sell.
- State figures use asking prices and one-year Census survey incomes, which are noisy for small states.
- Medians for all households, not buyers; no taxes or insurance, which vary several-fold by state.

### Cite as
MKViz, "Home affordability index: the mortgage payment as a share of income, weekly since 1984 and by state," research note, Dec. 3, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## home-affordability-index

Data: [home-affordability-index.csv](home-affordability-index.csv) · settings: [home-affordability-index.json](home-affordability-index.json)

![home-affordability-index](home-affordability-index.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_MSPUS.csv --afford data/series/fred_MORTGAGE30US.csv,data/series/fred_MEHOINUSA646N.csv --down 0.2 --from 1984-01-01 --now 'Nov. 25' --on-rate --scale 100 --suffix '%' --title 'Mortgage payment as a share of income, since 1984' --years 1984,low:2020,2022 --out home-affordability-index.svg
```

## home-affordability-states

Data: [home-affordability-states.csv](home-affordability-states.csv) · settings: [home-affordability-states.json](home-affordability-states.json)

![home-affordability-states](home-affordability-states.svg)

```
./engine/target/release/mkviz-engine figure tiles - --breaks 0.25,0.3,0.35,0.4 --rows 'AL:0.3098;AK:0.2768;AZ:0.3465;AR:0.3019;CA:0.4653;CO:0.35;CT:0.3281;DE:0.3137;FL:0.3431;GA:0.3075;HI:0.4456;ID:0.4381;IL:0.2237;IN:0.2525;IA:0.225;KS:0.225;KY:0.2653;LA:0.2892;ME:0.3078;MD:0.2383;MA:0.3853;MI:0.2547;MN:0.257;MS:0.327;MO:0.231;MT:0.4661;NE:0.214;NV:0.3515;NH:0.3316;NJ:0.322;NM:0.3849;NY:0.4616;NC:0.325;ND:0.2799;OH:0.2164;OK:0.2552;OR:0.3868;PA:0.2316;RI:0.3837;SC:0.2845;SD:0.2915;TN:0.3684;TX:0.2684;UT:0.3645;VT:0.3412;VA:0.2935;WA:0.3649;WV:0.2746;WI:0.2853;WY:0.3904;' --title 'Payment on the median listing as a share of income, by state' --unit share --out home-affordability-states.svg
```
