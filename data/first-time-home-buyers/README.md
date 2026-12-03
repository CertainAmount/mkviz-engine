# [First-Time Home Buyers Are 40 Now. The Down Payment Isn't Why](https://mkviz.com/first-time-home-buyers/)

## Research note

**Question.** First-time buyers are a record-low share of buyers and a record-high age. Is that because the down payment got harder to save, or because the monthly payment did? And what does a first-time buyer's income buy at today's rate?

**Short answer.** Saving 10% of median household income, a 9% down payment on the median new home takes about four years now, the same as in 2010 (4.1) and close to the median quarter since 1984 (four). The monthly payment is what changed: at 9% down it took 26% of median income on average in 2010 and 33% in the week of Nov. 25, 2026. Over the same years NAR's first-time share fell from 50% to 22% and the median first-time buyer went from about 30 to 40. At 7.21% and 9% down, a household earning $70,000 reaches 30% of income on principal and interest at about $283,000.

### Definitions
- Years of saving: 9% of the median new-home price divided by 10% of median household income (engine `--per` with `--scale 0.9`). A yardstick of how many years of a steady savings rate the down payment represents, not anyone's actual saving.
- Payment share: monthly principal and interest on the rest of the price at the week's Freddie Mac 30-year rate, divided by one-twelfth of median household income (same method as the home affordability index page, here at 9% down).
- First-time share and age: NAR Profile of Home Buyers and Sellers, a yearly survey of buyers from July to June; NAR's own long series starts in 1981. Values are as NAR reported them.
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
./engine/target/release/mkviz-engine figure arrows - --names 'Lower now,Higher now' --rows 'Mortgage rate:0.0469,0.0721;Down payment:0.4067,0.4047;Monthly payment:0.2557,0.3337' --title '2010 vs now, typical first-time buyer, 9% down' --out first-time-2010-vs-now.svg
```
