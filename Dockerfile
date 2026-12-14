FROM rust:1.100-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock schema.sql ./
COPY src/ src/
RUN cargo build --locked --release --bin aniverse --bin seed --bin generar-secretos --bin backup

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends openssl ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --no-create-home --uid 10001 --shell /usr/sbin/nologin aniverse
WORKDIR /app
COPY --from=build /build/target/release/aniverse /build/target/release/generar-secretos /build/target/release/seed /build/target/release/backup /usr/local/bin/
COPY templates/ templates/
COPY static/ static/
COPY scripts/contenedor.sh scripts/generar-certificado.sh scripts/
RUN install -d -m 700 -o aniverse -g aniverse instance respaldos \
    && ln -s instance/.env .env
USER aniverse
EXPOSE 5443
ENTRYPOINT ["bash", "scripts/contenedor.sh"]
