#!/bin/sh
set -eu

modelo=qwen3.5:4b
digest=d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04
interno=127.0.0.1:11435
ollama_url=http://$interno
directorio=$(mktemp -d)
marca_dir=${SIRCLE_MARCA_MOTOR_DIR:-/run/sircle-ollama}
marca=$marca_dir/preparado.json
proxy=
motor=
trap 'exit 0' TERM INT
trap 'test -z "$proxy" || kill "$proxy" 2>/dev/null || :; test -z "$motor" || kill "$motor" 2>/dev/null || :; rm -f "$directorio/descarga" "$marca" "$marca.tmp"; rmdir "$directorio"' EXIT
mkdir -p "$marca_dir"
rm -f "$marca" "$marca.tmp"

OLLAMA_HOST=$interno OLLAMA_NO_CLOUD=1 ollama serve &
motor=$!

preparar() {
    causa='el servicio local no responde'
    inventario=$(curl -fsS --connect-timeout 4 --max-time 8 "$ollama_url/api/tags") || return 1
    causa='el inventario de modelos es inválido'
    local_digest=$(printf '%s' "$inventario" | jq -r --arg modelo "$modelo" '.models[] | select(.name==$modelo) | .digest') || return 1
    if [ -z "$local_digest" ]; then
        causa='falló la descarga del registro oficial o dejó de avanzar'
        curl -fsS --no-buffer --connect-timeout 8 --speed-limit 1 --speed-time 90 \
            -H 'Content-Type: application/json' -d "{\"model\":\"$modelo\",\"stream\":true}" \
            "$ollama_url/api/pull" > "$directorio/descarga" || return 1
        if ! jq -se 'any(.[]; .status=="success") and all(.[]; has("error")|not)' "$directorio/descarga" >/dev/null; then
            causa=$(jq -r 'select(.error) | .error' "$directorio/descarga" | tail -n 1)
            causa=${causa:-el registro no confirmó la descarga}
            return 1
        fi
        inventario=$(curl -fsS --connect-timeout 4 --max-time 8 "$ollama_url/api/tags") || return 1
        local_digest=$(printf '%s' "$inventario" | jq -r --arg modelo "$modelo" '.models[] | select(.name==$modelo) | .digest') || return 1
    fi
    causa="huella inesperada: esperada $digest, disponible ${local_digest:-ninguna}"
    [ "$local_digest" = "$digest" ] || return 2

    causa='no se pudo verificar la carga sin generación del modelo'
    carga=$(curl -sS --fail-with-body --connect-timeout 4 --max-time 150 -H 'Content-Type: application/json' \
        -d "{\"model\":\"$modelo\",\"prompt\":\"\",\"stream\":false,\"keep_alive\":\"10m\",\"options\":{\"num_ctx\":2048}}" \
        "$ollama_url/api/generate") || {
        return 1
    }
    printf '%s' "$carga" | jq -e --arg modelo "$modelo" '
        .done == true and .model == $modelo and .done_reason == "load"
        and .response == "" and (.eval_count // 0) == 0 and (.thinking // "") == ""
    ' >/dev/null || return 1
    inventario=$(curl -fsS --connect-timeout 4 --max-time 8 "$ollama_url/api/tags") || return 1
    printf '%s' "$inventario" | jq -e --arg modelo "$modelo" --arg digest "$digest" '
        any(.models[]; .name == $modelo and .digest == $digest)
    ' >/dev/null || return 1
    identificador=$(cat /proc/sys/kernel/random/uuid) || return 1
    jq -nc --arg generacion "$identificador" --arg modelo "$modelo" --arg digest "$digest" '
        {generacion:$generacion,modelo:$modelo,digest:$digest,carga_sin_generacion:true}
    ' > "$marca.tmp" || return 1
    mv "$marca.tmp" "$marca"
}

for espera in 1 2 3 4 5 6 7 8 9 10; do
    if curl -fsS --connect-timeout 1 --max-time 2 "$ollama_url/api/version" >/dev/null 2>&1; then break; fi
    sleep 1
done

for intento in 1 2 3; do
    printf 'inferencia %s · intento %s/3\n' "$modelo" "$intento"
    if preparar; then
        printf 'inferencia %s · disponible · sha256 %s\n' "$modelo" "$digest"
        nginx -c /etc/nginx/sircle.conf -g 'daemon off;' &
        proxy=$!
        wait "$proxy"
        exit $?
    else
        codigo=$?
    fi
    printf 'inferencia %s · %s\n' "$modelo" "$causa" >&2
    if [ "$codigo" -eq 2 ] || [ "$intento" -eq 3 ]; then break; fi
    sleep "$((intento * 2))"
done

printf 'inferencia %s · no disponible. Verifica el acceso a registry.ollama.ai y que sircle-pesos contenga la versión indicada. Después ejecuta docker compose restart inferencia.\n' "$modelo" >&2
wait "$motor"
