"""Identifica la plantilla y el alfabeto BPE del prefijo GGUF de Qwen fijado."""

import argparse
import hashlib
import json
import struct
from pathlib import Path


MANIFIESTO_SHA256 = "d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04"
PLANTILLA_SHA256 = "a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715"
FORMATOS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}


def huella(contenido):
    return hashlib.sha256(contenido).hexdigest()


class Prefijo:
    def __init__(self, datos):
        self.datos = datos
        self.offset = 0

    def leer(self, tamano):
        fin = self.offset + tamano
        if fin > len(self.datos):
            raise ValueError("Prefijo GGUF incompleto")
        tramo = self.datos[self.offset:fin]
        self.offset = fin
        return tramo

    def valor(self, tipo):
        if tipo == 8:
            return self.leer(self.valor(10)).decode("utf-8")
        if tipo == 9:
            subtipo, cantidad = self.valor(4), self.valor(10)
            if subtipo == 9 or cantidad > 1_000_000:
                raise ValueError("Arreglo GGUF fuera de rango")
            return [self.valor(subtipo) for _ in range(cantidad)]
        formato = "<" + FORMATOS[tipo]
        return struct.unpack(formato, self.leer(struct.calcsize(formato)))[0]

    def metadatos(self):
        if self.leer(4) != b"GGUF" or self.valor(4) != 3:
            raise ValueError("Encabezado GGUF no admitido")
        self.valor(10)  # Número de tensores. No se leen sus pesos.
        cantidad = self.valor(10)
        if cantidad > 1_000:
            raise ValueError("Cantidad de campos fuera de rango")
        resultado = {}
        for _ in range(cantidad):
            clave = self.valor(8)
            if clave in resultado:
                raise ValueError(f"Campo repetido: {clave}")
            resultado[clave] = self.valor(self.valor(4))
        return resultado


def alfabeto_gpt2():
    directos = set(range(33, 127)) | set(range(161, 173)) | set(range(174, 256))
    adicionales = 256 - len(directos)
    return {chr(i) for i in directos | set(range(256, 256 + adicionales))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifiesto", type=Path)
    parser.add_argument("prefijo", type=Path)
    argumentos = parser.parse_args()
    manifiesto = argumentos.manifiesto.read_bytes()
    if huella(manifiesto) != MANIFIESTO_SHA256:
        raise ValueError("El manifiesto no es el fijado")
    with argumentos.prefijo.open("rb") as entrada:
        datos = entrada.read(32 * 1024 ** 2 + 1)
    if len(datos) > 32 * 1024 ** 2:
        raise ValueError("Usa únicamente el prefijo de metadatos")
    lectura = Prefijo(datos)
    campos = lectura.metadatos()
    vocabulario = campos["tokenizer.ggml.tokens"]
    tipos = campos["tokenizer.ggml.token_type"]
    plantilla = campos["tokenizer.chat_template"].encode("utf-8")
    if campos["general.architecture"] != "qwen35" or campos["tokenizer.ggml.model"] != "gpt2" or campos["tokenizer.ggml.pre"] != "qwen35":
        raise ValueError("El modelo o pretokenizador no coincide")
    if huella(plantilla) != PLANTILLA_SHA256 or campos["tokenizer.ggml.add_bos_token"]:
        raise ValueError("La plantilla o los especiales no coinciden")
    presentes = alfabeto_gpt2() & {token for token, tipo in zip(vocabulario, tipos, strict=True) if tipo == 1}
    if len(presentes) != 256:
        raise ValueError("No están cubiertos todos los bytes de entrada")
    capas = json.loads(manifiesto)["layers"]
    print(json.dumps({"manifiesto_sha256": MANIFIESTO_SHA256, "prefijo_sha256": huella(datos),
                      "capa_modelo": next(c["digest"] for c in capas if c["mediaType"].endswith(".model")),
                      "plantilla_gguf_sha256": huella(plantilla), "metadatos_bytes": lectura.offset,
                      "modelo": "gpt2", "pretokenizador": "qwen35", "bytes_cubiertos": len(presentes),
                      "tokens_vocabulario": len(vocabulario), "fusiones": len(campos["tokenizer.ggml.merges"]),
                      "ventana_declarada": campos["qwen35.context_length"], "ventana_efectiva_motor": None}, indent=2))


if __name__ == "__main__":
    main()
