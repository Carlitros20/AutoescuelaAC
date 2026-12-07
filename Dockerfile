FROM rust:latest

ENV CARGO_TARGET_DIR=/tmp/target

RUN useradd --create-home autoescuela

USER autoescuela

COPY rust-toolchain.toml /opt/rust/

RUN cd /opt/rust \
    && rustup toolchain install

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
