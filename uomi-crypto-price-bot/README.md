
# UOMI Crypto Price Bot (WASM)

Minimal Rust -> WASM agent that accepts JSON input and returns a price response.
It exports a single function: `process(input: &str) -> String`.

## Input Schema
```json
{
  "type": "object",
  "properties": {
    "symbol": { "type": "string", "description": "Asset symbol, e.g., BTC, ETH" }
  },
  "required": ["symbol"]
}
```

## Output Schema
```json
{
  "type": "object",
  "properties": {
    "symbol": { "type": "string" },
    "price": { "type": "number" },
    "currency": { "type": "string" },
    "timestamp": { "type": "string", "description": "RFC3339" },
    "note": { "type": "string" }
  },
  "required": ["symbol", "price", "currency", "timestamp"]
}
```

## Build (produces `agent.wasm`)
1) Install Rust: https://rustup.rs
2) Add the wasm target:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
3) Build release:
   ```bash
   cargo build --release --target wasm32-unknown-unknown
   ```
4) Copy/rename the artifact:
   ```bash
   cp target/wasm32-unknown-unknown/release/uomi_crypto_price_bot.wasm agent.wasm
   ```

## Test locally (optional, using wasmtime CLI)
```bash
wasmtime target/wasm32-unknown-unknown/release/uomi_crypto_price_bot.wasm --invoke process '{"symbol":"BTC"}'
```

## Notes
- This demo uses a static price table (deterministic) so it can run in chain contexts
  without external HTTP. For real-time prices, integrate an oracle or off-chain worker.
- UOMI runtime only needs a WASM that exports a function you can call.
  If your environment expects a different export name/ABI, rename `process` accordingly.
