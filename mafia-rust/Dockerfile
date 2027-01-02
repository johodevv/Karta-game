FROM rust:1-slim-trixie AS build
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake perl pkg-config ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY docs/mafia-reference/catalog.json ./docs/mafia-reference/catalog.json
COPY docs/mafia-reference/bunker_catalog_observed.json ./docs/mafia-reference/bunker_catalog_observed.json
COPY web/locales ./web/locales
RUN cargo build --locked --release -p mafia-server -j 2

FROM debian:trixie-slim
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /src/target/release/mafia-server /usr/local/bin/mafia-server
COPY --chown=10001:10001 web /app/web
WORKDIR /app
USER 10001:10001
ENV PORT=8090 BIND_ADDRESS=0.0.0.0 MAFIA_BOT_ENABLED=false MAFIA_ROOMS_ENABLED=false MAFIA_STATIC_DIR=/app/web
EXPOSE 8090
CMD ["mafia-server"]

