# ===========================================
# Base stage: Build the binary
# ===========================================
FROM rust:1.88 AS builder

WORKDIR /app

# Create dummy src for caching dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release || true

# Copy actual source and rebuild
COPY ./src ./src
RUN cargo build --release

# ===========================================
# Dev Stage: Live Reload with cargo-watch
# ===========================================
FROM rust:1.88 AS dev

WORKDIR /app

# Install cargo-watch
RUN cargo install cargo-watch

# Copy full source
COPY . .

# Pre-build dependencies for faster reload
RUN cargo build

CMD ["cargo", "watch", "-x", "run"]

# ===========================================
# Prod Stage: Slim Runtime with only binary
# ===========================================
FROM debian:buster-slim AS prod

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/mockex-engine /usr/local/bin/mockex-engine

EXPOSE 9001
CMD ["mockex-engine"]