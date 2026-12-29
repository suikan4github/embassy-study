
# ベースイメージとしてMicrosoftのDev Container用のUbuntuイメージを使用
FROM mcr.microsoft.com/devcontainers/base:resolute

# 必要なツール類をインストール（elf2uf2-rsをビルドするためにpkg-configとlibudev-devが必要）
RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends \
    pkg-config \
    libudev-dev \
    && apt-get clean -y && rm -rf /var/lib/apt/lists/*
