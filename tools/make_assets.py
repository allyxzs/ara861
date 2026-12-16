#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 861 com PIL:
a papelaria antiga — gavetas de madeira, pilhas de cadernos e o kit
sobre o balcão. No GIF, uma gaveta abre, o caderno desliza para o
balcão e o carimbo marca a nota."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
ASSETS = RAIZ / "assets"
ASSETS.mkdir(exist_ok=True)

SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SERIF_I = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


CORES_PILHA = [(217, 164, 65), (180, 85, 45), (44, 74, 115),
               (196, 139, 139), (58, 54, 50), (46, 94, 78)]


def cena(abertura=1.0, deslize=1.0, carimbo=0.0):
    """abertura/deslize/carimbo em 0..1 para animar o GIF."""
    img = Image.new("RGB", (1200, 800), (36, 23, 8))
    d = ImageDraw.Draw(img)
    # placa da loja
    d.rounded_rectangle([300, 24, 900, 104], 8, fill=(56, 34, 15),
                        outline=(201, 168, 106), width=4)
    d.text((600, 52), "PAPELARIA CRIATIVA", font=fonte(SERIF_B, 34),
           fill=(242, 227, 194), anchor="mm")
    d.text((600, 86), "ARA 861 · cadernos e cartões com alma",
           font=fonte(SERIF_I, 17), fill=(201, 168, 106), anchor="mm")
    # armário de gavetas (esquerda)
    d.rounded_rectangle([36, 140, 356, 756], 8, fill=(74, 47, 24),
                        outline=(28, 16, 4), width=4)
    etiquetas = ["paletas de cor", "formatos", "padrões da capa", "miolos"]
    for i, etq in enumerate(etiquetas):
        y = 164 + i * 146
        abre = abertura if i == 0 else 0.0
        dx = int(46 * abre)
        if abre > 0:  # interior escuro + papéis coloridos
            d.rectangle([56, y, 336, y + 126], fill=(28, 16, 4))
            for j, cor in enumerate(CORES_PILHA):
                x = 74 + j * 40
                d.rectangle([x, y + 34, x + 30, y + 108], fill=cor)
        d.rounded_rectangle([56 + dx, y, 336 + dx, y + 126], 6,
                            fill=(110, 74, 40), outline=(44, 26, 8), width=3)
        d.rectangle([86 + dx, y + 18, 306 + dx, y + 56], fill=(246, 236, 210),
                    outline=(179, 155, 98), width=2)
        d.text((196 + dx, y + 37), etq, font=fonte(SERIF_I, 20),
               fill=(74, 47, 16), anchor="mm")
        d.arc([160 + dx, y + 66, 232 + dx, y + 116], 0, 180,
              fill=(201, 151, 63), width=6)  # puxador de latão
    # balcão
    d.rounded_rectangle([392, 140, 1164, 756], 8, fill=(102, 69, 42),
                        outline=(44, 26, 8), width=4)
    for y in range(220, 756, 92):
        d.line([392, y, 1164, y], fill=(85, 58, 32), width=3)
    # pilhas de cadernos
    for p in range(3):
        x = 430 + p * 150
        for i in range(4):
            cor = CORES_PILHA[(p * 4 + i) % len(CORES_PILHA)]
            yy = 268 - i * 24
            d.rounded_rectangle([x, yy, x + 128, yy + 21], 4, fill=cor)
            d.rectangle([x, yy, x + 10, yy + 21], fill=(0, 0, 0))
    # caderno da demo deslizando para o balcão
    cx = int(1010 - 430 * deslize)
    cy = 330
    d.rounded_rectangle([cx + 8, cy + 10, cx + 238, cy + 336], 6, fill=(0, 0, 0))
    d.rounded_rectangle([cx, cy, cx + 230, cy + 326], 6, fill=(46, 94, 78))
    d.rectangle([cx, cy, cx + 16, cy + 326], fill=(27, 61, 50))
    for yy in range(cy + 14, cy + 316, 18):
        d.line([cx + 8, yy, cx + 8, yy + 8], fill=(232, 220, 192), width=3)
    for yy in range(cy + 22, cy + 316, 26):  # padrão de pontos
        for xx in range(cx + 36, cx + 220, 26):
            d.ellipse([xx - 3, yy - 3, xx + 3, yy + 3], fill=(232, 220, 192))
    d.rectangle([cx + 206, cy, cx + 211, cy + 326], fill=(27, 61, 50))  # elástico
    d.rectangle([cx, cy + 298, cx + 230, cy + 326], fill=(201, 168, 106))
    d.rectangle([cx + 40, cy + 104, cx + 192, cy + 196], fill=(253, 246, 227),
                outline=(201, 168, 106), width=2)
    d.text((cx + 116, cy + 134), "Caderno", font=fonte(SERIF, 27),
           fill=(34, 57, 47), anchor="mm")
    d.text((cx + 116, cy + 164), "de campo", font=fonte(SERIF, 27),
           fill=(34, 57, 47), anchor="mm")
    # cartão coordenado
    kx, ky = 880, 372
    d.rounded_rectangle([kx + 6, ky + 8, kx + 256, ky + 188], 5, fill=(0, 0, 0))
    d.rectangle([kx, ky, kx + 250, ky + 180], fill=(253, 246, 227))
    d.rectangle([kx, ky, kx + 250, ky + 34], fill=(46, 94, 78))
    d.text((kx + 125, ky + 17), "CADERNO DE CAMPO", font=fonte(SERIF, 15),
           fill=(253, 246, 227), anchor="mm")
    d.text((kx + 125, ky + 82), "Para guardar ideias", font=fonte(SERIF_I, 20),
           fill=(34, 57, 47), anchor="mm")
    d.text((kx + 125, ky + 112), "com alma.", font=fonte(SERIF_I, 20),
           fill=(34, 57, 47), anchor="mm")
    d.rectangle([kx, ky + 166, kx + 250, ky + 180], fill=(201, 168, 106))
    # nota do balcão + carimbo
    d.rectangle([430, 600, 820, 726], fill=(255, 251, 233))
    d.text((452, 626), "NOTA DO BALCÃO — ARA 861", font=fonte(SERIF_B, 18),
           fill=(58, 44, 20))
    d.text((452, 660), "37 linhas × 25 colunas = 925 pontos/página",
           font=fonte(SERIF, 17), fill=(58, 44, 20))
    d.text((452, 690), "18,46 m² de papel · 296 folhas A4 equivalentes",
           font=fonte(SERIF, 17), fill=(58, 44, 20))
    if carimbo > 0:
        s = 0.6 + 0.4 * carimbo
        w, h = int(210 * s), int(56 * s)
        selo = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        sd = ImageDraw.Draw(selo)
        sd.rounded_rectangle([2, 2, w - 3, h - 3], 8,
                             outline=(126, 55, 24, 235), width=5)
        sd.text((w / 2, h / 2), "MONTADO", font=fonte(SERIF_B, int(30 * s)),
                fill=(126, 55, 24, 235), anchor="mm")
        selo = selo.rotate(7, expand=True)
        img.paste(selo, (700, 612), selo)
    return img


def main():
    cena(1.0, 1.0, 1.0).save(ASSETS / "print.png")
    quadros = []
    for i in range(16):
        t = i / 15
        abertura = min(1.0, t * 3)
        deslize = max(0.0, min(1.0, (t - 0.3) * 2.2))
        carimbo = max(0.0, min(1.0, (t - 0.8) * 5))
        quadros.append(cena(abertura, deslize, carimbo))
    quadros[0].save(ASSETS / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
