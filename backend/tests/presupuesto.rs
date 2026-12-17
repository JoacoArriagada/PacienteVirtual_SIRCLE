use sircle::shared::presupuesto::{Clase, ErrorPresupuesto, comprobar};

#[test]
fn aplica_reserva_y_margen_al_limite_efectivo_en_ambas_clases() {
    for (clase, ventana, salida) in [(Clase::Entrevista, 2048, 72), (Clase::Evaluacion, 4096, 1400)] {
        let margen = 64;
        for efectiva in [ventana - 16, ventana, ventana + 16] {
            let limite = efectiva.min(ventana) - margen - salida;
            assert!(comprobar(clase, Some(efectiva), margen, Some(limite - 1)).is_ok());
            let justo = comprobar(clase, Some(efectiva), margen, Some(limite)).unwrap();
            assert_eq!(justo.salida(), salida);
            assert_eq!(justo.ventana(), efectiva.min(ventana));
            assert_eq!(comprobar(clase, Some(efectiva), margen, Some(limite + 1)),
                Err(ErrorPresupuesto::EntradaExcesiva));
        }
        assert_eq!(comprobar(clase, Some(ventana), margen, None), Err(ErrorPresupuesto::EntradaDesconocida));
        assert_eq!(comprobar(clase, None, margen, Some(1)), Err(ErrorPresupuesto::VentanaDesconocida));
        assert_eq!(comprobar(clase, Some(0), margen, Some(1)), Err(ErrorPresupuesto::VentanaDesconocida));
        assert_eq!(comprobar(clase, Some(salida), margen, Some(1)), Err(ErrorPresupuesto::EntradaExcesiva));
        assert_eq!(comprobar(clase, Some(ventana), margen, Some(u32::MAX)), Err(ErrorPresupuesto::EntradaExcesiva));
    }
}

#[test]
fn rechaza_resultados_recortados_incompletos_o_sin_total_verificable() {
    for clase in [Clase::Entrevista, Clase::Evaluacion] {
        let p = comprobar(clase, Some(2048), 64, Some(200)).unwrap();
        assert!(p.comprobar_resultado(true, false, Some(264), Some(p.salida())).is_ok());
        for (completo, recorte) in [(false, false), (true, true)] {
            assert_eq!(p.comprobar_resultado(completo, recorte, Some(200), Some(1)),
                Err(ErrorPresupuesto::ResultadoIncompleto));
        }
        assert_eq!(p.comprobar_resultado(true, false, None, Some(1)), Err(ErrorPresupuesto::EntradaDesconocida));
        assert_eq!(p.comprobar_resultado(true, false, Some(265), Some(1)),
            Err(ErrorPresupuesto::MedicionFueraDePresupuesto));
        assert_eq!(p.comprobar_resultado(true, false, Some(200), Some(p.salida() + 1)),
            Err(ErrorPresupuesto::MedicionFueraDePresupuesto));
    }
}

#[test]
fn la_entrada_integra_el_renderizado_completo_aun_con_prefijo_reutilizado() {
    // Tokenizador de ensayo independiente: cada byte de entrada ocupa un token,
    // y el marcador de cierre cuenta como un especial adicional. No se conecta a IPC.
    let rol = "<sistema>";
    let instruccion = "Conserva la voz y no inventes datos.";
    let preguntas = ["¿Cómo empezó? 🫁", "¿Co\u{301}mo empezó?", "¿\"<fin>\"?"];
    for clase in [Clase::Entrevista, Clase::Evaluacion] {
        for pregunta in preguntas {
            let datos = serde_json::json!({"pregunta":pregunta}).to_string();
            let renderizado = format!("{rol}{instruccion}<usuario>{datos}<asistente>");
            let pleno = u32::try_from(renderizado.len()).unwrap() + 1;
            let prefijo = u32::try_from(rol.len() + instruccion.len()).unwrap();
            let margen = 64;
            let salida = match clase { Clase::Entrevista => 72, Clase::Evaluacion => 1400 };
            for prefill in [pleno, pleno - prefijo] {
                let aceptado = comprobar(clase, Some(pleno + margen + salida), margen, Some(pleno)).unwrap();
                assert_eq!(aceptado.entrada(), pleno);
                assert!(prefill <= aceptado.entrada());
                assert_eq!(comprobar(clase, Some(pleno + margen + salida - 1), margen, Some(pleno)),
                    Err(ErrorPresupuesto::EntradaExcesiva));
            }
        }
    }
}
