#!/bin/sh
set -eu

evidence_dir=${1:?Indica el directorio de capturas}
npm run build:ejemplo
node scripts/dev-ejemplo.mjs > "$evidence_dir/servidor.log" 2>&1 &
server_pid=$!
cleanup() {
  kill "$server_pid" 2>/dev/null || true
  wait "$server_pid" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

ready=false
attempt=0
while [ "$attempt" -lt 40 ]; do
  if curl -fsS http://127.0.0.1:4173/ >/dev/null; then
    ready=true
    break
  fi
  attempt=$((attempt + 1))
  sleep 0.25
done
if [ "$ready" != true ]; then
  printf '%s\n' 'El servidor local no quedó disponible en 127.0.0.1:4173' >&2
  exit 1
fi
node scripts/verificar-brazalete.mjs "$evidence_dir" > "$evidence_dir/.salida-temporal.json"
node --input-type=module -e '
import { readFile, writeFile } from "node:fs/promises";
const [source, destination] = process.argv.slice(1);
const result = JSON.parse(await readFile(source, "utf8"));
const sanitized = {
  resultado: "aprobado",
  navegador: result.navegador,
  backend: result.backend,
  resolucion: result.resolucion,
  escala: result.escala,
  lectura: { valor: result.lectura.valor, unidad: result.lectura.unidad },
  primer_registro: result.primerRegistro,
  segundo_registro: result.segundoRegistro,
  controles_teclado: result.teclado,
  solicitudes_api: result.solicitudesApi.length
};
await writeFile(destination, JSON.stringify(sanitized, null, 2) + "\n");
' "$evidence_dir/.salida-temporal.json" "$evidence_dir/resultados-teclado.json"
rm "$evidence_dir/.salida-temporal.json"
