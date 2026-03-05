# SolBot: High-Performance Solana Trading Node

SolBot is a high-frequency, asynchronous Rust microservice designed to stream real-time price action from the Solana blockchain. It acts as the high-performance memory and calculation layer for the BotHive ecosystem.

## Architecture

1. **The Ingestion Layer (SolBot - Rust)**
   - Connects to Solana Mainnet via `tokio-tungstenite` WebSockets.
   - Subscribes to massive real-time data feeds (e.g., Pyth Network Oracle prices, DEX Raydium pools).
   - Processes thousands of events per second with zero-copy deserialization.
   
2. **The Calculation Engine (Rust)**
   - Tracks price movement in RAM. 
   - Uses `mpsc` Channels to pass data between WebSocket listener threads and calculation threads.
   - Detects massive price swings (e.g., "SOL just dropped 5% in 3 seconds!").

3. **The BotHive Integration (The Bridge)**
   - When SolBot detects a critical trading event, it triggers an HTTP POST request to the **BotHive Discord Bot** API.
   - The BotHive bot (your central hub) receives the payload and immediately broadcasts the alert to your Discord server or Telegram group.

## Tech Stack
- **Language**: Rust
- **Runtime**: Tokio (Async)
- **Networking**: WebSockets (`tungstenite`), HTTP (`reqwest`)
- **Data Serialization**: Serde JSON

## Goal
To demonstrate how Rust can handle the high-throughput lifting (10,000+ data points per second) while leaving user-facing interactions (Discord, slash commands) to a simpler Node.js/Python BotHive wrapper.
