# mkviz-engine

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24025690.svg)](https://doi.org/10.5281/zenodo.24025690)

The calculation engine and chart data behind [MKViz](https://mkviz.com), a blog that explains money news with long-run official data.

Every number in an MKViz article that comes from our own calculation is produced by this engine, and every chart's data is published here so anyone can check it.

![Home Affordability Index by Year and State, 1984 to 2026](data/home-affordability-index/home-affordability-index.svg)

**Latest articles**

- [Home Affordability Index by Year and State, 1984 to 2026](https://mkviz.com/home-affordability-index/) · [data](data/home-affordability-index/)
- [Will the Fed Raise Rates in December? After a Hold, Second Hikes Came Late](https://mkviz.com/how-long-fed-pauses/) · [data](data/how-long-fed-pauses/)
- [Waiting for Mortgage Rates to Drop: The Payment Fell Only 4 Years in 10](https://mkviz.com/wait-for-mortgage-rates-to-drop/) · [data](data/wait-for-mortgage-rates-to-drop/)
- [Forecasts Are a Coin Flip. Will Mortgage Rates Go Down in 2027?](https://mkviz.com/will-mortgage-rates-go-down/) · [data](data/will-mortgage-rates-go-down/)
- [How Much Is Big Tech Spending on AI? 91 Cents of Every Cash Dollar](https://mkviz.com/ai-spending-tracker/) · [data](data/ai-spending-tracker/)

## What's here

- `engine/` — a small Rust program that reads official time series (FRED, BLS, EIA, World Bank, Census) and answers "how did this go in the past?": drawdowns and recoveries, where today ranks in history, bull and bear phases, event studies, seasonality, policy-rate cycles, stretches above a line, mortgage payments and more. It also draws the charts as SVG.
- `data/<article>/` — for each article, the data behind each chart (`.csv`), the exact engine settings that drew it (`.json`), the chart itself (`.svg`) and a README with the command that redraws it.
- `data/series/` — the official input series those charts were drawn from, as downloaded (public-domain US government data; World Bank data under CC BY 4.0).
- `METHODS.md` — what each calculation does and why.

## Run it

```
cd engine
cargo build --release
./target/release/mkviz-engine drawdowns ../data/series/fred_NASDAQCOM.csv --threshold 0.10
./target/release/mkviz-engine position ../data/series/fred_MSPUS.csv --afford ../data/series/fred_MORTGAGE30US.csv,../data/series/fred_MEHOINUSA646N.csv
```

Each result is JSON with a one-line `method` and a `provenance` block (engine version, input file, rows, date range, options). To redraw a chart, pass the `params` from its `.json` file back to `figure <frame>`.

Some charts use market prices from non-official sources; for those we publish the chart data but not the raw price series.

## License

Code: MIT. Chart data: free to reuse; please credit "MKViz" and link to the article.
