# Methods

All inputs are files with a date column and a value column. Dates are compared as calendar days; monthly comparisons match the same calendar month (a missing month never shifts the comparison).

## Calculations

| Command | What it does |
|---|---|
| `drawdowns` | Every fall of at least the threshold from a prior record, followed to the lowest close and to a new record. Splits episodes into those that stopped short of the deeper line and those that went past it. |
| `position` | Where the latest value ranks among all observations, the record low and high and their dates, the median, and the last time the series was this low or high. `--change N` ranks the N-month change instead. |
| `turning` | Bull and bear phases dated with the Pagan and Sossounov (2003) rules on month-end values. |
| `sahm` | The Sahm rule: three-month average unemployment rate minus its low over the prior 12 months. |
| `events` | Change over set windows after each event date, compared with the same-length change from every start date (the base rate). |
| `spikes` | First day a series closed a threshold above its recent low, then what followed. |
| `recession-prob` | Probit model of a recession a set number of months ahead on the 10-year minus 3-month Treasury spread, fitted on our data (in-sample). |
| `analogs` | The past months closest to today on several standardized indicators. |
| `passthrough` | After each big move in a leading series (oil), how much of it a following series (gasoline) passed through, rises and falls separately. |
| `cycles` | Policy-rate cycles: consecutive target-rate changes in one direction. |
| `seasonal` | Each month's average as a percent above or below its year's average; median by month and share of years above. |
| `during` | For every big fall in another series, the change in this one over the same dates. |
| `spells` | Every stretch at or above (or below) a line: start, end, length, most extreme value, and whether it is still under way. |
| `payment` | Fixed-rate monthly payment: loan × r / (1 − (1 + r)^−n), r = annual rate / 12. |

## Transforms (any command)

| Option | What it does |
|---|---|
| `--splice <old>` | Chain-links an older series in front of a newer one, matched on the average of the linking month. |
| `--deflate <cpi>` | Restates values in today's dollars. |
| `--avg N` | Trailing N-point average. |
| `--per <series>` | Divides by another series (latest value on or before each date). |
| `--times k` | Multiplies every value by k (for example a ratio by 100 to chart it in percent). |
| `--afford <rate>,<income>` | Turns a home-price series into the monthly principal and interest (20% down, 30 years by default; `--down`, `--years`) as a share of monthly income. Taxes and insurance are not included. |

## Charts (`figure <frame>`)

`underwater`, `paths`, `band`, `dots`, `fan`, `response`, `cases`, `during`, `pictogram`, `strip`, `multiples`, `gauge`, `calendar`, `timeline`, `spells`, `tracker`, `recent`, `lines`, `arrows`, `uses`, `eras`, `versus`, `boomfalls`.

- `uses`: money in against money out for each period, as two stacked bars of equal height (cash from operations plus net borrowing; capital spending, buybacks, dividends, debt repaid and everything else), with a dashed line at cash from operations so a reader sees when payouts pass what the business earned.
- `eras`: two booms drawn as levels on one clock, each starting from the low before it (`--starts`, `--years`), with the earlier boom's peak and today's value marked.
- `versus`: each measure today as a share of the same measure at an earlier era's peak, as bars against a dashed 100% line.
- `boomfalls`: one row per kind of investment, one dot per finished boom at how far spending fell from its top (orange past the dashed threshold, blue otherwise), a dashed ring where a boom is still running, and a count per row. Values come from `booms`.

## Base rates (`booms`)

`booms "name=path;..."` finds every point where a series (usually a share of GDP) first stands 40% or more above its low of the prior 16 points, the moment a boom becomes visible. From there it records the top (highest point in the next 24, searched further while still rising), the fall to the lowest point in the 24 after the top, and whether half the rise was given back. A new boom is counted only from a low after the last one ended, so one boom is never counted twice. Booms whose window has not finished are listed as open. Measuring from the visible point avoids the hindsight bias of measuring from known peaks (`--window`, `--rise`, `--horizon`, `--fall`).

Every chart also writes its data (`.csv`) and settings (`.json`) next to the SVG.

## Diagrams (`figure flow`)

Some questions are about how something travels, not how big it is: why a shelf price lags the exchange rate, where a dollar of import cost goes. `flow` draws 2-6 steps joined by arrows, with a short note or a sourced value under each step and an optional note on each arrow (`--rows "Step:note;..." --notes "..." --highlight <step>`). No boxes; one highlighted step. More diagram forms are added when a post's question needs one.

Charts follow two findings from perception research: compare values by position on a shared axis (Cleveland and McGill 1984), and highlight only one thing, usually today (Borkin et al. 2013).
