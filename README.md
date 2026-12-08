<div align="center">
  <img src="assets/logo.svg" width="560" alt="ARA 321 — Graph Theory Agent">
  <p><strong>🕸️ Cada vértice conta uma história.</strong></p>
  <p>Teoria dos grafos em Rust puro: busca, caminho mínimo, árvore geradora mínima, coloração e centralidades — com o grafo desenhado em SVG no navegador.</p>
  <p>
    <img src="https://img.shields.io/badge/vers%C3%A3o-1.0.0-7c4dff?style=flat-square" alt="versão 1.0.0">
    <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.75+">
    <img src="https://img.shields.io/badge/licen%C3%A7a-MIT-00c853?style=flat-square" alt="licença MIT">
    <img src="https://github.com/allyxzs/ara321/actions/workflows/ci.yml/badge.svg" alt="CI">
  </p>
</div>

---

## ✨ O que é o ARA 321?

Um grafo é só um monte de pontos ligados por linhas — até você perceber que **tudo é um grafo**: a rede de estradas da sua cidade, as amizades numa rede social, os pacotes que dependem uns dos outros no seu projeto. O ARA 321 é um agente que vive nesse mundo: ele cria grafos, percorre, mede, colore e encontra os caminhos mais curtos entre qualquer par de vértices.

> 🧭 **Pense nele como um cartógrafo de redes:** dado um mapa, ele diz qual é a rota mais barata, quem são os cruzamentos mais importantes e se dá para percorrer tudo sem repetir um trecho.

![Prévia ilustrativa do grafo demo](assets/graph.svg)

Tudo em **Rust, zero dependências externas** — só a biblioteca padrão. O binário é rápido, o código é legível e os testes cobrem cada algoritmo com valores conferidos à mão.

## 🧮 Algoritmos

| Algoritmo | O que faz | Complexidade |
| --- | --- | --- |
| **BFS** | Busca em largura a partir de um vértice | O(V + E) |
| **DFS** | Busca em profundidade a partir de um vértice | O(V + E) |
| **Dijkstra** | Menor caminho com pesos não negativos | O((V + E) log V) |
| **Bellman-Ford** | Menor caminho com pesos negativos; detecta ciclo negativo | O(V · E) |
| **Floyd-Warshall** | Menor caminho entre todos os pares | O(V³) |
| **Kruskal** | Árvore geradora mínima (união-busca) | O(E log E) |
| **Prim** | Árvore geradora mínima (a partir de um vértice) | O(E log V) |
| **Ordenação topológica** | Ordem linear de um DAG (Kahn) | O(V + E) |
| **Detecção de ciclos** | Diz se o grafo tem ciclo | O(V + E) |
| **Componentes conexos** | Agrupa os vértices ligados entre si | O(V + E) |
| **Coloração gulosa** | Colore vértices vizinhos com cores diferentes | O(V + E) |
| **Centralidade de grau** | Quem tem mais vizinhos | O(V) |
| **Centralidade de proximidade** | Quem está mais perto de todos | O(V · (E log V)) |
| **Centralidade de intermediação** | Quem é ponte nos caminhos mínimos (Brandes, exata) | O(V · E log V) |
| **Euleriano** | Circuito e caminho euleriano (graus pares/ímpares) | O(V + E) |

## 🏗️ Como funciona

```mermaid
flowchart LR
    A[CLI ou Web] --> B[Graph]
    B --> C[Algoritmos]
    C --> D[JSON / texto]
    C --> E[SVG]
    D --> F[Terminal]
    E --> G[Navegador]
```

1. **Modela:** o `Graph` guarda nós nomeados e arestas ponderadas, dirigido ou não dirigido.
2. **Calcula:** as funções de `algorithms` são puras sobre `&Graph` — fáceis de testar e reutilizar.
3. **Mostra:** a CLI imprime o relatório em texto e o servidor web desenha o grafo em SVG, com o caminho mínimo destacado em verde.

## 🖼️ O grafo demo

O grafo demo é fixo — 7 nós, 11 arestas, não dirigido e ponderado — e é usado pela CLI, pela web e pelos testes:

| Aresta | Peso | Aresta | Peso |
| --- | --- | --- | --- |
| A – B | 4 | D – E | 2 |
| A – C | 2 | D – F | 6 |
| B – C | 1 | E – F | 3 |
| B – D | 5 | E – G | 7 |
| C – D | 8 | F – G | 1 |
| C – E | 10 | | |

Valores que o projeto garante: **Dijkstra A→G = 14** (A → C → B → D → E → F → G), **MST = 14**, **1 componente conexo**, **coloração válida com 3 cores**, **circuito euleriano: não** (graus ímpares B e F) — mas **há caminho euleriano**.

![Render do grafo demo com o caminho mínimo destacado](assets/print.png)

![Animação: BFS a partir de A e o caminho mínimo de Dijkstra](assets/demo.gif)

## 📦 Instalação

Requer Rust **1.75+** (só `cargo` e `rustc`, nenhuma dependência externa).

```bash
git clone https://github.com/allyxzs/ara321.git
cd ara321
cargo build --release
```

O binário fica em `target/release/ara321`. Para rodar sem instalar, `cargo run -- <comando>` funciona do mesmo jeito.

## 🚀 Uso

