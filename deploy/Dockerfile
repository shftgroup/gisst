# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.98.1
ARG NODE_VERSION=26.8.2
ARG NPM_VERSION=12.2.2
ARG DEBIAN_RELEASE=trixie

# ---------------------------------------------------------------------------
# Frontend build
# ---------------------------------------------------------------------------
FROM node:${NODE_VERSION}-${DEBIAN_RELEASE}-slim AS frontend

ARG NPM_VERSION
RUN npm install -g "npm@${NPM_VERSION}"

WORKDIR /src/frontend

# Install npm dependencies
COPY --parents \
    frontend/./package.json \
    frontend/./package-lock.json \
    frontend/./.npmrc \
    frontend/./*/package.json \
    ./
RUN --mount=type=cache,target=/root/.npm \
    npm ci --strict-allow-scripts

# Explicit copy for assets_minimal.zip (errors if missing)
COPY frontend/frontend-web/public/assets/frontend/assets_minimal.zip ./frontend-web/public/assets/frontend/
COPY frontend/ ./

RUN npm run build --workspaces --if-present \
    && npm run dist --workspaces --if-present \
    && mkdir -p /out \
    && mv /src/backend/*-dist /out/

# ---------------------------------------------------------------------------
# Backend build
# ---------------------------------------------------------------------------
FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS backend

WORKDIR /src/backend
ENV SQLX_OFFLINE=true

RUN --mount=type=bind,source=backend,target=. \
    --mount=type=cache,target=/var/cache/cargo \
    --mount=type=cache,target=/var/cache/target \
    CARGO_HOME=/var/cache/cargo \
    cargo build --locked --release \
        --target-dir /var/cache/target \
        --package gisst-server \
        --package gisst-cli \
        --package init-indices \
    && mkdir -p /out \
    && cp /var/cache/target/release/gisst-server /var/cache/target/release/gisst-cli /var/cache/target/release/init-indices /out/

# ---------------------------------------------------------------------------
# Runtime
# ---------------------------------------------------------------------------
FROM debian:${DEBIAN_RELEASE}-slim AS runtime

# jq and zsh needed for `load_examples.sh`, nodejs needed for gisst-cli
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    jq \
    nodejs \
    tini \
    zsh \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd --system --gid 1000 gisst && \
    useradd --system --uid 1000 --gid gisst \
        --home-dir /app --shell /usr/sbin/nologin gisst

WORKDIR /app/backend

COPY --from=backend /out/gisst-server /out/gisst-cli /out/init-indices /usr/local/bin/
COPY --from=frontend /out/ /app/backend/
COPY backend/gisst-server/src/templates /app/backend/gisst-server/src/templates

COPY backend/config/default.toml /app/backend/config/
COPY backend/v86dump.js /app/backend/

RUN chmod 0755 /usr/local/bin/gisst-* && \
    mkdir -p /app/storage /app/tmp && \
    chown -R gisst:gisst /app

USER gisst

EXPOSE 3000

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/usr/local/bin/gisst-server"]
