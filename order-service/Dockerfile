FROM rust:1.98-slim AS chef
RUN apt-get update \
    && apt-get install -y --no-install-recommends mold \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install --locked cargo-chef
ENV RUSTFLAGS="-C link-arg=-fuse-ld=mold"
WORKDIR /repo

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /repo/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin order-service

FROM debian:trixie-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /repo/target/release/order-service /usr/local/bin/order-service
EXPOSE 8080
CMD ["order-service"]
