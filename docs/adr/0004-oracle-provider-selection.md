# ADR 0004: Oracle providers, interfaces, and testnet feeds

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Leash converts token amounts to USD and must fail closed on stale/divergent/missing prices. VERIFY item: each oracle provider interface and testnet addresses.

## Decision

Primary oracle interface: SEP-40 `PriceFeedTrait` (`base`, `assets`, `decimals`, `resolution`, `price`, `lastprice`, `prices`).

Provider plan:
- Reflector (SEP-40, Soroban): primary for XLM/FX/CEX-style feeds; public testnet contracts documented.
- RedStone (SEP-40 adapter + per-asset feeds): secondary source for crypto/stable/RWA feeds; testnet adapter/feed addresses documented.
- Pyth / Chainlink: optional adapters later. Pyth is pull-model (verify signed updates on-chain; subscription required for feeds). Chainlink Data Feeds on Stellar use proxy contract with `data_id` and `latest_round/get_round` (not SEP-40). These require different adapter shapes and operational dependencies.

MVP (hackathon): use SEP-40-compatible providers only (Reflector + RedStone where available) behind one `OracleSource` trait; require >=2 fresh sources for non-pegged assets when configured, medianize, reject stale/divergent.

Known testnet addresses (from provider docs):
- Reflector testnet: CEX/DEX `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`, Stellar DEX `CAVLP5DH2GJPZMVO7IJY4CVOD5MWEFTJFVPD2YY2FQXOQHRGHK4D6HLP`, FX `CCSSOHTBL3LEWUCBBEB5NJFC2OKFRC74OWEIJIZLRJBGAAU4VMU5NV4W`.
- RedStone testnet multi-feed adapter `CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3` (feeds include BTC/ETH/XLM/USDC/PYUSD/SolvBTC), BTC feed `CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L`, ETH feed `CBCT7A5D5SBYUNXYD223N7ODZGENYJPEK32XNVWM3DJ4YFIWQGZUHWIM`.

## Consequences

- Oracle guard must store per-asset feed ids/decimals and normalize to USD fixed-point (i128).
- Unsupported provider interface (Pyth/Chainlink) is deferred unless adapter is implemented and tested.
- Missing/insufficient/stale/divergent data => deny (`OracleUnavailable`/`OracleStale`/`OracleDivergent`).

## Sources

- SEP-40 Oracle Consumer Interface. https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0040.md
- Stellar oracle providers page (RedStone/Reflector/Pyth/Chainlink interfaces and deployed addresses). https://developers.stellar.org/docs/data/oracles/oracle-providers
- RedStone Stellar connector docs. https://docs.redstone.finance/docs/technical-reference/non-evm-chains/stellar/
