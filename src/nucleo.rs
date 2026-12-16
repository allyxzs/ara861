//! Núcleo do ARA 861 Papelaria Criativa: capa de caderno, miolo
//! pautado/pontilhado, cartão coordenado e estimativa de papel.
//! Tudo em SVG gerado à mão (unidades em milímetros), sem crates.

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub titulo: String,
    pub subtitulo: String,
    pub formato: String,   // A6 | A5 | A4 | quadrado
    pub paleta: String,    // mostarda | verde-garrafa | terracota | azul-tinta | rosa-poeira | carvao
    pub padrao: String,    // listras | pontos | xadrez | liso
    pub miolo: String,     // pautado | pontilhado | quadriculado | liso
    pub espacamento_mm: f64,
    pub paginas: u32,
    pub quantidade: u32,
    pub mensagem_cartao: String,
}

impl Default for Pedido {
    fn default() -> Self {
        Pedido {
            titulo: "Caderno de campo".into(),
            subtitulo: "anotações da estação".into(),
            formato: "A5".into(),
            paleta: "verde-garrafa".into(),
            padrao: "pontos".into(),
            miolo: "pontilhado".into(),
            espacamento_mm: 5.0,
            paginas: 96,
            quantidade: 12,
            mensagem_cartao: "Para guardar ideias com alma.".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paleta {
    pub nome: &'static str,
    pub fundo: &'static str,
    pub escura: &'static str,
    pub faixa: &'static str,
    pub detalhe: &'static str,
    pub papel: &'static str,
    pub tinta: &'static str,
}

pub fn paleta(nome: &str) -> Result<Paleta, String> {
    Ok(match nome.trim().to_lowercase().as_str() {
        "mostarda" => Paleta { nome: "mostarda", fundo: "#d9a441", escura: "#9c6f1e", faixa: "#7a4a21", detalhe: "#f6e7c8", papel: "#fdf6e3", tinta: "#4a2f10" },
        "verde-garrafa" => Paleta { nome: "verde-garrafa", fundo: "#2e5e4e", escura: "#1b3d32", faixa: "#c9a86a", detalhe: "#e8dcc0", papel: "#fdf6e3", tinta: "#22392f" },
        "terracota" => Paleta { nome: "terracota", fundo: "#b4552d", escura: "#7e3718", faixa: "#e8dcc0", detalhe: "#f2d5b8", papel: "#fdf3e3", tinta: "#4d2410" },
        "azul-tinta" => Paleta { nome: "azul-tinta", fundo: "#2c4a73", escura: "#1a2f4a", faixa: "#c96f4a", detalhe: "#dbe4ef", papel: "#f7f3e8", tinta: "#1d2c40" },
        "rosa-poeira" => Paleta { nome: "rosa-poeira", fundo: "#c48b8b", escura: "#8f5a5e", faixa: "#5e6e58", detalhe: "#f6e3da", papel: "#fdf6ee", tinta: "#4d2c2e" },
        "carvao" => Paleta { nome: "carvao", fundo: "#3a3632", escura: "#211e1b", faixa: "#c9a86a", detalhe: "#e6ddcb", papel: "#faf5ea", tinta: "#2a2724" },
        outro => return Err(format!("paleta desconhecida: {outro} (use mostarda, verde-garrafa, terracota, azul-tinta, rosa-poeira ou carvao)")),
    })
}

pub fn dimensoes(formato: &str) -> Result<(f64, f64), String> {
    Ok(match formato.trim().to_uppercase().as_str() {
        "A6" => (105.0, 148.0),
        "A5" => (148.0, 210.0),
        "A4" => (210.0, 297.0),
        "QUADRADO" => (200.0, 200.0),
        outro => return Err(format!("formato desconhecido: {outro} (use A6, A5, A4 ou quadrado)")),
    })
}

/// Margens do miolo em mm: (esquerda, direita, topo, base).
pub const MARGENS: (f64, f64, f64, f64) = (15.0, 12.0, 15.0, 12.0);
/// Cartão coordenado: A6 deitado.
pub const CARTAO: (f64, f64) = (148.0, 105.0);

#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    pub pedido: Pedido,
    pub largura_mm: f64,
    pub altura_mm: f64,
    pub paleta: Paleta,
    pub linhas: u32,
    pub colunas: u32,
    pub pontos_por_pagina: u32,
    pub folhas_miolo_por_kit: u32,
    pub area_papel_m2: f64,
    pub peso_g: f64,
    pub folhas_a4_equivalentes: u32,
    pub capa_svg: String,
    pub miolo_svg: String,
    pub cartao_svg: String,
}

pub fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&apos;")
}

pub fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Quebra texto em linhas de no máximo `max` caracteres (por palavra).
pub fn quebrar(texto: &str, max: usize) -> Vec<String> {
    let mut linhas = Vec::new();
    let mut atual = String::new();
    for palavra in texto.split_whitespace() {
        if atual.is_empty() {
            atual = palavra.to_string();
        } else if atual.chars().count() + 1 + palavra.chars().count() <= max {
            atual.push(' ');
            atual.push_str(palavra);
        } else {
            linhas.push(atual);
            atual = palavra.to_string();
        }
    }
    if !atual.is_empty() { linhas.push(atual); }
    if linhas.is_empty() { linhas.push(String::new()); }
    linhas
}

fn validar(p: &Pedido) -> Result<(), String> {
    if p.titulo.trim().is_empty() { return Err("título vazio".into()); }
    if p.titulo.chars().count() > 80 { return Err("título longo demais (máx. 80 caracteres)".into()); }
    if !matches!(p.padrao.trim().to_lowercase().as_str(), "listras" | "pontos" | "xadrez" | "liso") {
        return Err(format!("padrão desconhecido: {} (use listras, pontos, xadrez ou liso)", p.padrao));
    }
    if !matches!(p.miolo.trim().to_lowercase().as_str(), "pautado" | "pontilhado" | "quadriculado" | "liso") {
        return Err(format!("miolo desconhecido: {} (use pautado, pontilhado, quadriculado ou liso)", p.miolo));
    }
    if !(3.0..=12.0).contains(&p.espacamento_mm) {
        return Err("espaçamento fora da faixa (3 a 12 mm)".into());
    }
    if !(8..=400).contains(&p.paginas) {
        return Err("páginas fora da faixa (8 a 400)".into());
    }
    if !(1..=500).contains(&p.quantidade) {
        return Err("quantidade fora da faixa (1 a 500 kits)".into());
    }
    dimensoes(&p.formato)?;
    paleta(&p.paleta)?;
    Ok(())
}

/// Grade do miolo: (linhas, colunas) dentro das margens.
pub fn grade(p: &Pedido) -> Result<(u32, u32), String> {
    let (w, h) = dimensoes(&p.formato)?;
    let util_w = w - MARGENS.0 - MARGENS.1;
    let util_h = h - MARGENS.2 - MARGENS.3;
    let linhas = (util_h / p.espacamento_mm).floor() as u32 + 1;
    let colunas = (util_w / p.espacamento_mm).floor() as u32 + 1;
    Ok(match p.miolo.trim().to_lowercase().as_str() {
        "pautado" => (linhas, 0),
        "pontilhado" | "quadriculado" => (linhas, colunas),
        _ => (0, 0),
    })
}

fn padrao_svg(padrao: &str, w: f64, h: f64, cor: &str) -> String {
    let mut s = String::new();
    match padrao.trim().to_lowercase().as_str() {
        "pontos" => {
            let mut y = 10.0;
            let mut linha = 0;
            while y < h - 4.0 {
                let mut x = if linha % 2 == 0 { 14.0 } else { 19.0 };
                while x < w - 4.0 {
                    s.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"1.1\" fill=\"{cor}\" opacity=\"0.55\"/>\n"));
                    x += 10.0;
                }
                y += 10.0;
                linha += 1;
            }
        }
        "listras" => {
            let mut x = -h;
            while x < w {
                s.push_str(&format!("<line x1=\"{x:.1}\" y1=\"{h:.1}\" x2=\"{:.1}\" y2=\"0\" stroke=\"{cor}\" stroke-width=\"2.2\" opacity=\"0.35\"/>\n", x + h));
                x += 14.0;
            }
        }
        "xadrez" => {
            let mut x = 12.0;
            while x < w {
                s.push_str(&format!("<rect x=\"{x:.1}\" y=\"0\" width=\"7\" height=\"{h:.1}\" fill=\"{cor}\" opacity=\"0.18\"/>\n"));
                x += 14.0;
            }
            let mut y = 0.0;
            while y < h {
                s.push_str(&format!("<rect x=\"0\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"7\" fill=\"{cor}\" opacity=\"0.18\"/>\n"));
                y += 14.0;
            }
        }
        _ => {}
    }
    s
}

