#!/usr/bin/env python3
"""
Nexora 4.0.0 — **ícone original do zero**, inspirado na IDENTIDADE VISUAL do
WhatsApp (verde, balão de conversa), **sem reproduzir o logo/marca do WhatsApp**.

Desenha (matemática de pixels + superamostragem 4x):
  • quadrado arredondado com gradiente verde (verde WA #25D366 → teal #128C7E → #075E54),
  • **balão de conversa ORIGINAL** (retângulo arredondado + cauda) branco,
  • letra **"W"** (Nexora) em verde dentro do balão, com marca sutil.

Empacota PNG (zlib/struct, stdlib) e ICO multi-resolução; grava `icon-source.png`.
Depois roda `npx tauri icon icon-source.png` para gerar todos os ícones Tauri.

Uso:  python tools/make_icon.py
"""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

OUT_DIR = Path(__file__).resolve().parents[1] / "src-tauri" / "icons"
SIZES = (16, 24, 32, 48, 64, 128, 256, 512, 1024)
SOURCE_SIZE = 1024

# Paleta inspirada no WhatsApp, porém cor do fork Nexora + formas originais.
GREEN_LIGHT = (37, 211, 102, 255)    # #25D366
GREEN_MID = (18, 140, 126, 255)      # #128C7E
GREEN_DARK = (7, 94, 84, 255)        # #075E54
WHITE = (255, 255, 255, 255)
TRANSPARENT = (0, 0, 0, 0)


def _in_rounded_rect(x, y, x0, y0, x1, y1, radius):
    if x < x0 or x > x1 or y < y0 or y > y1:
        return False
    cx = min(max(x, x0 + radius), x1 - radius)
    cy = min(max(y, y0 + radius), y1 - radius)
    return (x - cx) ** 2 + (y - cy) ** 2 <= radius * radius or (
        x0 + radius <= x <= x1 - radius or y0 + radius <= y <= y1 - radius
    )


def _bubble(x, y, x0, y0, x1, y1, radius, tail_side):
    """Balão de conversa original: retângulo arredondado + cauda."""
    inside = _in_rounded_rect(x, y, x0, y0, x1, y1, radius)
    if inside:
        return True
    # cauda triangular no canto inferior (lado `tail_side`), apontando para fora
    if y < y1 - (y1 - y0) * 0.18 or y > y1 + (y1 - y0) * 0.22:
        return False
    t = (y - (y1 - (y1 - y0) * 0.18)) / ((y1 + (y1 - y0) * 0.22) - (y1 - (y1 - y0) * 0.18))
    half = (x1 - x0) * 0.07 * (1 - t)
    if tail_side == "left":
        base = x0 + (x1 - x0) * 0.18
        center = base + (x1 - x0) * 0.10 * t
        return abs(x - center) <= half
    base = x1 - (x1 - x0) * 0.18
    center = base - (x1 - x0) * 0.10 * t
    return abs(x - center) <= half


def _w_mask(x, y, bx0, by0, bx1, by1):
    """Letra W limpa dentro da caixa."""
    if not (bx0 <= x <= bx1 and by0 <= y <= by1):
        return False
    w = bx1 - bx0
    h = by1 - by0
    stroke = w * 0.115
    # 5 hastes formando W: \/\/  (topo + picos inferiores)
    cols = (bx0, bx0 + w * 0.25, bx0 + w * 0.5, bx0 + w * 0.75, bx1)
    t = (y - by0) / max(h, 1)
    if t <= 0.52:
        # hastes externas + laterais no topo
        return abs(x - bx0) <= stroke or abs(x - bx1) <= stroke
    # metade inferior: diagonais para os picos internos
    f = (t - 0.52) / 0.48
    left_peak = bx0 + w * 0.25
    mid = bx0 + w * 0.5
    right_peak = bx0 + w * 0.75
    d1 = abs(x - (bx0 + (left_peak - bx0) * (1 - f))) <= stroke          # bx0 -> peak esq
    d2 = abs(x - (left_peak + (mid - left_peak) * f)) <= stroke          # peak esq -> mid
    d3 = abs(x - (mid + (right_peak - mid) * (1 - f))) <= stroke         # mid -> peak dir
    d4 = abs(x - (right_peak + (bx1 - right_peak) * f)) <= stroke        # peak dir -> bx1
    return d1 or d2 or d3 or d4


