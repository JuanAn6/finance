FROM node:24-trixie-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN npm ci
COPY tsconfig.json vite.config.ts ./
COPY resources resources
COPY public public
RUN npm run build

FROM rust:1.100-slim-trixie AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
# Compile the dependencies in their own layer, so changing only src/ doesn't rebuild them.
RUN mkdir src && touch src/lib.rs && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked && rm -r src
COPY database database
COPY lang lang
COPY resources resources
COPY src src
RUN touch src/lib.rs src/main.rs && cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* && useradd --system --uid 10001 finance
WORKDIR /app
COPY --from=backend /app/target/release/finance ./
COPY --from=frontend /app/public public
COPY resources/views resources/views
COPY lang lang
RUN mkdir -p storage/app storage/logs && chown -R finance storage
USER finance
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
CMD ["./finance"]
