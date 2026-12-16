# ARA 861 · Papelaria Criativa

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" align="right" alt="logo do ARA 861">

**Cadernos e cartões com alma** — capa, miolo e cartão coordenados em SVG,
gerados na sua máquina, em Rust, sem nenhuma crate externa.

Parte da família **ARA 8xx — Criação & Mídia**: agentes locais e privados,
um especialista por número.

## O que faz

- **Capa de caderno em SVG** (unidades em milímetros, pronta para imprimir):
  formatos A6, A5, A4 e quadrado; 6 paletas (mostarda, verde-garrafa,
  terracota, azul-tinta, rosa-poeira, carvão); 4 padrões (pontos, listras,
  xadrez, liso); etiqueta de papel com título e subtítulo, lombada
  costurada e elástico de fechamento.
- **Miolo** pautado, pontilhado, quadriculado ou liso, com espaçamento de
  3 a 12 mm e margens de encadernação (15/12/15/12 mm). A grade é contada
  com exatidão: linhas, colunas e pontos por página.
- **Cartão coordenado** (148×105 mm) na mesma paleta e padrão da capa, com
  a sua mensagem e selinho da casa.
- **Kit completo + estimativa de papel**: folhas dobradas por kit
  (1 folha = 4 páginas), área total de papel em m², peso estimado
  (miolo 90 g/m², capa 300 g/m², cartão 250 g/m²) e folhas A4 equivalentes
  — para saber o que comprar antes de produzir.

## Exemplo (saída real da demo)

```console
$ ./bin/ara861 demo
ARA 861 · Papelaria Criativa — demo determinística
Kit "Caderno de campo" · A5 148×210 mm · paleta verde-garrafa · padrão pontos
Miolo pontilhado de 5 mm: 37 linhas × 25 colunas = 925 pontos/página
96 páginas = 24 folhas dobradas por kit · 12 kits
Papel estimado: 18.46 m² · 1770 g · 296 folhas A4 equivalentes
Cartão coordenado: 148×105 mm — "Para guardar ideias com alma."
```

Com um pedido seu (veja [`exemplo/kit.json`](exemplo/kit.json)):

```console
$ ./bin/ara861 kit exemplo/kit.json --saida saida/
Kit "Caderno de receitas" · A5 148×210 mm · paleta terracota · padrão xadrez
Miolo pautado de 7 mm: 27 linhas
128 páginas = 32 folhas dobradas por kit · 20 kits
Papel estimado: 40.71 m² · 3845 g · 653 folhas A4 equivalentes
Cartão coordenado: 148×105 mm — "Receitas guardadas com carinho, para passar adiante."
escrito saida/capa.svg (4927 bytes)
escrito saida/miolo.svg (2977 bytes)
escrito saida/cartao.svg (1802 bytes)
```

![a papelaria antiga](assets/print.png)

![kit coordenado da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Nenhuma dependência é baixada.

```sh
./bin/ara861 demo                    # kit demonstrativo determinístico
./bin/ara861 kit exemplo/kit.json --saida saida/
./bin/ara861 grafico assets/grafico.svg
./bin/ara861 serve                   # papelaria antiga em http://127.0.0.1:8610
./bin/ara861 --version
```

Ou pelos atalhos do `Makefile`: `make demo`, `make serve`, `make test`,
`make grafico`, `make assets`, `make check`.

Na página web, a loja é uma **papelaria antiga**: as escolhas moram em
gavetas de madeira com puxadores de latão e etiquetas manuscritas, as
pilhas de cadernos esperam sobre o balcão e o botão-carimbo monta o kit,
com a nota do balcão mostrando a estimativa de papel. Abas folheiam
capa, miolo e cartão.

### Pedido JSON

```json
{
  "titulo": "Caderno de receitas",
  "subtitulo": "da cozinha da vó Lina",
  "formato": "A5",
  "paleta": "terracota",
  "padrao": "xadrez",
  "miolo": "pautado",
  "espacamento_mm": 7,
  "paginas": 128,
  "quantidade": 20,
  "mensagem_cartao": "Receitas guardadas com carinho, para passar adiante."
}
```

Campos ausentes caem nos valores da demo. Faixas: espaçamento 3–12 mm,
8–400 páginas, 1–500 kits.

## API (só em 127.0.0.1:8610)

| Rota | O que devolve |
|---|---|
| `GET /` | a papelaria antiga (página única, sem CDN) |
| `GET /api/health` | `{"ok":true,"agente":"ara861","porta":8610}` |
| `GET /api/demo` | kit demonstrativo em JSON, com os 3 SVGs |
| `POST /api/kit` | pedido JSON → kit em JSON (medidas, grade, estimativa, `capa_svg`, `miolo_svg`, `cartao_svg`); 400 com `{"erro": ...}` se o pedido for inválido |

## Testes

```sh
make check   # cargo test + gráfico regenerado e conferido byte a byte
```

14 testes de integração cobrem formatos/paletas, a grade do miolo
(37×25 = 925 pontos no A5 pontilhado de 5 mm), a estimativa de papel,
escape de XML/JSON, leitura do pedido, determinismo da demo e do
gráfico, e as rotas do servidor.

## Privacidade

Tudo roda localmente: o servidor escuta só em `127.0.0.1`, não há rede
externa, CDN, telemetria nem dependências. Seus títulos e mensagens
nunca saem da sua máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