def render(size: int):
    scale = 4
    s = size * scale
    canvas = [[TRANSPARENT] * s for _ in range(s)]
    margin = s * 0.05
    x0, y0, x1, y1 = margin, margin, s - margin, s - margin
    side = x1 - x0
    radius = side * 0.24

    for py in range(s):
        for px in range(s):
            x = px + 0.5
            y = py + 0.5
            if not _in_rounded_rect(x, y, x0, y0, x1, y1, radius):
                continue
            # gradiente vertical + leve diagonal, verde WA
            f = ((y - y0) / max(y1 - y0, 1)) * 0.85 + ((x - x0) / max(x1 - x0, 1)) * 0.15
            color = (
                int(GREEN_LIGHT[0] * (1 - f) + GREEN_MID[0] * f * 0.55 + GREEN_DARK[0] * f * 0.45),
                int(GREEN_LIGHT[1] * (1 - f) + GREEN_MID[1] * f * 0.55 + GREEN_DARK[1] * f * 0.45),
                int(GREEN_LIGHT[2] * (1 - f) + GREEN_MID[2] * f * 0.55 + GREEN_DARK[2] * f * 0.45),
                255,
            )
            canvas[py][px] = color

    # balão branco original
    bx0 = x0 + side * 0.16
    by0 = y0 + side * 0.22
    bx1 = x1 - side * 0.16
    by1 = y1 - side * 0.20
    bradius = (bx1 - bx0) * 0.24
    for py in range(s):
        for px in range(s):
            x = px + 0.5
            y = py + 0.5
            if _bubble(x, y, bx0, by0, bx1, by1, bradius, "left"):
                canvas[py][px] = WHITE

    # letra W verde dentro do balão
    wx0 = bx0 + (bx1 - bx0) * 0.16
    wx1 = bx1 - (bx1 - bx0) * 0.16
    wy0 = by0 + (by1 - by0) * 0.26
    wy1 = by1 - (by1 - by0) * 0.26
    for py in range(s):
        for px in range(s):
            x = px + 0.5
            y = py + 0.5
            if _w_mask(x, y, wx0, wy0, wx1, wy1):
                canvas[py][px] = GREEN_MID

    # downsampling box
    rows = []
    n = scale * scale
    for oy in range(size):
        row = []
        for ox in range(size):
            r = g = b = a = 0
            for sy in range(scale):
                for sx in range(scale):
                    pr, pg, pb, pa = canvas[oy * scale + sy][ox * scale + sx]
                    r += pr; g += pg; b += pb; a += pa
            row.append((0, 0, 0, 0) if a == 0 else (r // n, g // n, b // n, a // n))
        rows.append(row)
    return rows


def encode_png(rows) -> bytes:
    size = len(rows)
    raw = b""
    for row in rows:
        raw += b"\x00" + b"".join(struct.pack("4B", *px) for px in row)

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (struct.pack(">I", len(data)) + tag + data
                + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF))

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr)
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def encode_ico(images: dict[int, bytes]) -> bytes:
    count = len(images)
    header = struct.pack("<HHH", 0, 1, count)
    directory = b""
    payload = b""
    offset = 6 + 16 * count
    for size, png in images.items():
        width = 0 if size >= 256 else size
        height = 0 if size >= 256 else size
        directory += struct.pack("<BBBBHHII", width, height, 0, 0, 1, 32, len(png), offset)
        payload += png
        offset += len(png)
    return header + directory + payload


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    # imagem-fonte de alta resolução para `npx tauri icon`
    source_png = encode_png(render(SOURCE_SIZE))
    source_path = OUT_DIR / "icon-source.png"
    source_path.write_bytes(source_png)
    print(f"fonte original gerada: {source_path} ({len(source_png)} bytes)")

    # ICO próprio multi-resolução + PNG 256 (já usáveis, sem depender do tauri-cli)
    images = {size: encode_png(render(size)) for size in SIZES if size <= 256}
    ico_path = OUT_DIR / "Nexora.ico"
    ico_path.write_bytes(encode_ico(images))
    print(f"ICO gerado: {ico_path} ({ico_path.stat().st_size} bytes, {len(images)} tamanhos)")
    png256 = OUT_DIR / "Nexora.png"
    png256.write_bytes(images[256])
    print(f"PNG gerado: {png256} ({png256.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