/// Miolo da capa (sem a tag <svg>), para reusar no gráfico.
pub fn capa_inner(p: &Pedido, pal: &Paleta, w: f64, h: f64) -> String {
    let mut s = String::new();
    s.push_str(&format!("<rect width=\"{w:.0}\" height=\"{h:.0}\" fill=\"{}\"/>\n", pal.fundo));
    s.push_str(&padrao_svg(&p.padrao, w, h, pal.detalhe));
    // lombada costurada
    s.push_str(&format!("<rect width=\"9\" height=\"{h:.0}\" fill=\"{}\"/>\n", pal.escura));
    let mut y = 8.0;
    while y < h - 4.0 {
        s.push_str(&format!("<line x1=\"4.5\" y1=\"{y:.1}\" x2=\"4.5\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.1\"/>\n", y + 4.0, pal.detalhe));
        y += 9.0;
    }
    // faixa do pé + elástico
    s.push_str(&format!("<rect y=\"{:.1}\" width=\"{w:.0}\" height=\"10\" fill=\"{}\"/>\n", h - 10.0, pal.faixa));
    s.push_str(&format!("<rect x=\"{:.1}\" width=\"2.4\" height=\"{h:.0}\" fill=\"{}\" opacity=\"0.9\"/>\n", w - 12.0, pal.escura));
    // etiqueta de papel colada, levemente torta
    let (ex, ey, ew) = (w * 0.18, h * 0.30, w * 0.64);
    let linhas = quebrar(&p.titulo, 18);
    let eh = 16.0 + linhas.len() as f64 * 10.0 + if p.subtitulo.trim().is_empty() { 0.0 } else { 9.0 };
    s.push_str(&format!("<g transform=\"rotate(-1.2 {:.1} {:.1})\">\n", ex + ew / 2.0, ey + eh / 2.0));
    s.push_str(&format!("<rect x=\"{ex:.1}\" y=\"{ey:.1}\" width=\"{ew:.1}\" height=\"{eh:.1}\" rx=\"2\" fill=\"{}\" stroke=\"{}\" stroke-width=\"0.6\"/>\n", pal.papel, pal.faixa));
    s.push_str(&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"0.35\" stroke-dasharray=\"2 1.6\"/>\n", ex + 2.5, ey + 2.5, ew - 5.0, eh - 5.0, pal.faixa));
    for (i, linha) in linhas.iter().enumerate() {
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"9.5\" fill=\"{}\">{}</text>\n",
            ex + ew / 2.0, ey + 15.0 + i as f64 * 10.0, pal.tinta, escapar_xml(linha)));
    }
    if !p.subtitulo.trim().is_empty() {
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"5.2\" fill=\"{}\">{}</text>\n",
            ex + ew / 2.0, ey + 15.0 + linhas.len() as f64 * 10.0, pal.tinta, escapar_xml(&p.subtitulo)));
    }
    s.push_str("</g>\n");
    s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"4.6\" letter-spacing=\"1.6\" fill=\"{}\">ARA 861 · PAPELARIA CRIATIVA</text>\n",
        14.0, h - 3.4, pal.papel));
    s
}

