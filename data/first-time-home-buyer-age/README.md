# [First-Time Home Buyer Age: 40 in One Count, 34 in Another](https://mkviz.com/first-time-home-buyer-age/)

## Research note

**Question.** First-time buyers are a record-low share of buyers and a record-high age. Is that because the down payment got harder to save, or because the monthly payment did? And what does a first-time buyer's income buy at today's rate?

**Short answer.** Saving 10% of median household income, a 9% down payment on the median new home takes about four years now, the same as in 2010 (4.1) and close to the median quarter since 1984 (four). The monthly payment is what changed: at 9% down it took 26% of median income on average in 2010 and 33% in the week of Nov. 25, 2026. Over the same years NAR's first-time share fell from 50% to 22% and the median first-time buyer went from about 30 to 40. At 7.21% and 9% down, a household earning $70,000 reaches 30% of income on principal and interest at about $283,000.

### Definitions
- Years of saving: 9% of the median new-home price divided by 10% of median household income (engine `--per` with `--scale 0.9`). A yardstick of how many years of a steady savings rate the down payment represents, not anyone's actual saving.
- Payment share: monthly principal and interest on the rest of the price at the week's Freddie Mac 30-year rate, divided by one-twelfth of median household income (same method as the home affordability index page, here at 9% down).
- First-time share and age: NAR Profile of Home Buyers and Sellers, a yearly survey of buyers from July to June; NAR's own long series starts in 1981. Values are as NAR reported them.
- First-time buyer age, four counts (added Dec. 5, 2026): NAR's survey (mail/text/email to 228,250 recent buyers, 7,125 responses, 3.1% adjusted response; cash buyers included, their median 54) gives 40; Redfin, from the Census CPS March supplement, counts people who moved 'to own a home rather than rent' and gives 35 for 2025; the New York Fed Consumer Credit Panel (5% sample of credit reports; a first-time buyer is a borrower with no earlier mortgage; cash buyers excluded), compiled by AEI, gives 34 for 2025, 33 for 2024, 2019 and 2007, and 35 for 2000. The page reports all four and reads the age question with the credit-record series, the only one with a stable definition back to 2000; the share and Census ownership rate carry the 'fewer buyers' finding.
- Most-you-can-pay price: the highest price at which principal and interest equal 30% of gross income, at 9% down (engine `payment --incomes`, added Dec. 3, 2026). Lenders judge total debt, and taxes and insurance come out of the same budget.
- Re-scan: all quarters from 1984 to Q3 2026 measured for years of saving; NAR years used are those with a published share and age in NAR's releases (2023-2026) plus NAR's stated 2010 values; years without a confirmed figure are left out rather than read off a chart.

### Data
- Census median sales price of new houses sold (FRED MSPUS), through Q3 2026.
- Census median household income (FRED MEHOINUSA646N), through 2025.
- Freddie Mac 30-year fixed (FRED MORTGAGE30US), through Nov. 25, 2026.
- NAR Profile of Home Buyers and Sellers, 2023-2026 releases and 2026 takeaways.
- NAHB (property tax, 2024) and Insurify (insurance, mid-2026) national averages.

### Method

```
./engine/target/release/mkviz-engine position data/macro/fred_MSPUS.csv --per data/macro/fred_MEHOINUSA646N.csv --scale 0.9 --from 1984-01-01
./engine/target/release/mkviz-engine figure tracker data/macro/fred_MSPUS.csv --per data/macro/fred_MEHOINUSA646N.csv --scale 0.9 --from 1984-01-01 --years 1995,2010,2022 --suffix " yrs" --out first-time-saving-years.svg
./engine/target/release/mkviz-engine yearly data/macro/fred_MSPUS.csv --afford data/macro/fred_MORTGAGE30US.csv,data/macro/fred_MEHOINUSA646N.csv --down 0.09 --on-rate
./engine/target/release/mkviz-engine payment --incomes 50000,70000,100000,150000 --rates 7.21,6.21 --share 0.3 --down 0.09 [--other 607]
```

### Results

| Year (NAR survey) | First-time share | Median first-time age | Payment share at 9% down |
|---|---|---|---|
| 2010 | 50% | 30 | 26% |
| 2023 | 32% | 35 | 38% |
| 2024 | 24% | 38 | |
| 2025 | 21% | 40 | |
| 2026 | 22% | 40 | 33% |

