FROM oraclelinux:10

ENV RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    CARGO_TARGET_DIR=/tmp/target \
    PATH=/opt/cargo/bin:$PATH

COPY rust-toolchain.toml /opt/toolchain/

RUN dnf install -y --setopt=install_weak_deps=False make gcc \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
       | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none \
    && cd /opt/toolchain && rustup toolchain install \
    && dnf clean all

RUN useradd --create-home autoescuela
USER autoescuela

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
