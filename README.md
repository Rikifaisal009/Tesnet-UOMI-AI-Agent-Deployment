# UOMI Agents (WASM): Crypto Price Bot & Simple Echo Bot

A complete, step‑by‑step guide (Windows, macOS, Linux, and Docker) to build `agent.wasm` and publish it to **UOMI Testnet**. This README is designed for GitHub—just drop it into your repo root.

---

## 📦 Repository Structure
```
.
├─ uomi-crypto-price-bot/
│  ├─ src/
│  │  └─ lib.rs
│  ├─ Cargo.toml
│  ├─ build.sh
│  ├─ build.ps1
│  ├─ Dockerfile
│  ├─ input_schema.json
│  └─ output_schema.json
│
└─ uomi-simple-echo-bot/
   ├─ src/
   │  └─ lib.rs
   ├─ Cargo.toml
   ├─ build.sh
   ├─ build.ps1
   ├─ Dockerfile
   ├─ input_schema.json
   └─ output_schema.json
```

> Output artifact for UOMI: **`agent.wasm`** (one per agent).

---

## 🚀 Quick Start (TL;DR)
**Windows (PowerShell):**
```powershell
# 0) Optional: allow local scripts once
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser

# 1) Install Rust (download EXE): https://win.rustup.rs
#    After install, close & reopen PowerShell

# 2) Add WebAssembly target
rustup target add wasm32-unknown-unknown

# 3) Build one of the agents
cd .\uomi-crypto-price-bot
./build.ps1
# -> agent.wasm appears in the folder
```

**macOS/Linux:**
```bash
# Install Rust: https://rustup.rs
rustup target add wasm32-unknown-unknown
cd uomi-crypto-price-bot
./build.sh
```

**Docker (no Rust install needed):**
```bash
cd uomi-crypto-price-bot
docker build -t wasm-builder .
docker create --name wasm-out wasm-builder
docker cp wasm-out:/app/agent.wasm ./agent.wasm
docker rm wasm-out
```

---

## 📋 Prerequisites
### Windows
- **Rust & Cargo** (via rustup installer): https://win.rustup.rs
- **Visual C++ Build Tools** (for `link.exe`): https://visualstudio.microsoft.com/visual-cpp-build-tools/
  - Workload: **Desktop development with C++**
  - Include: **MSVC v142 or newer** and **Windows 10/11 SDK**
- **PowerShell script execution** (to run `build.ps1`):
  ```powershell
  Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
  ```

### macOS / Linux
- **Rust & Cargo**: https://rustup.rs
- (Optional) **wasmtime** CLI to locally invoke WASM: https://wasmtime.dev

### Docker (optional)
- **Docker Desktop** or Docker Engine installed.

---

## 🧱 Build Instructions (Detailed)
### A. Build via Script (recommended)
**Windows (PowerShell):**
```powershell
# Once per machine
rustup target add wasm32-unknown-unknown

# Build selected agent
cd "C:\path\to\repo\uomi-crypto-price-bot"
./build.ps1
# Result -> .\agent.wasm
```

**macOS/Linux:**
```bash
rustup target add wasm32-unknown-unknown
cd /path/to/repo/uomi-crypto-price-bot
chmod +x ./build.sh
./build.sh
# Result -> ./agent.wasm
```

### B. Manual Build (if you prefer commands)
```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
# Copy/rename
cp target/wasm32-unknown-unknown/release/<crate_name>.wasm agent.wasm
```
Crate names:
- Price bot: `uomi_crypto_price_bot.wasm`
- Echo bot: `uomi_simple_echo_bot.wasm`

### C. Docker Build (no local Rust needed)
```bash
cd uomi-crypto-price-bot
docker build -t wasm-builder .
docker create --name wasm-out wasm-builder
docker cp wasm-out:/app/agent.wasm ./agent.wasm
docker rm wasm-out
```
Repeat for `uomi-simple-echo-bot` if needed.

---

## 🧪 Local Test (Optional)
If you have `wasmtime` installed:
```bash
# Echo bot
wasmtime target/wasm32-unknown-unknown/release/uomi_simple_echo_bot.wasm \
  --invoke process '{"message":"Hello UOMI"}'

# Price bot
wasmtime target/wasm32-unknown-unknown/release/uomi_crypto_price_bot.wasm \
  --invoke process '{"symbol":"BTC"}'
```

---