```bash
./target/release/ara321 --version   # ARA 321 1.0.0
./target/release/ara321             # relatório demo (padrão)
./target/release/ara321 demo        # o mesmo, explícito
./target/release/ara321 shortest A G
./target/release/ara321 mst
./target/release/ara321 serve       # web em http://127.0.0.1:3210
./target/release/ara321 serve --port 8080
```

### Caminho mínimo

```bash
$ ./target/release/ara321 shortest A G
Caminho mínimo A -> G: 14 (A -> C -> B -> D -> E -> F -> G)
```

### Árvore geradora mínima

```bash
$ ./target/release/ara321 mst
MST (Kruskal): peso total 14
  B - C (1)
  F - G (1)
  A - C (2)
  D - E (2)
  E - F (3)
  B - D (5)
```

### Relatório demo

```bash
$ ./target/release/ara321 demo
ARA 321 — Teoria dos Grafos (demo)
Grafo demo: 7 nós, 11 arestas (não dirigido, ponderado)

BFS a partir de A: A -> B -> C -> D -> E -> F -> G
DFS a partir de A: A -> B -> C -> D -> E -> F -> G

Dijkstra A -> G: 14 (A -> C -> B -> D -> E -> F -> G)
Floyd-Warshall A -> G: 14
MST (Kruskal): peso total 14
  B - C (1)
  F - G (1)
  A - C (2)
  D - E (2)
  E - F (3)
  B - D (5)
MST (Prim): peso total 14

Componentes conexos: 1
Tem ciclo: sim

Coloração gulosa (3 cores): A=0, B=1, C=2, D=0, E=1, F=2, G=0

Centralidade de grau: E=0.67, D=0.67, C=0.67, B=0.50, F=0.50, G=0.33, A=0.33
Centralidade de proximidade: D=0.1875, E=0.1765, B=0.1622, C=0.1500, F=0.1395, G=0.1250, A=0.1200
Centralidade de intermediação: D=9.0, E=8.0, B=8.0, C=5.0, F=5.0, A=0.0, G=0.0

Euleriano: circuito: não | caminho: sim (graus ímpares: B, F)

Ordem topológica (DAG): X -> Y -> Z -> W
Bellman-Ford a partir de X: Y=3, Z=1, W=2
Grafo cíclico P->Q->R->P tem ciclo: sim
Ciclo negativo M->N->O->M: ciclo negativo
```

## 🌐 Servidor web

```bash
./target/release/ara321 serve   # http://127.0.0.1:3210
```

A página mostra o grafo demo em SVG (caminho mínimo destacado) e botões que chamam a API:

| Método | Rota | Retorno |
| --- | --- | --- |
| `GET` | `/` | Página com o grafo e os botões |
| `GET` | `/api/graph` | Grafo demo em JSON |
| `GET` | `/api/graph.svg` | SVG do grafo (`?path=A,C,B,...` destaca um caminho) |
| `GET` | `/api/shortest?from=A&to=G` | Distância e caminho mínimo |
| `GET` | `/api/traversal?algo=bfs&start=A` | Ordem de visita (`bfs` ou `dfs`) |
| `GET` | `/api/mst` | MST com peso total e arestas |
| `GET` | `/api/coloring` | Cores por vértice e total de cores |
| `GET` | `/api/centrality` | Grau, proximidade e intermediação |
| `GET` | `/api/eulerian` | Circuito, caminho e vértices de grau ímpar |

```bash
$ curl -s "http://127.0.0.1:3210/api/shortest?from=A&to=G"
{"from":"A","to":"G","distance":14,"path":["A","C","B","D","E","F","G"]}
```

## 🗂️ Estrutura do projeto

```text
Cargo.toml               pacote ara321 1.0.0, edition 2021, zero deps
src/
  main.rs                CLI: demo, shortest, mst, serve, --version
  graph.rs               Graph, grafo demo, DAG, JSON manual
  algorithms.rs          BFS, DFS, Dijkstra, Bellman-Ford, Floyd-Warshall,
                         Kruskal, Prim, topo, ciclos, componentes,
                         coloração, centralidades, euleriano
  svg.rs                 layout circular e renderização SVG
  web.rs                 servidor HTTP com std + API JSON
tests/
  cli_tests.rs           integração via subprocesso (CLI e HTTP real)
assets/                  logo.svg, graph.svg, demo.gif, print.png
tools/make_gifs.py       gera demo.gif e print.png com PIL
LICENSE                  licença MIT
CHANGELOG.md             histórico de versões
```

## ✅ Testes

```bash
cargo test
cargo build --release
./target/debug/ara321 demo
```

A suíte cobre a construção do grafo (aresta duplicada, não dirigido, peso NaN rejeitado), BFS/DFS, Dijkstra e Floyd-Warshall com os valores do demo, Bellman-Ford com aresta negativa e detecção de ciclo negativo, Kruskal e Prim com total 14, ordenação topológica válida e `None` no cíclico, componentes (1 no demo, 2 com nó isolado), coloração válida, centralidades com valores conferidos por força bruta independente, euleriano, SVG com todos os rótulos e pesos, e a API web rota a rota — incluindo o servidor HTTP real subido em teste.

## 🗺️ Roadmap

- Importar grafos de JSON e exportar resultados
- Fluxo máximo (Ford-Fulkerson) e emparelhamento
- Layout por forças no SVG, com arrastar de vértices
- Modo interativo: montar o grafo clicando no navegador

## 📄 Licença

MIT — veja [LICENSE](LICENSE).
