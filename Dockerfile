# syntax=docker/dockerfile:1
# check=error=true

FROM rust:1.97-slim-bookworm AS build
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY web/ web/
COPY progress/ progress/
RUN cargo test --locked && cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends libsqlite3-0 python3 \
    && rm -rf /var/lib/apt/lists/* \
    && install -d -o 1000 -g 1000 -m 700 /data
WORKDIR /app
COPY --from=build /app/target/release/finanzas /usr/local/bin/finanzas
COPY scripts/import_xlsx.py scripts/
COPY progress/ progress/
ENV FINANZAS_DIR=/data FINANZAS_BIND=0.0.0.0:8788
USER 1000:1000
EXPOSE 8788
ENTRYPOINT ["finanzas"]
CMD ["web"]
