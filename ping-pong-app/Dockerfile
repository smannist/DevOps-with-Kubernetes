FROM rust:1-slim

WORKDIR /app

COPY . .

RUN cargo build --release

FROM debian:trixie-slim

COPY --from=0 /app/target/release/ping-pong-app /usr/local/bin/ping-pong-app

CMD ["ping-pong-app"]
