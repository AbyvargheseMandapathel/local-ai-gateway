# Local AI Gateway

A sleek, high-performance local AI gateway built with Rust (Tauri + Axum + SQLite) and React (Vite + TailwindCSS).
It provides a unified interface for routing requests across multiple AI providers (OpenAI, Anthropic, local models), applying skills (caching, summarization, JSON cleaning), and monitoring advanced analytics.

## Features

- **Unified API Routing:** Drop-in replacement for OpenAI endpoints (`/v1/chat/completions`). Routes requests to standard providers (OpenAI, Anthropic, etc.) or local inference engines (Ollama, vLLM).
- **Skills Pipeline:** Inject pre- and post-processing steps into the LLM flow. Built-in skills include Request Caching, JSON Cleaning, Context Compression (OmniGlyph & RTK), and Response Summarization.
- **Circuit Breakers & Fallbacks:** Automatically detect degraded providers and retry failed requests on backup models to ensure high availability.
- **Advanced Telemetry:** The built-in SQLite engine natively logs all requests. The dashboard surfaces real-time tokens-per-second, cache hit ratios, and day-over-day model token usage.
- **Local AI UI:** A beautiful, dark-mode, glassmorphism React dashboard with real-time analytics.

## Screenshots

### Dashboard
![Dashboard](Screenshots/dashboard.png)
![Dashboard 2](Screenshots/dashboard%202.png)

### Usage Statistics
![Usage](Screenshots/Usage.png)

### Providers & Fallbacks
![Providers](Screenshots/Providers.png)

### Live Requests & Logs
![Requests](Screenshots/Requests.png)

## How it Works (Architecture)

Local AI Gateway operates as a transparent proxy between your local AI applications (like Cursor, Continue.dev, or AutoGPT) and the upstream LLM providers. 

1. **Inbound Interception:** The Rust/Axum server listens on `http://127.0.0.1:4823` and exposes standard OpenAI-compatible endpoints (`/v1/chat/completions`).
2. **Skills Pipeline:** Before reaching a provider, requests pass through our middleware pipeline.
   - **Cache Lookup:** If a semantic match exists, it short-circuits and returns instantly (100% tokens saved).
   - **Compressors (RTK & OmniGlyph):** Trims out terminal noise or converts large blocks of text into dense 1-bit PNG images to cheat vision model token billing.
3. **Routing & Fallbacks:** The router evaluates the request and selects the optimal provider (e.g., OpenAI, Anthropic, or local models). If a primary provider is degraded, circuit breakers trip and automatically reroute to backup models seamlessly.
4. **Adapter Translation:** The chosen adapter dynamically translates the OpenAI-formatted request into the target provider's native schema (e.g., Anthropic Messages API).
5. **Telemetry:** All token usage, latencies, and cache hits are recorded asynchronously into the local SQLite database for the React UI to consume.

### Tech Stack
- **Frontend:** React + TypeScript + Vite + TailwindCSS + TanStack Query.
- **Backend Core:** Rust + Axum (API) + Rusqlite (DB).
- **Desktop Wrapper:** Tauri (allows it to run natively on Windows/Mac/Linux with incredibly low overhead).

## Contributors

Open source is built by people like you! We welcome all pull requests, bug fixes, and feature additions.

<a href="https://github.com/AbyvargheseMandapathel/local-ai-gateway/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=AbyvargheseMandapathel/local-ai-gateway" alt="Contributors list" />
</a>

## Getting Started

1. **Install Prerequisites:**
   - [Rust](https://rustup.rs/) (1.77+)
   - Node.js (20+) and `pnpm`

2. **Run Development Server:**
   ```bash
   cd frontend
   pnpm install
   pnpm tauri dev
   ```

3. **Usage:**
   - The Gateway API runs on `http://127.0.0.1:4823`.
   - Configure your AI apps (e.g. Cursor, Continue.dev, AutoGPT) to use `http://127.0.0.1:4823/v1` as the OpenAI Base URL.
   - Use the dashboard to configure API keys, enable skills, and view telemetry.

## License

This project is licensed under the [GNU Affero General Public License v3.0 (AGPLv3)](LICENSE).
This copyleft license ensures that anyone who modifies and uses this software (even over a network as a service) must also open-source their changes under the same license.

<!-- openbot-details -->
## Detailed overview

- **Main language:** Rust
- **Key dependencies:** @dnd-kit/core, @dnd-kit/sortable, @dnd-kit/utilities, @tanstack/react-query, @tauri-apps/api, react, react-dom, react-router-dom, zustand
- **Last updated:** 2026-07-18
- **License:** Other

### Project structure

- `.agents/`
- `.gitignore`
- `LICENSE`
- `Screenshots/`
- `index.html`
- `package.json`
- `pnpm-lock.yaml`
- `public/`
- `src-tauri/`
- `src/`
- `tsconfig.json`
- `vite.config.ts`

### Getting started

```bash
npm install
npm run dev
```
