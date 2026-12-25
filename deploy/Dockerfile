FROM ubuntu:24.04
LABEL org.opencontainers.image.source=https://github.com/friendly-business-machines/bl-studio
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home --home-dir /var/lib/bl-studio studio
COPY bl-studio-server /usr/local/bin/
COPY LICENSE THIRD-PARTY-NOTICES OFL.txt LICENSE-LUCIDE /usr/share/doc/bl-studio/
ENV BL_STUDIO_BIND=0.0.0.0 BL_STUDIO_WORKSPACES=/var/lib/bl-studio
USER studio
WORKDIR /var/lib/bl-studio
VOLUME ["/var/lib/bl-studio"]
HEALTHCHECK --interval=15s --timeout=3s CMD curl -fsS "http://127.0.0.1:${BL_STUDIO_PORT:-8080}/healthz" || exit 1
ENTRYPOINT ["/usr/local/bin/bl-studio-server"]
