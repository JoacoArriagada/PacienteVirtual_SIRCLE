# Las cuotas y el preflight de Compose configuran Ollama para CPU.
# Los archivos y sus huellas provienen del release oficial de Ollama.
FROM ubuntu:24.04 AS ollama-cpu
ARG TARGETARCH
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl zstd \
    && case "$TARGETARCH" in \
        amd64) sha=dc5eabc292f9949546c90a97c820f924b035e05243b0de13c7f366182562169c ;; \
        arm64) sha=fbe71ebb1a10e59b8480c4d2839826b5f9dff1a6d5c142428b2e7db9b1a2c642 ;; \
        *) exit 1 ;; \
    esac \
    && archivo="/tmp/ollama-linux-${TARGETARCH}.tar.zst" \
    && curl --fail --location --silent --show-error --retry 3 --output "$archivo" \
        "https://github.com/ollama/ollama/releases/download/v0.40.5/ollama-linux-${TARGETARCH}.tar.zst" \
    && printf '%s  %s\n' "$sha" "$archivo" | sha256sum --check --strict \
    && mkdir -p /salida \
    && tar -tf "$archivo" > /tmp/miembros \
    && awk '/^bin\/ollama$/ || /^lib\/ollama\/[^/]+$/ {print}' /tmp/miembros > /tmp/seleccion \
    && tar -xf "$archivo" -C /salida --no-recursion -T /tmp/seleccion \
    && test -x /salida/bin/ollama \
    && rm -f "$archivo"

FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends \
       ca-certificates curl jq libopenblas0 nginx-light libnginx-mod-http-js \
    && mkdir -p /run/sircle/recursos \
    && rm -rf /var/lib/apt/lists/*
COPY --from=ollama-cpu /salida/bin/ollama /usr/bin/ollama
COPY --from=ollama-cpu /salida/lib/ollama/ /usr/lib/ollama/
COPY inferencia/preparar.sh /usr/local/bin/preparar-modelo
COPY inferencia/servidor.conf /etc/nginx/sircle.conf
COPY inferencia/recursos.mjs /etc/nginx/sircle-recursos.mjs
RUN ollama --version && nginx -t -c /etc/nginx/sircle.conf
ENTRYPOINT ["/bin/sh", "/usr/local/bin/preparar-modelo"]
