use ara861::{grafico, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 861 Papelaria Criativa — cadernos e cartões com alma.

Uso:
  ara861 demo [--json]                 kit demonstrativo determinístico
  ara861 kit <pedido.json> [--saida pasta]
                                       monta capa.svg, miolo.svg e cartao.svg
                                       (sem --saida, só imprime a estimativa)
  ara861 grafico [arquivo]             kit da demo lado a lado em SVG
  ara861 serve [--porta 8610]          papelaria antiga em 127.0.0.1:8610
  ara861 --version | --help

Pedido JSON: titulo, subtitulo, formato (A6|A5|A4|quadrado),
paleta (mostarda|verde-garrafa|terracota|azul-tinta|rosa-poeira|carvao),
padrao (pontos|listras|xadrez|liso), miolo (pontilhado|pautado|quadriculado|liso),
espacamento_mm, paginas, quantidade, mensagem_cartao.
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn imprimir(k: &nucleo::Kit) {
    let p = &k.pedido;
    println!("Kit \"{}\" · {} {:.0}×{:.0} mm · paleta {} · padrão {}",
        p.titulo, p.formato, k.largura_mm, k.altura_mm, k.paleta.nome, p.padrao);
    if k.linhas > 0 {
        print!("Miolo {} de {} mm: {} linhas", p.miolo, p.espacamento_mm, k.linhas);
        if k.colunas > 0 {
            print!(" × {} colunas", k.colunas);
        }
        if k.pontos_por_pagina > 0 {
            print!(" = {} pontos/página", k.pontos_por_pagina);
        }
        println!();
    } else {
        println!("Miolo {} (sem grade)", p.miolo);
    }
    println!("{} páginas = {} folhas dobradas por kit · {} kits",
        p.paginas, k.folhas_miolo_por_kit, p.quantidade);
    println!("Papel estimado: {:.2} m² · {:.0} g · {} folhas A4 equivalentes",
        k.area_papel_m2, k.peso_g, k.folhas_a4_equivalentes);
    println!("Cartão coordenado: {:.0}×{:.0} mm — \"{}\"",
        nucleo::CARTAO.0, nucleo::CARTAO.1, p.mensagem_cartao);
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let k = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::kit_json(&k));
            } else {
                println!("ARA 861 · Papelaria Criativa — demo determinística");
                imprimir(&k);
            }
        }
        Some("kit") => {
            let arquivo = args.get(1).cloned()
                .ok_or_else(|| "uso: ara861 kit <pedido.json> [--saida pasta]".to_string())?;
            let texto = std::fs::read_to_string(&arquivo)
                .map_err(|e| format!("não li {arquivo}: {e}"))?;
            let k = nucleo::montar(&nucleo::pedido_de_json(&texto))?;
            imprimir(&k);
            if let Some(pasta) = valor(&args, "--saida") {
                std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
                for (nome, svg) in [("capa.svg", &k.capa_svg),
                                    ("miolo.svg", &k.miolo_svg),
                                    ("cartao.svg", &k.cartao_svg)] {
                    let caminho = format!("{pasta}/{nome}");
                    std::fs::write(&caminho, svg).map_err(|e| e.to_string())?;
                    println!("escrito {caminho} ({} bytes)", svg.len());
                }
            }
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pasta) = std::path::Path::new(&arquivo).parent() {
                if !pasta.as_os_str().is_empty() {
                    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&arquivo, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8610);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => {
            println!("ARA 861 Papelaria Criativa {VERSAO}");
        }
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