pub fn miolo_inner(p: &Pedido, pal: &Paleta, w: f64, h: f64) -> String {
    let mut s = String::new();
    s.push_str(&format!("<rect width=\"{w:.0}\" height=\"{h:.0}\" fill=\"{}\"/>\n", pal.papel));
    // furos de fichário
    for fy in [h * 0.18, h * 0.5, h * 0.82] {
        s.push_str(&format!("<circle cx=\"7\" cy=\"{fy:.1}\" r=\"2.6\" fill=\"#fff\" stroke=\"#b9a888\" stroke-width=\"0.5\"/>\n"));
    }
    let (x0, x1) = (MARGENS.0, w - MARGENS.1);
    let (y0, y1) = (MARGENS.2, h - MARGENS.3);
    let esp = p.espacamento_mm;
    match p.miolo.trim().to_lowercase().as_str() {
        "pautado" => {
            s.push_str(&format!("<line x1=\"{:.1}\" y1=\"6\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#c96f4a\" stroke-width=\"0.45\" opacity=\"0.75\"/>\n", x0 - 2.0, x0 - 2.0, h - 6.0));
            let mut y = y0;
            while y <= y1 + 0.01 {
                s.push_str(&format!("<line x1=\"{x0:.1}\" y1=\"{y:.1}\" x2=\"{x1:.1}\" y2=\"{y:.1}\" stroke=\"#9db3c4\" stroke-width=\"0.35\"/>\n"));
                y += esp;
            }
        }
        "pontilhado" => {
            let mut y = y0;
            while y <= y1 + 0.01 {
                let mut x = x0;
                while x <= x1 + 0.01 {
                    s.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"0.42\" fill=\"#8a9a8e\"/>\n"));
                    x += esp;
                }
                y += esp;
            }
        }
        "quadriculado" => {
            let mut y = y0;
            while y <= y1 + 0.01 {
                s.push_str(&format!("<line x1=\"{x0:.1}\" y1=\"{y:.1}\" x2=\"{x1:.1}\" y2=\"{y:.1}\" stroke=\"#a8bfae\" stroke-width=\"0.3\"/>\n"));
                y += esp;
            }
            let mut x = x0;
            while x <= x1 + 0.01 {
                s.push_str(&format!("<line x1=\"{x:.1}\" y1=\"{y0:.1}\" x2=\"{x:.1}\" y2=\"{y1:.1}\" stroke=\"#a8bfae\" stroke-width=\"0.3\"/>\n"));
                x += esp;
            }
        }
        _ => {}
    }
    s.push_str(&format!("<text x=\"{x0:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"4.4\" fill=\"{}\">{}</text>\n",
        h - 4.5, pal.tinta, escapar_xml(&p.titulo)));
    s
}

