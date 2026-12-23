# Multi-stage production Dockerfile for BACKROOMS: LIMINAL authoritative server
FROM rust:1-slim-bookworm AS builder

WORKDIR /app

# Copy workspace manifests first to leverage Docker layer caching.
COPY Cargo.toml Cargo.lock ./
COPY Core/Cargo.toml Core/Cargo.toml
COPY Server/Cargo.toml Server/Cargo.toml
COPY Audio/Cargo.toml Audio/Cargo.toml
COPY Renderer/Cargo.toml Renderer/Cargo.toml
COPY Client/Cargo.toml Client/Cargo.toml
COPY Preview/Cargo.toml Preview/Cargo.toml

# Stub unused workspace members so cargo resolves the workspace cleanly.
RUN echo "pub fn _stub() {}" > Audio/Library.rs && \
    echo "pub fn _stub() {}" > Renderer/Library.rs && \
    echo "pub fn _stub() {}" > Client/Library.rs && \
    echo "fn main() {}" > Preview/Main.rs && \
    echo "pub fn _stub() {}" > Core/Library.rs && \
    echo "pub fn _stub() {}" > Server/Library.rs && \
    echo "fn main() {}" > Server/Main.rs && \
    echo "fn main() {}" > Server/Multiplayer_Flow_Test.rs

COPY Core/ Core/
COPY Server/ Server/

RUN cargo build --release --locked -p backrooms-server

FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/* && \
    useradd --system --create-home --uid 10001 backrooms

COPY --from=builder /app/target/release/backrooms-server /usr/local/bin/backrooms-server

USER backrooms
ENV HOST=0.0.0.0
ENV PORT=8080
EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/backrooms-server"]
