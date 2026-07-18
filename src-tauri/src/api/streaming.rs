// SSE / chunked streaming bridge between ProviderAdapter streams and HTTP client.
// Wired up once adapters expose a streaming channel (tokio::sync::mpsc -> axum body stream).
