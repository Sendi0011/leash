# ADR 0003: x402 on Stellar payload and facilitator flow

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Leash must work with existing agent payment rails. VERIFY item: exact x402-on-Stellar payload and facilitator flow.

## Decision

Use the Stellar x402 exact scheme as implemented by `@x402/stellar` / facilitator APIs.

Flow:
1. Client requests protected resource.
2. Server responds `402 Payment Required` with `PAYMENT-REQUIRED` header containing requirements (`scheme=exact`, `network=stellar:testnet|stellar:pubnet`, `price/amount+asset`, `payTo`).
3. Client builds a Stellar/Soroban token transfer authorization/payment payload and signs required auth entries (not full tx envelope as payer-sponsor model).
4. Client retries request with `X-PAYMENT` / `PAYMENT-SIGNATURE` header (SDK name depends on version; confirm in implementation).
5. Server/facilitator verifies and settles on-chain; facilitator sponsors/handles fees in hosted model.
6. Server returns resource and `PAYMENT-RESPONSE` settlement confirmation.

Leash policy sits inside the smart account authorization path for the underlying SAC/token transfer call; x402 server/facilitator remains unchanged.

## Consequences

- Demo can use OpenZeppelin Channels facilitator on testnet for fastest path; production may self-facilitate.
- Client needs no XLM in hosted facilitator mode, but still needs funded USDC and trustline/state as required by asset.
- Leash SDK must parse/validate 402 requirements and run policy preflight before signing.

## Sources

- Stellar docs, x402 quickstart (payment middleware, 402 flow, PAYMENT-REQUIRED/PAYMENT-SIGNATURE headers, facilitator verify/settle). https://developers.stellar.org/docs/build/agentic-payments/x402/quickstart-guide
- Stellar docs, x402 Built on Stellar (accept payments flow). https://developers.stellar.org/docs/build/agentic-payments/x402/built-on-stellar
- Project skill: `.opencode/skills/stellar-agentic-payments/x402.md` (seller/buyer code, facilitator options, auth entries signed by client).
