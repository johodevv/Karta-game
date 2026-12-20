# KartaXona server. Render shu fayldan quradi (Root Directory: server).
FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --locked -p kartaxona-server

FROM debian:trixie-slim
# HTTPS so'rovlar uchun (keyin Telegram API) sertifikatlar quruvchi obrazdan olinadi.
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /src/target/release/kartaxona-server /usr/local/bin/kartaxona-server
# Mini App fayllari (HTML, JS, rasmlar) server bilan bir manzildan beriladi.
COPY web /app/web
USER 10001:10001
ENV PORT=8080 STATIC_DIR=/app/web RUST_LOG=info,tower_http=warn
EXPOSE 8080
CMD ["kartaxona-server"]
