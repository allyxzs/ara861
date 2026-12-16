//! UI-objeto do ARA 861: uma papelaria antiga — gavetas de madeira com
//! puxadores de latão e etiquetas manuscritas guardam as escolhas;
//! sobre o balcão, pilhas de cadernos e o kit montado para folhear.
//! Tudo inline, sem CDN, servidor HTTP só com a biblioteca padrão.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 861 · Papelaria Criativa — a papelaria antiga</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#241708;color:#f2e3c2;
font-family:Georgia,'Times New Roman',serif;padding:18px}
.placa{max-width:1080px;margin:0 auto 14px;text-align:center;background:#38220f;
border:3px solid #c9a86a;border-radius:6px;padding:10px;box-shadow:0 8px 20px #000a}
.placa h1{margin:0;font-size:27px;letter-spacing:3px;color:#f2e3c2}
.placa span{color:#c9a86a;font-style:italic;font-size:14px}
.loja{max-width:1080px;margin:0 auto;display:grid;grid-template-columns:300px 1fr;gap:16px}
@media(max-width:820px){.loja{grid-template-columns:1fr}}
.armario{background:linear-gradient(180deg,#5d3d22,#4a2f18);border:4px solid #241608;
border-radius:8px;padding:12px;box-shadow:inset 0 2px 0 #ffffff2a,0 14px 30px #000a}
.armario h2{margin:2px 4px 10px;font-size:15px;letter-spacing:2px;color:#e8d5a8}
.gaveta{margin-bottom:10px}
.frente{position:relative;background:linear-gradient(180deg,#6e4a28,#59391c);
border:2px solid #2c1a08;border-radius:5px;padding:12px 12px 20px;cursor:pointer;
box-shadow:inset 0 1px 0 #ffffff33,inset 0 -6px 10px #0006;transition:transform .25s}
.gaveta.aberta .frente{transform:translateX(14px)}
.etiqueta{display:inline-block;background:#f6ecd2;color:#4a2f10;padding:3px 14px;
border:1px solid #b39b62;border-radius:2px;font-style:italic;font-size:15px;
box-shadow:0 2px 4px #0007;transform:rotate(-.6deg)}
.puxador{position:absolute;left:50%;bottom:6px;transform:translateX(-50%);
width:64px;height:11px;border:3px solid #c9973f;border-top:none;
border-radius:0 0 32px 32px}
.dentro{display:none;background:#2c1a08;border:2px solid #1a0f04;border-top:none;
border-radius:0 0 5px 5px;padding:10px}
.gaveta.aberta .dentro{display:block}
.dentro .opcoes{display:flex;flex-wrap:wrap;gap:6px}
.dentro button{background:#f6ecd2;color:#4a2f10;border:1px solid #b39b62;
border-radius:3px;padding:5px 10px;font:inherit;font-size:14px;cursor:pointer}
.dentro button.sel{background:#2e5e4e;color:#f6ecd2;border-color:#1b3d32;font-weight:bold}
.dentro label{display:block;font-size:13px;color:#e8d5a8;margin:6px 0 3px}
.dentro input,.dentro select{width:100%;background:#f6ecd2;color:#4a2f10;
border:1px solid #b39b62;border-radius:3px;padding:6px;font:inherit}
.balcao{background:linear-gradient(180deg,#7a5636,#66452a 70%,#553a20);
border:4px solid #2c1a08;border-radius:8px;padding:16px;position:relative;
box-shadow:inset 0 2px 0 #ffffff2a,0 14px 30px #000a}
.pilhas{display:flex;gap:22px;align-items:flex-end;margin-bottom:12px;min-height:86px}
.pilha{display:flex;flex-direction:column-reverse;gap:2px}
.cad{height:15px;border-radius:2px 5px 5px 2px;border-left:7px solid #0006;
color:#fdf6e3;font-size:10px;padding:1px 8px;letter-spacing:1px;white-space:nowrap;
box-shadow:0 2px 3px #0008}
.pilha:nth-child(1) .cad{transform:rotate(-1deg)}.pilha:nth-child(2) .cad{transform:rotate(.8deg)}
.etiqueta-titulo{background:#fdf6e3;color:#4a2f10;border-radius:3px;padding:10px 14px;
transform:rotate(-.4deg);box-shadow:0 5px 12px #0009;display:flex;gap:10px;flex-wrap:wrap}
.etiqueta-titulo input{flex:1;min-width:170px;background:transparent;border:none;
border-bottom:1px dashed #b39b62;font:inherit;font-size:18px;color:#4a2f10}
.etiqueta-titulo input:focus{outline:none;border-bottom:1px solid #7a4a21}
.abas{display:flex;gap:6px;margin:14px 0 0}
.abas button{background:#e8d5a8;color:#4a2f10;border:2px solid #2c1a08;border-bottom:none;
border-radius:8px 8px 0 0;padding:7px 16px;font:inherit;cursor:pointer}
.abas button.sel{background:#fdf6e3;font-weight:bold}
.folha{background:#fdf6e3;border:2px solid #2c1a08;border-radius:0 6px 6px 6px;
padding:18px;text-align:center;min-height:340px;box-shadow:inset 0 0 40px #d9c69a66}
.folha svg{max-height:430px;max-width:100%;box-shadow:0 10px 22px #0007}
.nota{margin-top:14px;background:#fffbe9;color:#3a2c14;padding:12px 16px;
font-family:'Courier New',monospace;font-size:14px;white-space:pre-wrap;
border-top:2px dashed #b39b62;box-shadow:0 6px 14px #0008;transform:rotate(.3deg)}
.carimbo{margin-top:14px;background:#7e3718;color:#f6ecd2;border:3px double #f6ecd2;
border-radius:6px;padding:11px 22px;font:inherit;font-weight:bold;letter-spacing:2px;
cursor:pointer;transform:rotate(-1.4deg);box-shadow:0 4px 0 #2c1a08}
.carimbo:active{transform:rotate(-1.4deg) translateY(3px);box-shadow:0 1px 0 #2c1a08}
.rodape{max-width:1080px;margin:14px auto 0;color:#c9a86a;font-size:13px;font-style:italic;text-align:center}
</style></head><body>
<div class="placa"><h1>PAPELARIA CRIATIVA</h1>
<span>ARA 861 · cadernos e cartões com alma · balcão em 127.0.0.1:8610</span></div>
<div class="loja">
 <div class="armario"><h2>— GAVETAS DA LOJA —</h2>
  <div class="gaveta aberta" id="g-paleta"><div class="frente"><span class="etiqueta">paletas de cor</span><div class="puxador"></div></div>
   <div class="dentro"><div class="opcoes" data-campo="paleta"></div></div></div>
  <div class="gaveta" id="g-formato"><div class="frente"><span class="etiqueta">formatos</span><div class="puxador"></div></div>
   <div class="dentro"><div class="opcoes" data-campo="formato"></div></div></div>
  <div class="gaveta" id="g-padrao"><div class="frente"><span class="etiqueta">padrões da capa</span><div class="puxador"></div></div>
   <div class="dentro"><div class="opcoes" data-campo="padrao"></div></div></div>
  <div class="gaveta" id="g-miolo"><div class="frente"><span class="etiqueta">miolos</span><div class="puxador"></div></div>
   <div class="dentro"><div class="opcoes" data-campo="miolo"></div>
    <label>espaçamento (mm) <input id="espacamento" type="number" min="3" max="12" step="0.5" value="5"></label>
    <label>páginas <input id="paginas" type="number" min="8" max="400" step="4" value="96"></label></div></div>
  <div class="gaveta" id="g-encomenda"><div class="frente"><span class="etiqueta">encomenda</span><div class="puxador"></div></div>
   <div class="dentro">
    <label>subtítulo <input id="subtitulo" value="anotações da estação"></label>
    <label>mensagem do cartão <input id="mensagem" value="Para guardar ideias com alma."></label>
    <label>quantidade de kits <input id="quantidade" type="number" min="1" max="500" value="12"></label></div></div>
 </div>
 <div class="balcao">
  <div class="pilhas" id="pilhas"></div>
  <div class="etiqueta-titulo"><span style="font-style:italic">título na etiqueta:</span>
   <input id="titulo" value="Caderno de campo"></div>
  <div class="abas">
   <button data-aba="capa_svg" class="sel">capa</button>
   <button data-aba="miolo_svg">miolo</button>
   <button data-aba="cartao_svg">cartão</button>
  </div>
  <div class="folha" id="folha">abrindo a loja…</div>
  <button class="carimbo" id="montar">MONTAR O KIT</button>
  <div class="nota" id="nota">nota do balcão aparece aqui</div>
 </div>
</div>
<div class="rodape">abra as gavetas, escolha e carimbe: capa, miolo e cartão saem na mesma paleta. Pela CLI: <code>ara861 kit exemplo/kit.json --saida saida/</code></div>
<script>
const $=id=>document.getElementById(id);
const escolhas={paleta:"verde-garrafa",formato:"A5",padrao:"pontos",miolo:"pontilhado"};
const opcoes={paleta:["mostarda","verde-garrafa","terracota","azul-tinta","rosa-poeira","carvao"],
 formato:["A6","A5","A4","quadrado"],padrao:["pontos","listras","xadrez","liso"],
 miolo:["pontilhado","pautado","quadriculado","liso"]};
const cores={"mostarda":"#d9a441","verde-garrafa":"#2e5e4e","terracota":"#b4552d",
 "azul-tinta":"#2c4a73","rosa-poeira":"#c48b8b","carvao":"#3a3632"};
let kit=null,aba="capa_svg";
document.querySelectorAll(".gaveta .frente").forEach(f=>{
 f.onclick=()=>f.parentElement.classList.toggle("aberta");});
document.querySelectorAll(".opcoes").forEach(caixa=>{
 const campo=caixa.dataset.campo;
 caixa.innerHTML=opcoes[campo].map(o=>
  `<button data-v="${o}" class="${o===escolhas[campo]?"sel":""}">${o}</button>`).join("");
 caixa.querySelectorAll("button").forEach(b=>b.onclick=()=>{
  escolhas[campo]=b.dataset.v;
  caixa.querySelectorAll("button").forEach(x=>x.classList.toggle("sel",x===b));
  montar();});});
function pilhas(){
 const titulos=["campo","receitas","viagem","poemas","atas","desenho","cartas","plantas","sonhos"];
 const paletas=Object.values(cores);let html="";
 for(let p=0;p<3;p++){html+='<div class="pilha">';
  for(let i=0;i<4;i++){const t=titulos[(p*4+i)%titulos.length];
   html+=`<div class="cad" style="background:${paletas[(p*4+i)%paletas.length]};width:${118+((p+i)%3)*16}px">${t}</div>`;}
  html+="</div>";}
 $("pilhas").innerHTML=html;}
function mostrar(){
 if(!kit)return;
 $("folha").innerHTML=kit[aba];
 $("nota").textContent=
`NOTA DO BALCÃO — ARA 861
kit "${kit.titulo}" · ${kit.formato} ${kit.largura_mm}×${kit.altura_mm} mm · paleta ${kit.paleta}
miolo ${kit.miolo} de ${kit.espacamento_mm} mm: ${kit.linhas} linhas × ${kit.colunas} colunas`+
(kit.pontos_por_pagina?` = ${kit.pontos_por_pagina} pontos/página`:"")+`
${kit.paginas} páginas (${kit.folhas_miolo_por_kit} folhas dobradas) × ${kit.quantidade} kits
papel estimado: ${kit.area_papel_m2} m² · ${kit.peso_g} g · ${kit.folhas_a4_equivalentes} folhas A4 equivalentes`;}
async function montar(){
 const corpo={titulo:$("titulo").value,subtitulo:$("subtitulo").value,
  formato:escolhas.formato,paleta:escolhas.paleta,padrao:escolhas.padrao,
  miolo:escolhas.miolo,espacamento_mm:+$("espacamento").value,
  paginas:+$("paginas").value,quantidade:+$("quantidade").value,
  mensagem_cartao:$("mensagem").value};
 const r=await fetch("/api/kit",{method:"POST",
  headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
 const dados=await r.json();
 if(!r.ok){$("nota").textContent="o balcão recusou: "+(dados.erro||r.status);return;}
 kit=dados;mostrar();}
document.querySelectorAll(".abas button").forEach(b=>b.onclick=()=>{
 aba=b.dataset.aba;
 document.querySelectorAll(".abas button").forEach(x=>x.classList.toggle("sel",x===b));
 mostrar();});
$("montar").onclick=montar;
["titulo","subtitulo","mensagem","espacamento","paginas","quantidade"]
 .forEach(id=>$(id).addEventListener("change",montar));
pilhas();
(async()=>{kit=await (await fetch("/api/demo")).json();mostrar();})();
</script></body></html>
"##;

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara861\",\"porta\":8610}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::kit_json(&nucleo::demo()),
        ),
        ("POST", "/api/kit") => {
            let pedido = nucleo::pedido_de_json(corpo);
            match nucleo::montar(&pedido) {
                Ok(k) => (200, "application/json; charset=utf-8", nucleo::kit_json(&k)),
                Err(e) => (400, "application/json; charset=utf-8",
                           format!("{{\"erro\":\"{}\"}}", nucleo::escapar_json(&e))),
            }
        }
        _ => (404, "application/json; charset=utf-8",
              "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 861 Papelaria Criativa em http://127.0.0.1:{porta} (Ctrl+C para fechar a loja)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            let lidos = fluxo.read(&mut buf).unwrap_or(0);
            let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
            let mut partes = pedido.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len());
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
