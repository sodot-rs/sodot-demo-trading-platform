FROM rust:1.81.0-alpine3.19 AS build

RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    pkgconfig \
    openssl-libs-static \
    build-base \
    perl

ENV OPENSSL_DIR=/usr
ENV OPENSSL_STATIC=1

WORKDIR /exchange_vault

COPY . .

RUN cargo build --release --bin demo-trading-backend
RUN mkdir -p /app && cp /exchange_vault/target/release/demo-trading-backend /app/

FROM alpine:3.19.0 AS main

RUN apk add --no-cache openssl ca-certificates

COPY --from=build /app/demo-trading-backend /app/demo-trading-backend
WORKDIR /app

RUN mkdir -p /app/logs/
RUN mkdir -p /app/tls_certs/

EXPOSE 8080
CMD [ "./demo-trading-backend" ]