# Android 版の開発用（scripts/dev から使う）。Android SDK はサーバーのものを渡すので、ここには入れない
FROM node:22-bookworm-slim AS node

FROM eclipse-temurin:17-jdk-noble
RUN apt-get update && apt-get install -y --no-install-recommends git gh unzip && rm -rf /var/lib/apt/lists/*
COPY --from=node /usr/local/bin/node /usr/local/bin/node
RUN git config --system credential.https://github.com.helper '!gh auth git-credential'
