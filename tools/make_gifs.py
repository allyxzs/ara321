"""Gera assets/demo.gif e assets/print.png do grafo demo (ilustrações).

O GIF anima a onda do BFS a partir de A e depois o caminho mínimo
de Dijkstra (A -> G = 14). O PNG é um render estático do grafo demo
com o caminho destacado.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[1] / "assets"

try:
    FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"

    def font(n):
        return ImageFont.truetype(FONT, n)

    def font_bold(n):
        return ImageFont.truetype(FONT.replace("DejaVuSans.ttf", "DejaVuSans-Bold.ttf"), n)
except OSError:
    def font(n):
        return ImageFont.load_default()

    font_bold = font

# Grafo demo: nós, arestas (origem, destino, peso) e caminho mínimo.
NODES = ["A", "B", "C", "D", "E", "F", "G"]
EDGES = [
    ("A", "B", 4), ("A", "C", 2), ("B", "C", 1), ("B", "D", 5),
    ("C", "D", 8), ("C", "E", 10), ("D", "E", 2), ("D", "F", 6),
    ("E", "F", 3), ("E", "G", 7), ("F", "G", 1),
]
BFS_ORDER = ["A", "B", "C", "D", "E", "F", "G"]
DIJKSTRA_PATH = ["A", "C", "B", "D", "E", "F", "G"]

BG = "#1b1829"
PANEL = "#2b2542"
EDGE = "#6b5f80"
PURPLE = "#7c4dff"
GREEN = "#00c853"
TEXT = "#c9a9e9"
WHITE = "#ffffff"


def positions(width, height):
    cx, cy = width / 2.0, height / 2.0
    radius = min(width, height) / 2.0 - 60.0
    pos = {}
    for i, name in enumerate(NODES):
        angle = -math.pi / 2 + 2 * math.pi * i / len(NODES)
        pos[name] = (cx + radius * math.cos(angle), cy + radius * math.sin(angle))
    return pos


def draw_graph(draw, pos, visited=(), path_nodes=(), path_edges=(), title=""):
    draw.rectangle([0, 0, 820, 560], fill=BG)
    draw.text((24, 18), title, fill=TEXT, font=font_bold(20))
    path_edge_set = set()
    for a, b in zip(path_edges, path_edges[1:]):
        path_edge_set.add((a, b))
        path_edge_set.add((b, a))
    for a, b, w in EDGES:
        x1, y1 = pos[a]
        x2, y2 = pos[b]
        if (a, b) in path_edge_set:
            draw.line([(x1, y1), (x2, y2)], fill=GREEN, width=5)
        else:
            draw.line([(x1, y1), (x2, y2)], fill=EDGE, width=2)
        mx, my = (x1 + x2) / 2, (y1 + y2) / 2 - 8
        draw.text((mx - 6, my - 8), str(w), fill=TEXT, font=font(15))
    for name, (x, y) in pos.items():
        if name in path_nodes:
            fill = GREEN
        elif name in visited:
            fill = PURPLE
        else:
            fill = PANEL
        draw.ellipse([x - 24, y - 24, x + 24, y + 24], fill=fill, outline="#a78bfa", width=2)
        draw.text((x - 7, y - 11), name, fill=WHITE, font=font_bold(20))


def demo_gif():
    frames = []
    pos = positions(820, 560)
    # Onda do BFS: um quadro por nó visitado.
    for i in range(len(BFS_ORDER) + 1):
        img = Image.new("RGB", (820, 560), BG)
        draw = ImageDraw.Draw(img)
        visited = BFS_ORDER[:i]
        draw_graph(draw, pos, visited=visited,
                   title="BFS a partir de A — visitados: " + (" ".join(visited) or "—"))
        frames.append(img)
    # Caminho de Dijkstra: um quadro por vértice do caminho.
    for i in range(1, len(DIJKSTRA_PATH) + 1):
        img = Image.new("RGB", (820, 560), BG)
        draw = ImageDraw.Draw(img)
        partial = DIJKSTRA_PATH[:i]
        title = "Dijkstra A -> G — " + " -> ".join(partial)
        if i == len(DIJKSTRA_PATH):
            title += "  =  14"
        draw_graph(draw, pos, path_nodes=partial, path_edges=partial, title=title)
        frames.append(img)
    frames[0].save(
        OUT / "demo.gif", save_all=True, append_images=frames[1:],
        duration=[500] * (len(BFS_ORDER) + 1) + [500] * (len(DIJKSTRA_PATH) - 1) + [1600],
        loop=0, optimize=True,
    )
    print(f"demo.gif: {len(frames)} quadros")


def print_png():
    img = Image.new("RGB", (820, 560), BG)
    draw = ImageDraw.Draw(img)
    pos = positions(820, 560)
    draw_graph(draw, pos, path_nodes=DIJKSTRA_PATH, path_edges=DIJKSTRA_PATH,
               title="ARA 321 — grafo demo · caminho mínimo A -> G = 14")
    img.save(OUT / "print.png")
    print("print.png gerado")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    demo_gif()
    print_png()
    for name in ("demo.gif", "print.png"):
        p = OUT / name
        print(f"{name}: {p.stat().st_size} bytes")
