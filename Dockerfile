# Stage 1: Build
FROM rust:1.79 as builder

WORKDIR /app


COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

# Stage 2: Runtime
FROM debian:bullseye-slim

RUN apt-get update && apt-get install -y libpq-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/iam-project /app/iam-project
COPY migrations ./migrations

EXPOSE 3000

CMD ["./iam-project"]