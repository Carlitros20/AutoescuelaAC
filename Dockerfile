FROM ubuntu:26.04

ENV RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    CARGO_TARGET_DIR=/tmp/target \
    PATH=/opt/cargo/bin:$PATH

COPY rust-toolchain.toml /opt/toolchain/

RUN apt-get update \
    && apt-get install -y --no-install-recommends make gcc libc6-dev curl ca-certificates \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
       | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none \
    && cd /opt/toolchain && rustup toolchain install \
    && apt-get purge -y --auto-remove curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN userdel --remove ubuntu \
    && useradd --create-home autoescuela
USER autoescuela

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