| Income | Most you can pay at 7.21% |
|---|---|
| $50,000 | $202,000 |
| $70,000 | $283,000 (after average tax and insurance $185,000; at 6.21% $314,000) |
| $100,000 | $404,000 |
| $150,000 | $606,000 |

### Limits
- NAR survey years run July to June and the payment share uses calendar years; the pairing is loose.
- New-home median price; existing homes, which most first-time buyers buy, had a higher median in 2026.
- Median household income is for all households, not for renters or first-time buyers, whose incomes are lower.
- A flat national tax and insurance figure in the $70,000 example; both vary by place and price.

### Cite as
MKViz, "First-time buyers: down payment saving years, payment share and price by income, 1984-2026," research note, Dec. 3, 2026.

## Update, Dec. 5: what the Census count says about young homeownership

**Question.** NAR's survey of recent buyers puts the median first-time buyer at 40, a record. Does an independent count of who owns a home show the same squeeze, and does it line up with the monthly payment?

**Data.** US Census Bureau, Housing Vacancies and Homeownership survey, Table 19: homeownership rate by age of householder, quarterly, Q1 1994 to Q3 2026 (`data/macro/census_hvs_own_u35.csv`, `data/macro/census_hvs_own_35_44.csv`). Payment share at 9% down on the median new home from the engine (`mkviz-engine yearly data/macro/fred_MSPUS.csv --afford data/macro/fred_MORTGAGE30US.csv,data/macro/fred_MEHOINUSA646N.csv --down 0.09 --on-rate`), calendar-year means.

**Results.**

| | Under 35 | 35 to 44 | Payment share (year mean) |
|---|---|---|---|
| 2004 (peak, under 35) | 44% (highest quarter) | about 69% | about 32% |
| 2016 (low, under 35) | 34% (Q2, lowest quarter) | about 59% | 26% |
| 2022 | 39% (year average) | about 62% | about 36% |
| Q3 2026 | 37% | about 60% | about 32% (2026 to date) |

- Over 1994-2025, the yearly under-35 rate and the yearly payment share are only loosely related (correlation about 0.37, positive: both were high in the mid-2000s boom), and the payment share does not predict the next two years' change in the under-35 rate (correlation about -0.16). The payment explains the 2022-26 slide, not the 2006-16 one.
- The 2006-16 fall came with cheap payments, after the foreclosure wave, while mortgage credit was far tighter than in the early 2000s by the Urban Institute's Housing Credit Availability Index.

**Limits.** The Census rate counts owners of all ages of home purchase, not first-time buyers, and household formation shifts it (young adults living with parents don't head a household). The 2020 jump is partly a survey artifact: pandemic-era collection changes; we don't read 2020 Q2-Q4 as a real surge. NAR's age comes from a mail survey of recent buyers with a low response rate; the two measures are set side by side, not combined.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## first-time-saving-years

Data: [first-time-saving-years.csv](first-time-saving-years.csv) · settings: [first-time-saving-years.json](first-time-saving-years.json)

![first-time-saving-years](first-time-saving-years.svg)

```
./engine/target/release/mkviz-engine figure tracker data/series/fred_MSPUS.csv --from 1984-01-01 --now 'Q3 2026' --per data/series/fred_MEHOINUSA646N.csv --scale 0.9 --suffix ' yrs' --title 'Years of saving 10% of income for a 9% down payment, since 1984' --years 1995,2010,2022 --out first-time-saving-years.svg
```

## first-time-2010-vs-now

Data: [first-time-2010-vs-now.csv](first-time-2010-vs-now.csv) · settings: [first-time-2010-vs-now.json](first-time-2010-vs-now.json)

![first-time-2010-vs-now](first-time-2010-vs-now.svg)

```
./engine/target/release/mkviz-engine figure arrows - --names 'Lower now,Higher now' --rows 'Mortgage rate:0.0469,0.0721;Down payment (flat):0.4067,0.4047;Monthly payment:0.2557,0.3337' --title '2010 vs now, typical first-time buyer, 9% down' --out first-time-2010-vs-now.svg
```

## first-time-under35

Data: [first-time-under35.csv](first-time-under35.csv) · settings: [first-time-under35.json](first-time-under35.json)

![first-time-under35](first-time-under35.svg)

```
./engine/target/release/mkviz-engine figure tracker ../../macro/census_hvs_own_u35.csv --mid 0.8 --now Now --suffix '%' --title 'Homeownership rate, households headed by someone under 35, 1994-2026' --years 2004,low:2016 --out first-time-under35.svg
```
