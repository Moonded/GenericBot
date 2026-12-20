
# Build stage
FROM --platform=$BUILDPLATFORM rust:1-slim AS builder

ARG TARGETARCH

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN if [ "$TARGETARCH" = "arm64" ]; then \
    rustup target add aarch64-unknown-linux-gnu && \
    apt-get update && \
    apt-get install -y --no-install-recommends \
    gcc-aarch64-linux-gnu \
    libc6-dev-arm64-cross && \
    rm -rf /var/lib/apt/lists/* && \
    mkdir -p .cargo && \
    printf '[target.aarch64-unknown-linux-gnu]\nlinker = "aarch64-linux-gnu-gcc"\n' > .cargo/config.toml && \
    cargo build --release --target aarch64-unknown-linux-gnu; \
    else \
    cargo build --release; \
    fi

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*

ARG TARGETARCH

COPY --from=builder /app/target/ /tmp/target/

RUN if [ "$TARGETARCH" = "arm64" ]; then \
    cp /tmp/target/aarch64-unknown-linux-gnu/release/GenericBot /usr/local/bin/GenericBot; \
    else \
    cp /tmp/target/release/GenericBot /usr/local/bin/GenericBot; \
    fi && \
    chmod +x /usr/local/bin/GenericBot && \
    rm -rf /tmp/target

WORKDIR /app

ENTRYPOINT ["GenericBot"]
CMD ["---env", "/app/.env"]
