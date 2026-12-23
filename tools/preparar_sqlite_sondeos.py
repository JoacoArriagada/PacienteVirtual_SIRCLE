#!/usr/bin/env python3
"""Prepara una copia experimental de libsqlite3-sys; nunca edita la caché."""
import argparse
import hashlib
import shutil
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("origen", type=Path, help="Directorio de libsqlite3-sys 0.35.0")
parser.add_argument("destino", type=Path, help="Directorio nuevo para el experimento")
args = parser.parse_args()
fuente = args.origen / "sqlite3/sqlite3.c"
esperada = "c9a0b6829b81d5f1b78392181f09744c818117a725667411d517b98149fcd3be"
if hashlib.sha256(fuente.read_bytes()).hexdigest() != esperada:
    raise SystemExit("La amalgamación no coincide con libsqlite3-sys 0.35.0 fijada")
if args.destino.exists():
    raise SystemExit("El destino debe ser nuevo")
shutil.copytree(args.origen, args.destino)
archivo = args.destino / "sqlite3/sqlite3.c"
texto = archivo.read_text()
declaracion = "static int sqliteDefaultBusyCallback(\n"
apertura = "){\n#if SQLITE_OS_WIN || !defined(HAVE_NANOSLEEP) || HAVE_NANOSLEEP\n  /* This case is for systems that have support for sleeping for fractions of\n"
copia = "    memcpy(pMem->z, z, nAlloc);"
declaracion_copia = "SQLITE_PRIVATE int sqlite3VdbeMemSetStr(\n"
if any(texto.count(marca) != 1 for marca in (declaracion, apertura, copia, declaracion_copia)):
    raise SystemExit("No se encontraron las fronteras únicas de instrumentación de SQLite")
texto = texto.replace(declaracion,
    "static _Thread_local unsigned long long m02_busy_count = 0;\n"
    "unsigned long long m02_busy_take(void) { unsigned long long n = m02_busy_count; m02_busy_count = 0; return n; }\n"
    + declaracion, 1)
texto = texto.replace(apertura, "){\n  m02_busy_count++;\n" + apertura[3:], 1)
texto = texto.replace(declaracion_copia,
    "static _Thread_local unsigned long long m02_copias_count = 0;\n"
    "unsigned long long m02_copias_take(void) { unsigned long long n = m02_copias_count; m02_copias_count = 0; return n; }\n"
    + declaracion_copia, 1)
texto = texto.replace(copia, copia + "\n    m02_copias_count += (unsigned long long)nAlloc;", 1)
archivo.write_text(texto)
print("Copia preparada:", args.destino.resolve())
print("SHA-256:", hashlib.sha256(archivo.read_bytes()).hexdigest())
