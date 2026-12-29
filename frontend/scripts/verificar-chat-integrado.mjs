import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright-core";
import { modoM02, verificarChatM02 } from "./controles-entrevista-m02.mjs";

const sitio = new URL(process.env.SIRCLE_URL ?? process.env.SIRCLE_MODULO01_URL ?? "http://127.0.0.1:8080");
assert.equal(sitio.protocol, "http:");
assert.equal(sitio.hostname, "127.0.0.1");
const navegador = await chromium.launch({ executablePath: process.env.SIRCLE_CHROMIUM });
try {
  const resumen = await verificarChatM02(navegador, sitio.origin, modoM02());
  const destino = process.argv[2];
  if (destino) {
    await mkdir(destino, { recursive: true });
    await writeFile(resolve(destino, "intercambio-m02.json"), JSON.stringify(resumen, null, 2) + "\n");
  }
  console.log(JSON.stringify(resumen));
} finally {
  await navegador.close();
}
