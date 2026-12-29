const accionesSeguras: Record<string, string> = {
  base_no_disponible: "La base de la práctica no se pudo verificar. No confirmes ni reenvíes cambios hasta que SQLite vuelva a estar disponible.",
  sensores_sin_verificar: "No se pudieron verificar los sensores de recursos. Mantén la inferencia protegida y revisa su configuración.",
  margen_ram: "El equipo no conserva el margen de memoria requerido. Libera cargas ajenas y vuelve a comprobar el perfil antes de iniciar inferencia.",
  temperatura: "La temperatura supera el límite de protección. Deja que el equipo se enfríe y espera a que se verifique de nuevo.",
  alimentacion: "La alimentación quedó fuera del perfil seleccionado. Restablece la fuente prevista antes de reanudar inferencia.",
  intercambio_u_oom: "Se detectó intercambio u OOM. Conserva el despacho suspendido y revisa los registros antes de reanudar.",
  presion_memoria: "La presión de memoria se mantuvo alta. Reduce las cargas ajenas y espera dos lecturas nuevas dentro de los límites.",
  cuota_inferencia: "La inferencia alcanzó el límite de cuota en dos lecturas. Reduce la carga y espera dos lecturas nuevas bajo el umbral.",
  espera_termica: "El perfil pausado requiere que la temperatura baje a 65 °C o menos antes del próximo despacho.",
  calibracion_pendiente: "El coste o presupuesto del motor aún no está verificado. Continúa con las operaciones que no requieren inferencia.",
  recalibracion_requerida: "El servicio superó la cota congelada. No se abrirán nuevas inferencias hasta verificar una calibración nueva.",
  conciliacion_pendiente: "Una ejecución anterior puede seguir activa o ser incierta. Consulta y concilia su fin antes de volver a enviar.",
  ensayo_restringido: "El motor está reservado a un ensayo autorizado. La inferencia ordinaria se reanudará al liberar esa reserva.",
  proteccion_activa: "La protección está activa. Resuelve su causa y verifica motor y tomas antes de reintentar.",
  motor_no_verificado: "El motor no confirmó su identidad y digest. Espera una verificación válida antes de reintentar.",
};

export function accionSeguraDisponibilidad(motivo: string, avisoMotor?: string): string {
  if (motivo === "motor_no_verificado" && avisoMotor) return avisoMotor;
  return accionesSeguras[motivo] ?? "El despacho está protegido. Continúa solo con las operaciones disponibles y consulta el estado antes de reintentar.";
}

export function textoEstadoPublico(practicaDisponible: boolean, motivo: string, avisoMotor?: string): string {
  const accion = accionSeguraDisponibilidad(motivo, avisoMotor);
  return accion + (practicaDisponible
    ? " Puedes continuar con las actividades disponibles."
    : " No envíes cambios hasta confirmar la recuperación de la base.");
}

export function inferenciaDisponible(practicaDisponible: boolean, despachoDisponible: boolean | undefined): boolean {
  return practicaDisponible && despachoDisponible === true;
}
