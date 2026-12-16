//! Gráfico da demo: o kit coordenado (capa + miolo + cartão) lado a
//! lado sobre o balcão, gerado pelo próprio código, byte a byte.

use crate::nucleo::{capa_inner, cartao_inner, demo, escapar_xml, miolo_inner, CARTAO};

pub fn grafico_svg() -> String {
    let k = demo();
    let p = &k.pedido;
    let (largura, altura) = (920, 520);
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"));
    // balcão de madeira
    s.push_str(&format!("<rect width=\"{largura}\" height=\"{altura}\" fill=\"#4a2f18\"/>\n"));
    for i in 0..7 {
        s.push_str(&format!("<rect y=\"{}\" width=\"{largura}\" height=\"3\" fill=\"#38220f\" opacity=\"0.7\"/>\n", 70 + i * 72));
    }
    s.push_str("<text x=\"36\" y=\"44\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#f2e3c2\">ARA 861 · Papelaria Criativa — kit coordenado da demo</text>\n");
    s.push_str(&format!("<text x=\"36\" y=\"68\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"15\" fill=\"#c9a86a\">{} · {} {}×{:.0} mm · paleta {} · miolo {} de {} mm · {} páginas × {} kits</text>\n",
        escapar_xml(&p.titulo), p.formato, k.largura_mm, k.altura_mm, k.paleta.nome,
        p.miolo, p.espacamento_mm, p.paginas, p.quantidade));
    // capa (escala 1.35), miolo (1.35), cartão (1.55)
    let esc = 1.35;
    s.push_str(&format!("<g transform=\"translate(48 96) scale({esc})\">{}</g>\n", capa_inner(p, &k.paleta, k.largura_mm, k.altura_mm)));
    let x_miolo = 48.0 + k.largura_mm * esc + 34.0;
    s.push_str(&format!("<g transform=\"translate({x_miolo:.0} 96) scale({esc})\">{}</g>\n", miolo_inner(p, &k.paleta, k.largura_mm, k.altura_mm)));
    let x_cartao = x_miolo + k.largura_mm * esc + 34.0;
    s.push_str(&format!("<g transform=\"translate({x_cartao:.0} 150) scale(1.55)\">{}</g>\n", cartao_inner(p, &k.paleta)));
    let rotulo = |x: f64, texto: &str| format!(
        "<text x=\"{x:.0}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#f2e3c2\">{texto}</text>\n",
        96.0 + k.altura_mm * esc + 26.0);
    s.push_str(&rotulo(48.0 + k.largura_mm * esc / 2.0, "capa"));
    s.push_str(&rotulo(x_miolo + k.largura_mm * esc / 2.0,
        &format!("miolo: {} linhas × {} colunas = {} pontos/página", k.linhas, k.colunas, k.pontos_por_pagina)));
    s.push_str(&rotulo(x_cartao + CARTAO.0 * 1.55 / 2.0, "cartão coordenado"));
    s.push_str(&format!("<text x=\"36\" y=\"500\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#c9a86a\">estimativa: {} folhas de miolo por kit · {:.2} m² de papel · {:.0} g no total · {} folhas A4 equivalentes</text>\n",
        k.folhas_miolo_por_kit, k.area_papel_m2, k.peso_g, k.folhas_a4_equivalentes));
    s.push_str("</svg>\n");
    s
}
