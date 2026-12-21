FROM ollama/ollama:0.40.5
RUN apt-get update && apt-get install -y --no-install-recommends curl jq nginx-light libnginx-mod-http-js \
    && mkdir -p /run/sircle/recursos \
    && rm -rf /var/lib/apt/lists/*
COPY inferencia/preparar.sh /usr/local/bin/preparar-modelo
COPY inferencia/servidor.conf /etc/nginx/sircle.conf
COPY inferencia/recursos.mjs /etc/nginx/sircle-recursos.mjs
RUN nginx -t -c /etc/nginx/sircle.conf
ENTRYPOINT ["/bin/sh", "/usr/local/bin/preparar-modelo"]
