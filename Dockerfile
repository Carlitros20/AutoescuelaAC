FROM debian:latest

ENV RUSTUP_HOME=/opt/rust/rustup \
    CARGO_HOME=/opt/rust/cargo \
    CARGO_TARGET_DIR=/tmp/target \
    PATH=/opt/rust/cargo/bin:$PATH

COPY rust-toolchain.toml /opt/rust/

RUN useradd --create-home autoescuela \
    && chown autoescuela /opt/rust \
    && apt-get update \
    && apt-get install -y --no-install-recommends make gcc libc6-dev curl ca-certificates \
    && su autoescuela -c "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
       | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none \
       && cd /opt/rust && rustup toolchain install" \
    && apt-get purge -y --auto-remove curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*

USER autoescuela

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
