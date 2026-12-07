FROM rust:alpine

ENV CARGO_TARGET_DIR=/tmp/target

RUN apk add --no-cache make \
    && adduser -D autoescuela

USER autoescuela

COPY rust-toolchain.toml /opt/rust/

RUN cd /opt/rust \
    && rustup toolchain install

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
