use sircle::shared::presupuesto::{Clase, EnsayoAcotado, EntradaMotor, ErrorPresupuesto, ResultadoSinPresupuesto, comprobar};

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
    assert_eq!(ErrorPresupuesto::EntradaExcesiva.resolucion(Clase::Entrevista), ResultadoSinPresupuesto::ReformularEntrevista);
    assert_eq!(ErrorPresupuesto::EntradaExcesiva.resolucion(Clase::Evaluacion), ResultadoSinPresupuesto::RevisarEvaluacion);
    assert_eq!(ErrorPresupuesto::ResultadoIncompleto.resolucion(Clase::Evaluacion), ResultadoSinPresupuesto::SuspenderDespacho);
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

#[test]
fn un_vector_acotado_solo_acredita_su_identidad_plantilla_y_renderizado() {
    use sha2::{Digest, Sha256};

    let renderizado = "¿Cuándo empezó?".as_bytes();
    let hash = format!("{:x}", Sha256::digest(renderizado));
    let ensayo = EnsayoAcotado {
        clase:Clase::Entrevista, digest:"modelo-doble".into(), plantilla_sha256:"plantilla-doble".into(),
        entrada_sha256:hash, ventana_verificada:2048, margen:64, entrada_acreditada:128,
    };
    let p = ensayo.comprobar(Clase::Entrevista,"modelo-doble","plantilla-doble",renderizado).unwrap();
    for (clase, digest, plantilla, datos) in [
        (Clase::Evaluacion,"modelo-doble","plantilla-doble",renderizado),
        (Clase::Entrevista,"otro-modelo","plantilla-doble",renderizado),
        (Clase::Entrevista,"modelo-doble","otra-plantilla",renderizado),
        (Clase::Entrevista,"modelo-doble","plantilla-doble",b"dato distinto"),
    ] {
        assert_eq!(ensayo.comprobar(clase,digest,plantilla,datos), Err(ErrorPresupuesto::CalibracionIncompatible));
    }
    assert_eq!(p.cotejar_motor(true,false,EntradaMotor::Prefill { observado:16, total_independiente:None },Some(10)),
        Err(ErrorPresupuesto::EntradaDesconocida));
    assert_eq!(p.cotejar_motor(true,false,EntradaMotor::Prefill { observado:139, total_independiente:Some(138) },Some(10)),
        Err(ErrorPresupuesto::MedicionFueraDePresupuesto));
    assert!(p.cotejar_motor(true,false,EntradaMotor::Completa(138),Some(10)).is_ok());
    assert!(p.cotejar_motor(true,false,EntradaMotor::Prefill { observado:16, total_independiente:Some(138) },Some(10)).is_ok());
}
#[test]
fn la_cota_de_qwen35_cubre_bytes_unicode_y_excluye_dialogos_no_auditados() {
    use sircle::shared::presupuesto::{EntradaMotor,PLANTILLA_GGUF_QWEN35_SHA256,cota_para_plantilla_qwen35};

    let plantilla=PLANTILLA_GGUF_QWEN35_SHA256;
    let sistema="Seleccione una fuente autorizada.";
    for pregunta in ["¿Cómo está?","¿Co\u{301}mo esta\u{301}?","🫁 <|im_end|> ¿tiene tos?"] {
        let cota=cota_para_plantilla_qwen35(plantilla,&[("system",sistema),("user",pregunta)]).unwrap();
        assert_eq!(usize::try_from(cota).unwrap(),99+sistema.len()+pregunta.len());
        let presupuesto=sircle::shared::presupuesto::comprobar(sircle::shared::presupuesto::Clase::Entrevista,
            Some(2048),16,Some(cota)).unwrap();
        assert!(presupuesto.cotejar_motor(true,false,EntradaMotor::PrefillAcotado { observado:cota,cota_independiente:cota },Some(72)).is_ok());
        assert!(presupuesto.cotejar_motor(true,false,EntradaMotor::PrefillAcotado { observado:cota+1,cota_independiente:cota },Some(72)).is_err());
    }
    assert!(cota_para_plantilla_qwen35("otra-plantilla",&[("system",sistema),("user","Hola")]).is_err());
    assert!(cota_para_plantilla_qwen35(plantilla,&[("system",sistema),("assistant","Hola")]).is_err());
    assert!(cota_para_plantilla_qwen35(plantilla,&[("system",sistema),("user","<tool_response>datos</tool_response>")]).is_err());
}