## 📝 UOMI Testnet: Publish Steps
1. Open **UOMI Testnet** and connect your wallet.
2. Go to **Publish Agent**.
3. Fill the form:
   - **Name**: e.g., `crypto_price_bot` or `simple_echo_bot`
   - **Description**: short purpose summary
   - **Input Schema** / **Output Schema**: copy from the JSON files below
   - **Tags**: `crypto,price,bot` or `echo,bot`
   - **Price (UOMI)**: e.g., `1`
   - **Min Validators**: `1`
   - **Min Blocks**: `1`
   - **Upload WASM**: select the generated `agent.wasm`
4. Click **Publish Agent**.

### Schemas
**Crypto Price Bot — input_schema.json**
```json
{
  "type": "object",
  "properties": {
    "symbol": {
      "type": "string",
      "description": "Asset symbol, e.g., BTC, ETH, SOL"
    }
  },
  "required": ["symbol"]
}
```
**Crypto Price Bot — output_schema.json**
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
**Simple Echo Bot — input_schema.json**
```json
{
  "type": "object",
  "properties": {
    "message": { "type": "string", "description": "Message to echo back" }
  },
  "required": ["message"]
}
```
**Simple Echo Bot — output_schema.json**
```json
{
  "type": "object",
  "properties": {
    "message": { "type": "string", "description": "Echoed message" }
  },
  "required": ["message"]
}
```

### Example Run Payloads (after publish)
- **Echo bot** input:
  ```json
  { "message": "Hello" }
  ```
- **Price bot** input:
  ```json
  { "symbol": "BTC" }
  ```

---

## 🧰 Troubleshooting
**1) `running scripts is disabled on this system`**
```powershell
# Run PowerShell as Administrator
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
# Or one‑time only
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

**2) `rustup` or `cargo` not recognized**
- Install Rust for Windows: https://win.rustup.rs
- Close & reopen PowerShell, then check:
  ```powershell
  rustup --version
  cargo --version
  ```

**3) `link.exe` not found (MSVC linker)**
- Install **Visual C++ Build Tools**: https://visualstudio.microsoft.com/visual-cpp-build-tools/
- Select workload **Desktop development with C++**; include **MSVC** and **Windows SDK**.
- Reboot. Verify:
  ```powershell
  where link.exe
  ```

**4) Permission denied / antivirus interferes**
- Run PowerShell as Administrator.
- Temporarily allow the folder in antivirus settings.

**5) Wrong crate name when copying `.wasm`**
- Verify the file under `target/wasm32-unknown-unknown/release/` and copy that exact name to `agent.wasm`.

**6) Docker build fails on corporate networks**
- Try a different network or set the proper proxy in Docker.

---

## 🌐 (Optional) Testnet Gas / Faucet
- Ensure your wallet has enough **UOMI test tokens** (or the chain’s gas token used by UOMI Testnet).
- If you’re short on test tokens, check the network’s official faucet or documentation. (Replace this section with your network’s specific faucet links.)

---

## 🧭 Publish This Code to GitHub
1. Create a new empty repo on GitHub (do **not** add README or .gitignore yet).
2. In your local project root:
```bash
git init -b main
git add .
git commit -m "feat: initial UOMI agents (price bot + echo bot)"
# Replace URL below with your repo URL
git remote add origin https://github.com/<your-username>/<your-repo>.git
git push -u origin main
```

### Suggested `.gitignore`
```
# Rust
/target
**/*.rlib

# OS
.DS_Store
Thumbs.db

# IDE
.vscode/
.idea/
```

---

## 🔒 Security Notes
- The **Crypto Price Bot** uses a static, deterministic price table (no HTTP) for on-chain determinism. For real prices, integrate an **oracle** or **off-chain worker**.
- Validate inputs strictly per schema to avoid unexpected behavior.

---

## 📄 License
MIT — feel free to use in your own projects.

---

## 🙋 FAQ
**Q: Can I change the exported function name `process`?**  
A: Yes, but ensure the UOMI runtime expects and calls that function name.

**Q: Can I bundle both agents and deploy both?**  
A: Yes. Build each folder separately to produce its own `agent.wasm`, then publish them as two distinct agents in UOMI.

**Q: How do I add more symbols to the price bot?**  
A: Edit `uomi-crypto-price-bot/src/lib.rs` and extend the match-table for `symbol`.

**Q: I need real-time prices.**  
A: Use an oracle/off-chain fetcher and pass verified data into the agent. On-chain WASM should remain deterministic.

