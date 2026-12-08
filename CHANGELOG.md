# Changelog — ARA 321

Todas as mudanças relevantes do projeto, em ordem cronológica inversa.

## 1.0.0 — 2026-12-08

Primeira versão estável: agente de teoria dos grafos em Rust, com CLI,
servidor web local e visualização SVG.

### Grafo

- Grafo com nós nomeados e arestas ponderadas (peso `f64`, negativos
  permitidos onde faz sentido), dirigido e não dirigido.
- Grafo demo fixo (A–G, 11 arestas) e DAG dirigido com aresta negativa
  para os exemplos e testes.
- Serialização JSON manual (sem serde).

### Algoritmos

- Busca: BFS e DFS.
- Caminho mais curto: Dijkstra, Bellman-Ford (detecta ciclo negativo)
  e Floyd-Warshall.
- Árvore geradora mínima: Kruskal e Prim.
- Ordenação topológica (Kahn) e detecção de ciclos.
- Componentes conexos e coloração gulosa.
- Centralidades: grau, proximidade e intermediação exata (Brandes).
- Verificação de euleriano (circuito e caminho).

### CLI

- `--version`, `demo` (padrão), `shortest <DE> <PARA>`, `mst` e
  `serve [--port 3210]`, sem dependências externas.

### Web

- Servidor HTTP em `127.0.0.1:3210` com std (`TcpListener`).
- Página com o grafo demo em SVG e botões que chamam a API.
- API JSON: `/api/graph`, `/api/graph.svg`, `/api/shortest`,
  `/api/traversal`, `/api/mst`, `/api/coloring`, `/api/centrality`,
  `/api/eulerian`.

### Testes / CI

- Mais de 40 testes: unitários por módulo e integração via subprocesso
  (CLI e servidor HTTP real).
- CI com toolchain Rust estável: `cargo test`, `cargo build --release`
  e smoke test do `demo`.