pub fn cartao_inner(p: &Pedido, pal: &Paleta) -> String {
    let (w, h) = CARTAO;
    let mut s = String::new();
    s.push_str(&format!("<rect width=\"{w:.0}\" height=\"{h:.0}\" fill=\"{}\"/>\n", pal.papel));
    s.push_str(&format!("<rect width=\"{w:.0}\" height=\"14\" fill=\"{}\"/>\n", pal.fundo));
    s.push_str(&padrao_svg(&p.padrao, w, 14.0, pal.detalhe));
    s.push_str(&format!("<rect y=\"{:.0}\" width=\"{w:.0}\" height=\"6\" fill=\"{}\"/>\n", h - 6.0, pal.faixa));
    s.push_str(&format!("<text x=\"{:.0}\" y=\"10\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"6.4\" letter-spacing=\"1.2\" fill=\"{}\">{}</text>\n",
        w / 2.0, pal.papel, escapar_xml(&p.titulo.to_uppercase())));
    let linhas = quebrar(&p.mensagem_cartao, 34);
    for (i, linha) in linhas.iter().enumerate() {
        s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"7\" fill=\"{}\">{}</text>\n",
            w / 2.0, 44.0 + i as f64 * 10.0, pal.tinta, escapar_xml(linha)));
    }
    // selinho no canto
    s.push_str(&format!("<g transform=\"rotate(4 132 88)\"><rect x=\"122\" y=\"78\" width=\"20\" height=\"20\" fill=\"{}\" stroke=\"{}\" stroke-dasharray=\"1.6 1.2\"/><text x=\"132\" y=\"91\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"7\" fill=\"{}\">861</text></g>\n",
        pal.detalhe, pal.faixa, pal.tinta));
    s
}

fn envolver(w: f64, h: f64, inner: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}mm\" height=\"{h:.0}mm\" viewBox=\"0 0 {w:.0} {h:.0}\">\n{inner}</svg>\n")
}

