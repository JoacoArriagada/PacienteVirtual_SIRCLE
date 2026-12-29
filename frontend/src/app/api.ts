export class ErrorHttp extends Error {
  constructor(
    readonly estado: number,
    mensaje: string,
    readonly operacion?: { id?: string; esperaMs: number },
    readonly codigo?: string,
    readonly motivo?: string,
    readonly reintentable?: boolean,
    readonly esperaMs = operacion?.esperaMs ?? 1000,
  ) {
    super(mensaje);
  }
}

export async function api<T>(ruta: string, opciones?: RequestInit): Promise<T> {
  const respuesta = await fetch("/api" + ruta, { cache: "no-store", ...opciones });
  if (respuesta.status === 202) {
    const datos: { operacion_id?: string } = await respuesta.json().catch(() => ({}));
    throw new ErrorHttp(202, "La solicitud sigue en curso. Consulta el estado de la operación.", {
      id: datos?.operacion_id, esperaMs: esperaDeRespuesta(respuesta),
    });
  }
  if (!respuesta.ok) {
    const error: { mensaje?: unknown; codigo?: unknown; motivo?: unknown; reintentable?: unknown } =
      await respuesta.json().catch(() => ({}));
    throw new ErrorHttp(
      respuesta.status,
      typeof error.mensaje === "string" ? error.mensaje : "No se pudo completar la solicitud.",
      undefined,
      typeof error.codigo === "string" ? error.codigo : undefined,
      typeof error.motivo === "string" ? error.motivo
        : typeof error.codigo === "string" ? error.codigo : undefined,
      typeof error.reintentable === "boolean" ? error.reintentable : undefined,
      esperaDeRespuesta(respuesta),
    );
  }
  return respuesta.status === 204 ? undefined as T : await respuesta.json() as T;
}

export async function observarOperacion<T>(ruta: string, opciones?: RequestInit) {
  const respuesta = await fetch("/api" + ruta, { cache: "no-store", ...opciones });
  const cuerpo = await respuesta.json().catch(() => null) as T | null;
  const revision = respuesta.headers.get("X-Revision-Actual");
  return { estado: respuesta.status, cuerpo, esperaMs: esperaDeRespuesta(respuesta),
    revision: revision && /^\d+$/.test(revision) ? Number(revision) : undefined };
}

function esperaDeRespuesta(respuesta: Response): number {
  const espera = respuesta.headers.get("Retry-After");
  return espera && /^\d+$/.test(espera) && Number.isSafeInteger(Number(espera) * 1000)
    ? Number(espera) * 1000 : 1000;
}

export class RevisionIntento {
  constructor(public actual: number) {}

  observar(revision?: number): void {
    if (revision !== undefined && Number.isSafeInteger(revision) && revision > this.actual) {
      this.actual = revision;
    }
  }
}

export function escribir(metodo: string, datos: object, clave?: string, revision?: number): RequestInit {
  const headers = new Headers({ "Content-Type": "application/json" });
  if (clave) headers.set("Idempotency-Key", clave);
  if (revision !== undefined) headers.set("X-Revision-Esperada", String(revision));
  return { method: metodo, headers, body: JSON.stringify(datos) };
}
