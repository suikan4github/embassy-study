FROM mcr.microsoft.com/devcontainers/base:resolute

RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends \
    pkg-config \
    libudev-dev \
    && apt-get clean -y && rm -rf /var/lib/apt/lists/*
