FROM photon:latest

ENV RUSTUP_HOME=/opt/rust/rustup \
    CARGO_HOME=/opt/rust/cargo \
    CARGO_TARGET_DIR=/tmp/target \
    PATH=/opt/rust/cargo/bin:$PATH

RUN tdnf install -y make gcc glibc-devel \
    && tdnf install -y shadow \
    && useradd --uid 1000 --user-group --no-create-home --home-dir /nonexistent --shell /bin/false autoescuela \
    && tdnf remove -y shadow \
    && tdnf clean all \
    && mkdir --parents /opt/rust \
    && chown autoescuela /opt/rust

USER autoescuela

COPY rust-toolchain.toml /opt/rust/

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none \
    && cd /opt/rust \
    && rustup toolchain install

COPY Cargo.toml Cargo.lock Makefile /opt/rust/

RUN cd /opt/rust \
    && mkdir src \
    && touch src/lib.rs \
    && make install \
    && rm -r src

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
