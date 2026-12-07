FROM rust:slim

ENV CARGO_TARGET_DIR=/tmp/target

RUN apt-get update \
    && apt-get install -y --no-install-recommends make \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home autoescuela

USER autoescuela

COPY rust-toolchain.toml /opt/rust/

RUN cd /opt/rust \
    && rustup toolchain install

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
