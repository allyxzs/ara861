use ara861::{grafico, nucleo, web};

#[test]
fn formatos_e_paletas() {
    assert_eq!(nucleo::dimensoes("A5").unwrap(), (148.0, 210.0));
    assert_eq!(nucleo::dimensoes("a4").unwrap(), (210.0, 297.0));
    assert_eq!(nucleo::dimensoes("quadrado").unwrap(), (200.0, 200.0));
    assert!(nucleo::dimensoes("B5").is_err());
    assert_eq!(nucleo::paleta("terracota").unwrap().fundo, "#b4552d");
    assert!(nucleo::paleta("neon").is_err());
}

#[test]
fn grade_pontilhada_a5() {
    // A5: útil 121×183 mm; a 5 mm → 37 linhas × 25 colunas
    let (linhas, colunas) = nucleo::grade(&nucleo::Pedido::default()).unwrap();
    assert_eq!((linhas, colunas), (37, 25));
    let k = nucleo::demo();
    assert_eq!(k.pontos_por_pagina, 925);
}

#[test]
fn grade_pautada_e_lisa() {
    let mut p = nucleo::Pedido::default();
    p.miolo = "pautado".into();
    p.espacamento_mm = 7.0;
    assert_eq!(nucleo::grade(&p).unwrap(), (27, 0)); // floor(183/7)+1
    p.miolo = "liso".into();
    assert_eq!(nucleo::grade(&p).unwrap(), (0, 0));
    assert_eq!(nucleo::montar(&p).unwrap().pontos_por_pagina, 0);
}

#[test]
fn demo_valores_fixos() {
    let k = nucleo::demo();
    assert_eq!(k.pedido.titulo, "Caderno de campo");
    assert_eq!(k.folhas_miolo_por_kit, 24); // 96 páginas / 4
    assert_eq!(k.pedido.quantidade, 12);
    // área: 12 × (48×0,03108 + 0,03108 + 0,01554) ≈ 18,46 m²
    assert!((k.area_papel_m2 - 18.46).abs() < 0.01, "{}", k.area_papel_m2);
    assert_eq!(k.folhas_a4_equivalentes, 296);
    assert!(k.peso_g > 1700.0 && k.peso_g < 1850.0, "{}", k.peso_g);
}

#[test]
fn estimativa_escala_com_quantidade() {
    let mut p = nucleo::Pedido::default();
    p.quantidade = 1;
    let um = nucleo::montar(&p).unwrap();
    p.quantidade = 10;
    let dez = nucleo::montar(&p).unwrap();
    assert!((dez.area_papel_m2 - um.area_papel_m2 * 10.0).abs() < 1e-9);
    assert!((dez.peso_g - um.peso_g * 10.0).abs() < 1e-9);
}

#[test]
fn capa_svg_contem_titulo_e_paleta() {
    let k = nucleo::demo();
    assert!(k.capa_svg.starts_with("<svg"));
    assert!(k.capa_svg.contains("Caderno de campo"));
    assert!(k.capa_svg.contains("#2e5e4e")); // verde-garrafa
    assert!(k.capa_svg.contains("viewBox=\"0 0 148 210\""));
    // cartão coordenado usa a mesma paleta e a mensagem
    assert!(k.cartao_svg.contains("#2e5e4e"));
    assert!(k.cartao_svg.contains("Para guardar ideias com alma."));
    assert!(k.cartao_svg.contains("viewBox=\"0 0 148 105\""));
}

#[test]
fn miolo_svg_tem_os_pontos_contados() {
    let k = nucleo::demo();
    // 925 pontos da grade + 3 furos de fichário
    assert_eq!(k.miolo_svg.matches("<circle").count(), 925 + 3);
}

#[test]
fn titulo_com_caracteres_especiais_e_escapado() {
    let mut p = nucleo::Pedido::default();
    p.titulo = "Pão & <manteiga>".into();
    let k = nucleo::montar(&p).unwrap();
    assert!(k.capa_svg.contains("Pão &amp; &lt;manteiga&gt;"));
    assert!(!k.capa_svg.contains("<manteiga>"));
    let json = nucleo::kit_json(&k);
    assert!(json.contains("\\\"")); // aspas dos SVGs escapadas no JSON
}

#[test]
fn parametros_invalidos() {
    let mut p = nucleo::Pedido::default();
    p.espacamento_mm = 2.0;
    assert!(nucleo::montar(&p).is_err());
    p = nucleo::Pedido::default();
    p.paginas = 4;
    assert!(nucleo::montar(&p).is_err());
    p = nucleo::Pedido::default();
    p.miolo = "espiral".into();
    assert!(nucleo::montar(&p).is_err());
    p = nucleo::Pedido::default();
    p.titulo = "  ".into();
    assert!(nucleo::montar(&p).is_err());
}

#[test]
fn pedido_de_json_com_escapes() {
    let p = nucleo::pedido_de_json(
        "{\"titulo\":\"Diário \\\"secreto\\\"\",\"formato\":\"A6\",\"paleta\":\"mostarda\",\"espacamento_mm\":6.5,\"paginas\":64,\"quantidade\":3}");
    assert_eq!(p.titulo, "Diário \"secreto\"");
    assert_eq!(p.formato, "A6");
    assert_eq!(p.espacamento_mm, 6.5);
    assert_eq!(p.paginas, 64);
    let k = nucleo::montar(&p).unwrap();
    assert_eq!((k.largura_mm, k.altura_mm), (105.0, 148.0));
    // campos ausentes caem no padrão
    assert_eq!(p.miolo, "pontilhado");
}

#[test]
fn quebrar_texto_respeita_limite() {
    let linhas = nucleo::quebrar("um dois três quatro cinco", 9);
    assert!(linhas.iter().all(|l| l.chars().count() <= 9));
    assert_eq!(linhas.join(" "), "um dois três quatro cinco");
}

#[test]
fn kit_deterministico() {
    let a = nucleo::demo();
    let b = nucleo::demo();
    assert_eq!(a.capa_svg, b.capa_svg);
    assert_eq!(a.miolo_svg, b.miolo_svg);
    assert_eq!(nucleo::kit_json(&a), nucleo::kit_json(&b));
}

#[test]
fn grafico_deterministico() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("kit coordenado da demo"));
    assert!(svg.contains("925 pontos/página"));
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara861\",\"porta\":8610}");
    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("PAPELARIA CRIATIVA"));
    assert!(corpo.contains("gaveta"));
    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"pontos_por_pagina\":925"));
    let (status, _, corpo) = web::tratar("POST", "/api/kit",
        "{\"titulo\":\"Receitas da vó\",\"paleta\":\"terracota\",\"miolo\":\"pautado\",\"espacamento_mm\":7}");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"paleta\":\"terracota\""));
    assert!(corpo.contains("\"linhas\":27"));
    let (status, _, _) = web::tratar("POST", "/api/kit", "{\"paleta\":\"neon\"}");
    assert_eq!(status, 400);
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
