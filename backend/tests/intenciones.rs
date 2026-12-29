use sircle::modules::entrevista::intenciones::{Decision, PerfilLinguistico, Regla};

fn perfil_sintetico() -> PerfilLinguistico {
    let reglas = [
        Regla {
            intencion:"estado".into(), hecho:"hecho-estado-ensayo".into(),
            variantes:["cómo está", "cómo se siente", "cómo se encuentra hoy", "cmo está"]
                .into_iter().map(str::to_owned).collect(),
        },
        Regla {
            intencion:"inicio".into(), hecho:"hecho-inicio-ensayo".into(),
            variantes:["desde cuándo le falta el aire","cuándo empezó la disnea"]
                .into_iter().map(str::to_owned).collect(),
        },
    ];
    PerfilLinguistico::compilar(reglas).unwrap()
}

#[test]
fn reconoce_variantes_aprobadas_por_sentido_completo() {
    let perfil = perfil_sintetico();
    for texto in ["¿CÓMO ESTÁ?", " Cómo se siente  ", "¿Cómo se encuentra hoy?", "¿Cmo está?"] {
        assert!(matches!(perfil.clasificar(texto), Decision::Rapida { intencion, hecho }
            if intencion=="estado" && hecho=="hecho-estado-ensayo"), "{texto}");
    }
    for texto in ["¿Desde cuándo le falta el aire?", "¿Cuándo empezó la disnea?"] {
        assert!(matches!(perfil.clasificar(texto), Decision::Rapida { intencion, .. } if intencion=="inicio"));
    }
}

#[test]
fn no_acorta_una_pregunta_editada_ni_borra_polaridad_tiempo_o_sujeto() {
    let perfil = perfil_sintetico();
    for texto in [
        "¿Cómo estaba ayer?", "¿No le falta el aire?", "¿Cómo se siente su hermana?",
        "¿Cómo está y qué tratamiento tomó?", "¿Todavía le falta el aire?",
        "¿Desde cuándo no le falta el aire?", "¿Empezó la disnea hace cuatro horas?",
        "¿Cómo está: mejor que antes?", "¿Cómo se encuentra hoy, y ayer?", "¿Como esta?",
    ] {
        assert!(!matches!(perfil.clasificar(texto), Decision::Rapida { .. }), "{texto}");
    }
    assert!(matches!(perfil.clasificar("¿Y eso?"), Decision::Contextual(_)));
    assert!(matches!(perfil.clasificar("¿Cómo?"), Decision::Aclarar));
    assert!(!matches!(perfil.clasificar("¿Qué número tiene la sala?"), Decision::Rapida { .. }));
}

#[test]
fn una_variante_compartida_entre_intenciones_impide_preparar_el_perfil() {
    let reglas = ["a","b"].map(|id| Regla {
        intencion:id.into(), hecho:id.into(), variantes:vec!["¿Cuándo empezó?".into()],
    });
    assert!(PerfilLinguistico::compilar(reglas).is_err());
}

#[test]
fn un_examen_reservado_solo_se_reconoce_en_su_perfil_revisado() {
    let mut perfil = perfil_sintetico();
    let enunciado = "¿Cuál es el resultado del ECG?";
    assert!(matches!(perfil.clasificar(enunciado), Decision::Contextual(_)));
    perfil.reservar_examenes([enunciado]).unwrap();
    assert_eq!(perfil.clasificar(enunciado), Decision::ExamenReservado);
    assert!(perfil.reservar_examenes(["Cómo se siente"]).is_err());
}
