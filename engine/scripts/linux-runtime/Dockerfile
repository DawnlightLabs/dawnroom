# Builds our stable-diffusion.cpp Vulkan runtime for Linux x86_64 on Ubuntu 22.04 (glibc 2.35), so it
# also runs on older distros such as Debian 12. From the repo root:
#   docker build -t dawnroom-linux-runtime --build-arg SD_TAG=master-1307-0a45f1e engine/scripts/linux-runtime
#   docker run --rm -v "$PWD/out:/out" dawnroom-linux-runtime
# Every download is pinned and checked. Versions follow upstream's build.yml (job ubuntu-latest-cmake-vulkan).
FROM ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f AS downloads
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl xz-utils && rm -rf /var/lib/apt/lists/*
# The Vulkan SDK upstream takes glslc from (scripts/ci-vulkan.sh; same sha256 as LunarG publishes). Ubuntu
# 22.04 has no glslc, and its Vulkan headers (1.3.204) are too old for ggml, so both come from here.
ARG SDK=1.4.328.1
RUN curl -fsSL --retry 5 -o /sdk.tar.xz "https://sdk.lunarg.com/sdk/download/$SDK/linux/vulkansdk-linux-x86_64-$SDK.tar.xz" \
 && echo "241e75b56c91c0d210ed07a7c638ec05a3e5b0e4c66ba9f0ba0f102d823ad6bf  /sdk.tar.xz" | sha256sum -c
# Node and pnpm build the web page inside sd-server.
RUN curl -fsSL --retry 5 -o /node.tar.xz https://nodejs.org/dist/v24.24.0/node-v24.24.0-linux-x64.tar.xz \
 && echo "e18f625c59096773a08eabc889e41a9b44a265478ca3ad36441b66f8216dde17  /node.tar.xz" | sha256sum -c \
 && curl -fsSL --retry 5 -o /pnpm https://github.com/pnpm/pnpm/releases/download/v10.15.1/pnpm-linuxstatic-x64 \
 && echo "f4b81063d13823177983cf1f349e3c4d46bd34e624653bb140d3f7f39c16dc22  /pnpm" | sha256sum -c

FROM ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f
ENV DEBIAN_FRONTEND=noninteractive CI=true
RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates cmake git libssl-dev xz-utils zip && rm -rf /var/lib/apt/lists/*
# The source at the pinned tag, with the submodules this build uses (cutlass is for CUDA only).
ARG SD_TAG
RUN git clone -q --depth 1 --branch "$SD_TAG" https://github.com/leejet/stable-diffusion.cpp /src \
 && git -C /src submodule update -q --init --depth 1 ggml examples/server/frontend thirdparty/libwebp thirdparty/libwebm
ARG SDK=1.4.328.1
COPY --from=downloads /sdk.tar.xz /node.tar.xz /tmp/
COPY --from=downloads --chmod=755 /pnpm /usr/local/bin/pnpm
RUN mkdir /sdk && tar -xJf /tmp/sdk.tar.xz -C /sdk --no-same-owner --strip-components=2 "$SDK/x86_64" \
 && tar -xJf /tmp/node.tar.xz -C /usr/local --no-same-owner --strip-components=1 && rm /tmp/*.tar.xz
ENV VULKAN_SDK=/sdk
COPY build.sh header-libraries.txt /
CMD ["bash", "/build.sh"]
