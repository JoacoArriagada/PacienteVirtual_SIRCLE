export function textoDemora(llegadaVerificada: boolean, avisoTardio: boolean): string | undefined {
  if (!avisoTardio) return undefined;
  return llegadaVerificada
    ? " · Fuera de plazo"
    : " · Demora posible (recepción aproximada)";
}
