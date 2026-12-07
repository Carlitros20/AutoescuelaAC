FROM cleanstart/rust:latest-dev

ENV CARGO_TARGET_DIR=/tmp/target

USER root

RUN apk add --no-cache make

USER clnstrt

WORKDIR /app/test
ENTRYPOINT ["make", "test"]
