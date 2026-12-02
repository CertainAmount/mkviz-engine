# [Binance Hack and the Exchange Hacks Before It: Who Got Their Money Back](https://mkviz.com/binance-hack/)

## Research note

**Question.** A month after the Oct. 29, 2026 Binance hack, how do its three outcomes compare with past exchange and bridge hacks: what customers got back, how much of the stolen money was frozen, seized or returned, and what bitcoin did in the month after?

**Short answer.** Customers were made whole from Binance's own funds by Nov. 12, 2026, among the fastest outcomes in the record. About 43% of the stolen money was frozen within two weeks, far more than in six of eight past hacks, where 6% or less was ever frozen, seized or returned; freezing is not recovery. Bitcoin fell 27% in the 30 days after the hack, more than after any of four past exchange crises, a fall that deep in about 4% of all 30-day windows since December 2014.

### Definitions
- Customers' outcome: what the exchange paid or returned to account holders, from company statements and news reports (timeline figure).
- Recovered share: coins frozen by issuers, seized by authorities or returned by the attacker, as a share of the amount stolen, at the latest count we found. Frozen is not returned: frozen coins still need a court process. Customer repayment by the company is not counted here.
- Bitcoin move: Coinbase bitcoin price on FRED (CBBTCUSD), from the last close before the crisis day to the last close on or before 30 days later (engine `around --forward 30,90`).
- Base rate: every 30-day window from December 2014 to Dec. 1, 2026 (4,319 windows).
- Re-scan: every hack in the comparison above $25 million at an exchange or bridge with a published recovery figure; Poly Network (returned by the attacker) and Bitfinex (seized 5.5 years later) are kept and named; FTX is left out of the recovery chart because it was a collapse, not a hack.

### Data
- Coinbase via FRED, CBBTCUSD, to Dec. 1, 2026.
- Recovery figures: DOJ (Bitfinex seizure, Feb. 8, 2022; Binance actions, Nov. 12, 2026), The Block (Ronin recovery; Upbit), Decrypt (Bybit, Aug. 10, 2026), Bloomberg and CNBC (Poly Network), CNN and Bloomberg (Mt. Gox), Decrypt and Cointelegraph (Coincheck), TechCrunch and CoinDesk (Binance 2019).

### Method

```
./engine/target/release/mkviz-engine around data/macro/fred_CBBTCUSD.csv --dates 2016-08-02,2019-05-07,2022-11-08,2025-02-21,2026-10-29 --before 7 --forward 30,90
./engine/target/release/mkviz-engine figure hbars - --rows "<case:share;…>" --highlight "Binance 2026, frozen" --unit share --out exchange-hack-recovery.svg
```
(`--unit share` on `figure hbars` was added on Dec. 2, 2026.) The base-rate share counts 30-day windows with a fall of 27.1% or more.

### Results

| Case | Stolen | Frozen, seized or returned | Share |
|---|---|---|---|
| Binance 2026 | about $6.3B | more than $2.7B frozen; DOJ order on more than $1.2B | about 43% (frozen) |
| Poly Network 2021 | about $610M | returned by the attacker | about 100% |
| Bitfinex 2016 | 119,754 BTC | about 94,000 BTC seized in 2022 | about 79% |
| Upbit 2025 | about $30M | about $1.8M frozen | about 6% |
| Bybit 2025 | about $1.5B | about $79M recovered or frozen | about 5% |
| Ronin 2022 | about $625M | about $30M seized | about 5% |
| Coincheck 2018 | about $530M | about $46,000 seized | under 0.1% |
| Binance 2019 | 7,000 BTC | none reported | 0% |
| Mt. Gox 2014 | about 850,000 BTC | none taken back from thieves | 0% |

| Crisis | 30 days after |
|---|---|
| Bitfinex 2016 | -5% |
| Binance 2019 | +37% |
| FTX 2022 | -16% |
| Bybit 2025 | -9% |
| Binance 2026 | -27% |
| Any 30 days since Dec. 2014 (median) | +3% |

### Frozen and seized money in court
- Bitfinex 2016: about 94,000 BTC seized Feb. 8, 2022 (DOJ); prosecutors asked the court in January 2025 to return 94,643 BTC to Bitfinex under plea agreements (Benzinga, crypto.news); transfers to Coinbase were still under way in April and Oct. 6, 2026 (Crypto Briefing). Nearly a decade from theft to a settled return.
- Binance 2026: the Justice Department obtained authority to seize or restrain more than $1.2 billion on Nov. 12, 2026; frozen coins go through a forfeiture process where a judge decides claims.

### Limits
- Recovery counts change as courts act; Binance's frozen money is not yet returned, and about $1.5 billion taken in bitcoin could not be frozen (reported).
- Bitcoin's fall in November 2026 came with other news (rising odds of a Fed hike, the 10-year Treasury yield back above 5%); the 30-day move is not the hack's effect alone.

### Cite as
MKViz, "Exchange hacks: customer outcomes, recovered funds and bitcoin's month after, 2014-2026," research note, Dec. 2, 2026.

## Charts

Run from the repository root after `cd engine && cargo build --release && cd ..`.

## exchange-hacks-timeline

Data: [exchange-hacks-timeline.csv](exchange-hacks-timeline.csv) · settings: [exchange-hacks-timeline.json](exchange-hacks-timeline.json)

![exchange-hacks-timeline](exchange-hacks-timeline.svg)

```
./engine/target/release/mkviz-engine figure timeline data/series/fred_CPIAUCSL.csv --items '2014|Mt. Gox collapses after losing about 850,000 bitcoin|Creditors started getting coins back in July 2024, ten years later|bad;2016|Bitfinex hack, about 120,000 bitcoin|Every account took a 36% cut, repaid with tokens bought back by April 2017|mixed;2019|Binance hot-wallet hack, about 7,000 bitcoin|Covered in full from Binance'\''s own emergency fund|good;2022|FTX collapses|Small creditors got 119% of their Nov. 2022 dollar value in Feb. 2025|mixed;2025|Bybit hack, about $1.5 billion|Bybit says it closed the gap within days|good;2026|Binance hack, about $6.3 billion|Binance says it replaced all stolen coins with its own money by Nov. 12|good' --legend 'Paid in full, fast|Partly or late|Waited years' --title 'What happened to customers'\'' money after six big crypto exchange failures' --out exchange-hacks-timeline.svg
```

## exchange-hack-recovery

Data: [exchange-hack-recovery.csv](exchange-hack-recovery.csv) · settings: [exchange-hack-recovery.json](exchange-hack-recovery.json)

![exchange-hack-recovery](exchange-hack-recovery.svg)

```
./engine/target/release/mkviz-engine figure hbars - --highlight 'Binance 2026 · frozen, not returned' --rows 'Poly Network 2021 · hacker returned it:1.0;Bitfinex 2016 · seized 5.5 yrs later:0.79;Binance 2026 · frozen, not returned:0.43;Upbit 2025 · frozen:0.06;Bybit 2025 · recovered or frozen:0.05;Ronin 2022 · seized:0.05;Coincheck 2018:0;Binance 2019:0;Mt. Gox 2014:0' --title 'Share of stolen crypto returned, seized or frozen' --unit share --out exchange-hack-recovery.svg
```
