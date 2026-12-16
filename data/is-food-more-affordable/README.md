# [Is Food Cheaper Than It Used to Be? Yes, Except at $7.25](https://mkviz.com/is-food-more-affordable/)

# Is food cheaper than it used to be? Minutes of work at three wages

Research note for https://mkviz.com/is-food-more-affordable/ (first published Dec. 17, 2026).

## Question
Is food cheaper than it used to be, and for whom? The common answer (Cato, HumanProgress) measures food in hours of work at the average wage. This note measures the same prices at the median, the bottom tenth of full-time pay and the federal minimum wage, and adds where food spending went.

## Data
- BLS average prices, US city average, via FRED: eggs (APU0000708111), ground beef (APU0000703112, from 1984), coffee (APU0000717311, gaps 2008-09 and 2018-19), whole milk (APU0000709112, from July 1995), white bread (APU0000702111), whole chicken (APU0000706111), sugar (APU0000715211), bananas (APU0000711211). All lack October 2025 (federal shutdown).
- Pay: federal minimum hourly wage (FEDMINNFRWG); usual weekly earnings of full-time wage and salary workers, median (LES1252881500Q, from 1979) and first decile (LEU0252911200Q, from 2000), quarterly, CPS; average hourly earnings of production and nonsupervisory employees (AHETPI).
- Prices: CPI food at home (CUUR0000SAF11), CPI all items (CPIAUCSL).
- Food spending: USDA ERS Food Expenditure Series, nominal spending with taxes and tips (current series 1997-2025; previously published series to 2014, used for 1960-1996); disposable personal income (DSPI, BEA).

## Method
- Minutes of work = price / hourly pay x 60. Weekly pay / 40 hours for the CPS series; each quarterly value fills its three months.
- Five-staple basket = eggs + bread + chicken + sugar + bananas (the five with monthly prices from 1980 without long gaps); a month counts only if all five have prices.
- Years are averages of their months; 'now' = July to September 2026 (latest CPS quarter).
- Engine: `figure worklines fred_FEDMINNFRWG.csv --name "Federal minimum" --wages "Bottom tenth=fred_LEU0252911200Q.csv|weekly;Median=fred_LES1252881500Q.csv|weekly" --items "Eggs=…;Bread=…;Chicken=…;Sugar=…;Bananas=…" --from 1980-01 --steps 1 --band "2009-07|frozen at $7.25"` (new frame, 2026-12-17). Item minutes at the average wage: `figure worktime fred_AHETPI.csv --items … --at 1980,2010,2026-11`.
- Food shares: nominal spending / annual average DSPI.

## Results
| Five staples, minutes of work | 1980 | 2000 | 2019 | Jul-Sep 2026 |
|---|---|---|---|---|
| Median full-time | 26.0 | 16.0 | 14.0 | 15.1 |
| Bottom tenth full-time | - | 32.8 | 28.2 | 29.4 |
| Federal minimum | 54.8 | 44.7 | 44.3 | 64.3 |
| Average production wage | 24.8 | 16.4 | 13.7 | 14.5 (2026 avg) |

Peak at the federal minimum: 97.7 minutes in March 2025 (egg spike).

Without eggs (four staples): average wage 17.4 (1980) to 10.2 (2026); federal minimum 38.5 to 45.8; bottom tenth 25.0 (2000) to 21.0. The direction doesn't depend on eggs.

Items 2000 vs Jul-Sep 2026 (minutes): bottom tenth cheaper for milk, bread, chicken, bananas; dearer for eggs (7.8 to 8.5), beef (13.4 to 26.0), coffee (29.5 to 35.3), sugar (3.6 to 3.9). Federal minimum dearer for all but bananas.

Multiples since 1980: food at home x3.66, average production wage x4.80, federal minimum x2.34. Minimum as a share of the average production wage: 45.3% (1980), 22.1% (now). $7.25 in July 2009 dollars: $4.62.

Food spending share of disposable income: at home 14.6% (1960), 9.3% (1980), 7.5% (1990), 6.1% (1997, current series; 6.5% in the old series), 4.8% (2025); away from home 5.2%, 5.9%, 5.7%, 5.5%, 6.2%. Away exceeded at-home every year from 2004 (current series), including 2020-21.

Base-year check (design review): 2010 sits just after the 2009 raise, the low of the sawtooth, so it is not used as a base on the page; 2000 is the first year of the bottom-tenth data.

### Definitions
- Minutes of work: price / hourly pay x 60, both in the same month's dollars, before tax.
- Bottom tenth: first decile of usual weekly earnings of full-time wage and salary workers (CPS).
- Federal minimum: the federal floor under the Fair Labor Standards Act; 30 states and DC set higher minimums (DOL).
- Re-scan: quarterly when the CPS weekly earnings come out (next: Q4 2026 in January 2027) and after any federal minimum change; check that the item price series still exist.

## Limits
Pay before tax and before transfers (SNAP, EITC); 40-hour week assumed for weekly pay; fixed items ignore switching and quality; city averages hide regional spreads; two USDA series with a 0.4-point break in 1997.

## Sources
BLS average prices and CPI, BLS CPS weekly earnings, federal minimum wage (all via FRED); USDA ERS Food Expenditure Series; BEA disposable income; BLS Characteristics of minimum wage workers 2024; DOL consolidated minimum wage table.

Cite as: MKViz, "Is Food Cheaper Than It Used to Be?", research note, Dec. 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## food-minutes-lines

Data: [food-minutes-lines.csv](food-minutes-lines.csv) · settings: [food-minutes-lines.json](food-minutes-lines.json)

![food-minutes-lines](food-minutes-lines.svg)

```
./engine/target/release/mkviz-engine figure worklines data/series/fred_FEDMINNFRWG.csv --band '2009-07|frozen at $7.25' --from 1980-01 --items 'Eggs=data/series/fred_APU0000708111.csv;Bread=data/series/fred_APU0000702111.csv;Chicken=data/series/fred_APU0000706111.csv;Sugar=data/series/fred_APU0000715211.csv;Bananas=data/series/fred_APU0000711211.csv' --name 'Federal minimum' --steps 1 --title 'Minutes of work to buy five staples' --wages 'Bottom tenth=data/series/fred_LEU0252911200Q.csv|weekly;Median=data/series/fred_LES1252881500Q.csv|weekly' --out food-minutes-lines.svg
```
