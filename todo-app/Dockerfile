FROM rust:1-slim

WORKDIR /app

COPY . .

RUN cargo build --release

FROM debian:trixie-slim

COPY --from=0 /app/target/release/todo_app /usr/local/bin/todo_app

CMD ["todo_app"]
