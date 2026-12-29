#!/bin/sh
set -eu

modelo=qwen3.5:4b
digest=d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04
disco_reserva_kib=4194304
disco_modelo_kib=3246264 # ceil(3 324 173 757 bytes / 1024)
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

espacio_pesos() {
    minimo_kib=$1
    df -Pk /root/.ollama | awk -v minimo="$minimo_kib" \
        'NR==2 && $4 ~ /^[0-9]+$/ {visto=1; cumple=($4+0>=minimo)} END {exit !(visto && cumple)}'
}

recursos_para_cargar() {
    causa='La cuota, el margen o los sensores del anfitrión no se pueden verificar.'
    cuota_mib=${SIRCLE_INFERENCIA_MIB:-5632}
    case "$cuota_mib" in ''|*[!0-9]*|0*) return 1;; esac
    [ "${#cuota_mib}" -le 8 ] && [ "$cuota_mib" -ge 5120 ] || return 1
    servicios_mib=${SIRCLE_SERVICIOS_MIB:-6144}
    case "$servicios_mib" in ''|*[!0-9]*|0*) return 1;; esac
    [ "${#servicios_mib}" -le 8 ] && [ "$servicios_mib" -ge "$cuota_mib" ] || return 1
    causa='El volumen de pesos no conserva 4 GiB libres para la carga segura.'
    espacio_pesos "$disco_reserva_kib" || return 1
    causa='La cuota, el margen o los sensores del anfitrión no se pueden verificar.'
    cuota_bytes=$((cuota_mib * 1048576))
    cgroup=/sys/fs/cgroup
    [ "$(cat "$cgroup/memory.max")" = "$cuota_bytes" ] || return 1
    [ "$(cat "$cgroup/memory.swap.max")" = 0 ] && [ "$(cat "$cgroup/memory.swap.current")" = 0 ] || return 1
    awk '$1=="oom" && $2==0 {oom=1} $1=="oom_kill" && $2==0 {kill=1} END {exit !(oom && kill)}' \
        "$cgroup/memory.events" || return 1
    # El total declarado incluye inferencia, backend, frontend e inicializador.
    memoria_minima=$(((servicios_mib + 2048) * 1024))
    awk -v minimo="$memoria_minima" '
        $1=="MemTotal:" && $3=="kB" {total=$2}
        $1=="MemAvailable:" && $3=="kB" {disp=$2}
        END {exit !(disp>=minimo && total>=disp)}' /proc/meminfo || return 1
    awk '$1=="full" {split($2,campo,"="); ok=(campo[1]=="avg10" && campo[2]<5)} END {exit !ok}' \
        /proc/pressure/memory || return 1
    temperatura=$(sensor_local temperatura temp) || return 1
    case "$temperatura" in ''|*[!0-9]*) return 1;; esac
    [ "$temperatura" -gt 0 ] && [ "$temperatura" -lt 92000 ] || return 1
    if [ "${SIRCLE_REGIMEN:-ordinario}" = pausado ] && [ "$temperatura" -gt 65000 ]; then return 1; fi
    red=$(sensor_local alimentacion online) || return 1
    [ "$red" = 1 ] && return 0
    [ "$red" = 0 ] && [ "${SIRCLE_ALIMENTACION:-red}" = bateria ] || return 1
    carga_bateria=$(sensor_local bateria capacity) || return 1
    case "$carga_bateria" in ''|*[!0-9]*) return 1;; esac
    [ "$carga_bateria" -gt 15 ] && [ "$carga_bateria" -le 100 ]
}

sensor_local() {
    archivo="/run/sircle/recursos/$1"
    awk -v archivo="$archivo" -v tipo="$2" '
        $5==archivo && ($4 ~ ("/" tipo "$") || (tipo=="temp" && $4 ~ /\/temp[0-9]+_input$/)) && $6 ~ /(^|,)ro(,|$)/ && / - sysfs / {ok=1}
        END {exit !ok}' /proc/self/mountinfo || return 1
    cat "$archivo"
}

verificar_presupuesto_con_backend() {
    curl -fsS --connect-timeout 1 --max-time 2 -o /dev/null \
        -H "X-Sircle-Instancia: $instancia" http://backend:8081/_sircle/preflight-inferencia
}

degradar() {
    printf 'inferencia %s · no disponible. %s\n' "$modelo" "$1" >&2
    exit 0
}

recursos_para_cargar || degradar "${causa:-La cuota, el margen, el espacio en disco o los sensores del anfitrión no se pueden verificar.}"
instancia=$(cat /etc/hostname) || degradar 'La instancia del motor no se puede verificar.'
# El backend consulta el cgroup a través de este proxy durante el preflight.
# Las rutas hacia Ollama requieren la marca que se publica al finalizar la preparación.
nginx -c /etc/nginx/sircle.conf -g 'daemon off;' &
proxy=$!
esperas=0
until verificar_presupuesto_con_backend; do
    esperas=$((esperas + 1))
    [ "$esperas" -lt 60 ] || degradar 'El backend no pudo verificar el reparto completo. Revisa los sensores y reinicia inferencia.'
    sleep 2
done

OLLAMA_HOST=$interno OLLAMA_NO_CLOUD=1 ollama serve &
motor=$!

preparar() {
    recursos_para_cargar || return 2
    causa='el backend no puede verificar el espacio de SQLite, las cuotas o el perfil de recursos'
    verificar_presupuesto_con_backend || return 2
    causa='el servicio local no responde'
    inventario=$(curl -fsS --connect-timeout 4 --max-time 8 "$ollama_url/api/tags") || return 1
    causa='el inventario de modelos es inválido'
    local_digest=$(printf '%s' "$inventario" | jq -r --arg modelo "$modelo" '.models[] | select(.name==$modelo) | .digest') || return 1
    if [ -z "$local_digest" ]; then
        causa='el volumen no conserva 4 GiB libres después de descargar las capas del modelo fijado'
        # Exigir el espacio para descargar las capas y conservar 4 GiB libres.
        espacio_pesos "$((disco_reserva_kib + disco_modelo_kib))" || return 2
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

    causa='cambió la protección de recursos antes de cargar el modelo'
    recursos_para_cargar && verificar_presupuesto_con_backend || return 2
    causa='no se pudo verificar la carga sin generación del modelo'
    carga=$(curl -sS --fail-with-body --connect-timeout 4 --max-time 150 -H 'Content-Type: application/json' \
        -d "{\"model\":\"$modelo\",\"prompt\":\"\",\"stream\":false,\"keep_alive\":\"10m\",\"shift\":false,\"truncate\":false,\"options\":{\"num_ctx\":2048,\"num_thread\":4}}" \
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
    jq -nc --arg generacion "$identificador" --arg modelo "$modelo" --arg digest "$digest" --arg instancia "$instancia" '
        {generacion:$generacion,modelo:$modelo,digest:$digest,instancia:$instancia,carga_sin_generacion:true}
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
exit 0
