FROM ubuntu:latest

ENV RUSTUP_HOME=/opt/rust/rustup \
    CARGO_HOME=/opt/rust/cargo \
    CARGO_TARGET_DIR=/tmp/target \
    PATH=/opt/rust/cargo/bin:$PATH

RUN apt-get update \
    && apt-get install -y --no-install-recommends make gcc libc6-dev curl ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && userdel --remove ubuntu \
    && useradd --create-home autoescuela \
    && mkdir /opt/rust \
    && chown autoescuela /opt/rust

USER autoescuela

COPY rust-toolchain.toml /opt/rust/

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none \
    && cd /opt/rust \
    && rustup toolchain install

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