pub fn montar(p: &Pedido) -> Result<Kit, String> {
    validar(p)?;
    let (w, h) = dimensoes(&p.formato)?;
    let pal = paleta(&p.paleta)?;
    let (linhas, colunas) = grade(p)?;
    let pontos = if p.miolo.trim().eq_ignore_ascii_case("pontilhado") { linhas * colunas } else { 0 };
    // folha dobrada rende 4 páginas
    let folhas_miolo = p.paginas.div_ceil(4);
    let area_pagina = w * h / 1_000_000.0; // m²
    let area_cartao = CARTAO.0 * CARTAO.1 / 1_000_000.0;
    // por kit: miolo impresso frente/verso, 1 folha de capa, 1 cartão
    let area_kit = p.paginas as f64 / 2.0 * area_pagina + area_pagina + area_cartao;
    let area_total = area_kit * p.quantidade as f64;
    // gramaturas assumidas: miolo 90, capa 300, cartão 250 g/m²
    let peso_kit = p.paginas as f64 / 2.0 * area_pagina * 90.0
        + area_pagina * 300.0 + area_cartao * 250.0;
    Ok(Kit {
        pedido: p.clone(),
        largura_mm: w,
        altura_mm: h,
        paleta: pal,
        linhas,
        colunas,
        pontos_por_pagina: pontos,
        folhas_miolo_por_kit: folhas_miolo,
        area_papel_m2: area_total,
        peso_g: peso_kit * p.quantidade as f64,
        folhas_a4_equivalentes: (area_total / 0.06237).ceil() as u32,
        capa_svg: envolver(w, h, &capa_inner(p, &pal, w, h)),
        miolo_svg: envolver(w, h, &miolo_inner(p, &pal, w, h)),
        cartao_svg: envolver(CARTAO.0, CARTAO.1, &cartao_inner(p, &pal)),
    })
}

pub fn demo() -> Kit {
    montar(&Pedido::default()).expect("demo válida")
}

pub fn kit_json(k: &Kit) -> String {
    let p = &k.pedido;
    format!(
        "{{\"titulo\":\"{}\",\"subtitulo\":\"{}\",\"formato\":\"{}\",\"largura_mm\":{:.0},\"altura_mm\":{:.0},\"paleta\":\"{}\",\"padrao\":\"{}\",\"miolo\":\"{}\",\"espacamento_mm\":{},\"paginas\":{},\"quantidade\":{},\"linhas\":{},\"colunas\":{},\"pontos_por_pagina\":{},\"folhas_miolo_por_kit\":{},\"area_papel_m2\":{:.3},\"peso_g\":{:.0},\"folhas_a4_equivalentes\":{},\"mensagem_cartao\":\"{}\",\"capa_svg\":\"{}\",\"miolo_svg\":\"{}\",\"cartao_svg\":\"{}\"}}",
        escapar_json(&p.titulo), escapar_json(&p.subtitulo), escapar_json(&p.formato),
        k.largura_mm, k.altura_mm, k.paleta.nome, escapar_json(&p.padrao),
        escapar_json(&p.miolo), p.espacamento_mm, p.paginas, p.quantidade,
        k.linhas, k.colunas, k.pontos_por_pagina, k.folhas_miolo_por_kit,
        k.area_papel_m2, k.peso_g, k.folhas_a4_equivalentes,
        escapar_json(&p.mensagem_cartao),
        escapar_json(&k.capa_svg), escapar_json(&k.miolo_svg), escapar_json(&k.cartao_svg),
    )
}

/// Extrai um campo texto de JSON simples, com escapes \" \\ \n \uXXXX.
pub fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.strip_prefix('"')?.chars();
    let mut out = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(n)?);
                }
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
}

pub fn extrair_numero(corpo: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let num: String = resto.chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+'))
        .collect();
    num.parse().ok()
}

pub fn pedido_de_json(corpo: &str) -> Pedido {
    let d = Pedido::default();
    Pedido {
        titulo: extrair_texto(corpo, "titulo").unwrap_or(d.titulo),
        subtitulo: extrair_texto(corpo, "subtitulo").unwrap_or(d.subtitulo),
        formato: extrair_texto(corpo, "formato").unwrap_or(d.formato),
        paleta: extrair_texto(corpo, "paleta").unwrap_or(d.paleta),
        padrao: extrair_texto(corpo, "padrao").unwrap_or(d.padrao),
        miolo: extrair_texto(corpo, "miolo").unwrap_or(d.miolo),
        espacamento_mm: extrair_numero(corpo, "espacamento_mm").unwrap_or(d.espacamento_mm),
        paginas: extrair_numero(corpo, "paginas").map(|n| n as u32).unwrap_or(d.paginas),
        quantidade: extrair_numero(corpo, "quantidade").map(|n| n as u32).unwrap_or(d.quantidade),
        mensagem_cartao: extrair_texto(corpo, "mensagem_cartao").unwrap_or(d.mensagem_cartao),
    }
}
