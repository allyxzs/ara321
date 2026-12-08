//! Algoritmos de teoria dos grafos — funções puras sobre [`Graph`].
//!
//! Busca (BFS/DFS), caminho mais curto (Dijkstra, Bellman-Ford,
//! Floyd-Warshall), árvore geradora mínima (Kruskal, Prim), ordenação
//! topológica, detecção de ciclos, componentes conexos, coloração
//! gulosa, centralidades e verificação de euleriano.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use crate::graph::Graph;

/// Ordem dos vizinhos: a ordem de inserção da lista de adjacência.
fn neighbors_of<'a>(graph: &'a Graph, node: &str) -> &'a [(String, f64)] {
    graph.neighbors(node)
}

/// Busca em largura a partir de `start`. Vizinhos na ordem de inserção.
pub fn bfs(graph: &Graph, start: &str) -> Vec<String> {
    let mut visited: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    if !graph.nodes().contains(&start.to_string()) {
        return visited;
    }
    let mut queue: VecDeque<String> = VecDeque::new();
    seen.insert(start.to_string());
    queue.push_back(start.to_string());
    while let Some(node) = queue.pop_front() {
        visited.push(node.clone());
        for (next, _) in neighbors_of(graph, &node) {
            if seen.insert(next.clone()) {
                queue.push_back(next.clone());
            }
        }
    }
    visited
}

/// Busca em profundidade (recursiva) a partir de `start`.
pub fn dfs(graph: &Graph, start: &str) -> Vec<String> {
    let mut visited: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    if graph.nodes().contains(&start.to_string()) {
        dfs_visit(graph, start, &mut seen, &mut visited);
    }
    visited
}

fn dfs_visit(graph: &Graph, node: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    seen.insert(node.to_string());
    out.push(node.to_string());
    for (next, _) in neighbors_of(graph, node) {
        if !seen.contains(next) {
            dfs_visit(graph, next, seen, out);
        }
    }
}

/// Item da fila de prioridade do Dijkstra (menor distância primeiro).
#[derive(Debug, Clone, PartialEq)]
struct DistNode {
    dist: f64,
    node: String,
}

impl Eq for DistNode {}

impl PartialOrd for DistNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        // Ordem invertida: BinaryHeap é max-heap, queremos min-heap.
        other
            .dist
            .partial_cmp(&self.dist)
            .map(|o| o.then_with(|| other.node.cmp(&self.node)))
    }
}

impl Ord for DistNode {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap_or(Ordering::Equal)
    }
}

/// Dijkstra: distâncias mínimas e predecessores a partir de `start`.
///
/// Nós inalcançáveis ficam com distância `f64::INFINITY`.
/// Não usar com pesos negativos (veja [`bellman_ford`]).
pub fn dijkstra(
    graph: &Graph,
    start: &str,
) -> (HashMap<String, f64>, HashMap<String, Option<String>>) {
    let mut dist: HashMap<String, f64> = HashMap::new();
    let mut prev: HashMap<String, Option<String>> = HashMap::new();
    for n in graph.nodes() {
        dist.insert(n.clone(), f64::INFINITY);
        prev.insert(n.clone(), None);
    }
    if !dist.contains_key(start) {
        return (dist, prev);
    }
    dist.insert(start.to_string(), 0.0);
    let mut heap = BinaryHeap::new();
    heap.push(DistNode {
        dist: 0.0,
        node: start.to_string(),
    });
    while let Some(DistNode { dist: d, node }) = heap.pop() {
        if d > dist[&node] {
            continue;
        }
        for (next, w) in neighbors_of(graph, &node) {
            let nd = d + *w;
            if nd < dist[next] {
                dist.insert(next.clone(), nd);
                prev.insert(next.clone(), Some(node.clone()));
                heap.push(DistNode {
                    dist: nd,
                    node: next.clone(),
                });
            }
        }
    }
    (dist, prev)
}

/// Menor caminho entre `from` e `to`: (caminho, distância).
/// `None` se algum dos nós não existir ou não houver caminho.
pub fn shortest_path(graph: &Graph, from: &str, to: &str) -> Option<(Vec<String>, f64)> {
    let (dist, prev) = dijkstra(graph, from);
    let d = *dist.get(to)?;
    if d.is_infinite() {
        return None;
    }
    let mut path = vec![to.to_string()];
    let mut cur = to.to_string();
    while let Some(Some(p)) = prev.get(&cur) {
        path.push(p.clone());
        cur = p.clone();
    }
    path.reverse();
    Some((path, d))
}

/// Bellman-Ford: aceita pesos negativos, detecta ciclo negativo.
///
/// `Err("ciclo negativo")` quando um ciclo negativo é alcançável.
pub fn bellman_ford(
    graph: &Graph,
    start: &str,
) -> Result<(HashMap<String, f64>, HashMap<String, Option<String>>), String> {
    let mut dist: HashMap<String, f64> = HashMap::new();
    let mut prev: HashMap<String, Option<String>> = HashMap::new();
    for n in graph.nodes() {
        dist.insert(n.clone(), f64::INFINITY);
        prev.insert(n.clone(), None);
    }
    if !dist.contains_key(start) {
        return Ok((dist, prev));
    }
    dist.insert(start.to_string(), 0.0);
    let n = graph.node_count();
    // Relaxa todas as arestas (via adjacência) n-1 vezes.
    for _ in 0..n.saturating_sub(1) {
        let mut changed = false;
        for u in graph.nodes() {
            let du = dist[u];
            if du.is_infinite() {
                continue;
            }
            for (v, w) in neighbors_of(graph, u) {
                if du + *w < dist[v] {
                    dist.insert(v.clone(), du + *w);
                    prev.insert(v.clone(), Some(u.clone()));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    // Mais uma passada: se ainda relaxar, há ciclo negativo.
    for u in graph.nodes() {
        let du = dist[u];
        if du.is_infinite() {
            continue;
        }
        for (v, w) in neighbors_of(graph, u) {
            if du + *w < dist[v] {
                return Err("ciclo negativo".to_string());
            }
        }
    }
    Ok((dist, prev))
}

/// Floyd-Warshall: distância mínima entre todos os pares de nós.
pub fn floyd_warshall(graph: &Graph) -> HashMap<(String, String), f64> {
    let nodes = graph.nodes();
    let mut d: HashMap<(String, String), f64> = HashMap::new();
    for a in nodes {
        for b in nodes {
            let v = if a == b {
                0.0
            } else {
                graph.edge_weight(a, b).unwrap_or(f64::INFINITY)
            };
            d.insert((a.clone(), b.clone()), v);
        }
    }
    for k in nodes {
        for i in nodes {
            for j in nodes {
                let via = d[&(i.clone(), k.clone())] + d[&(k.clone(), j.clone())];
                let entry = d.get_mut(&(i.clone(), j.clone())).unwrap();
                if via < *entry {
                    *entry = via;
                }
            }
        }
    }
    d
}

/// Union-Find para o Kruskal.
struct UnionFind {
    parent: HashMap<String, String>,
    rank: HashMap<String, usize>,
}

impl UnionFind {
    fn new(nodes: &[String]) -> Self {
        let mut parent = HashMap::new();
        let mut rank = HashMap::new();
        for n in nodes {
            parent.insert(n.clone(), n.clone());
            rank.insert(n.clone(), 0);
        }
        UnionFind { parent, rank }
    }

    fn find(&mut self, x: &str) -> String {
        let p = self.parent[x].clone();
        if p == x {
            return p;
        }
        let root = self.find(&p);
        self.parent.insert(x.to_string(), root.clone());
        root
    }

    /// Une os conjuntos; devolve `true` se estavam separados.
    fn union(&mut self, a: &str, b: &str) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        let (ra_rank, rb_rank) = (self.rank[&ra], self.rank[&rb]);
        if ra_rank < rb_rank {
            self.parent.insert(ra, rb);
        } else if ra_rank > rb_rank {
            self.parent.insert(rb, ra);
        } else {
            self.parent.insert(rb, ra.clone());
            *self.rank.get_mut(&ra).unwrap() += 1;
        }
        true
    }
}

/// Kruskal: (peso total, arestas da MST na ordem escolhida).
/// Em grafos desconexos devolve a floresta geradora mínima.
pub fn kruskal(graph: &Graph) -> (f64, Vec<(String, String, f64)>) {
    let mut edges: Vec<(usize, &(String, String, f64))> =
        graph.edges().iter().enumerate().collect();
    edges.sort_by(|(ia, a), (ib, b)| {
        a.2.partial_cmp(&b.2)
            .unwrap_or(Ordering::Equal)
            .then_with(|| ia.cmp(ib))
    });
    let mut uf = UnionFind::new(graph.nodes());
    let mut total = 0.0;
    let mut mst = Vec::new();
    for (_, (u, v, w)) in edges {
        if uf.union(u, v) {
            total += *w;
            mst.push((u.clone(), v.clone(), *w));
        }
    }
    (total, mst)
}

/// Prim a partir de `start`: (peso total, arestas da MST).
/// Cobre apenas o componente alcançável a partir de `start`.
pub fn prim(graph: &Graph, start: &str) -> (f64, Vec<(String, String, f64)>) {
    if !graph.nodes().contains(&start.to_string()) {
        return (0.0, Vec::new());
    }
    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(start.to_string());
    let mut heap: BinaryHeap<DistNode> = BinaryHeap::new();
    // Reaproveita DistNode guardando "de|para" no campo node.
    for (next, w) in neighbors_of(graph, start) {
        heap.push(DistNode {
            dist: *w,
            node: format!("{}|{}", start, next),
        });
    }
    let mut total = 0.0;
    let mut mst = Vec::new();
    while let Some(DistNode { dist: w, node }) = heap.pop() {
        let mut parts = node.splitn(2, '|');
        let from = parts.next().unwrap_or("").to_string();
        let to = parts.next().unwrap_or("").to_string();
        if visited.contains(&to) {
            continue;
        }
        visited.insert(to.clone());
        total += w;
        mst.push((from.clone(), to.clone(), w));
        for (next, nw) in neighbors_of(graph, &to) {
            if !visited.contains(next) {
                heap.push(DistNode {
                    dist: *nw,
                    node: format!("{}|{}", to, next),
                });
            }
        }
    }
    (total, mst)
}

/// Ordenação topológica (Kahn, ordem determinística).
/// `None` se o grafo tiver ciclo.
pub fn topological_sort(graph: &Graph) -> Option<Vec<String>> {
    let mut indeg: HashMap<String, usize> = HashMap::new();
    for n in graph.nodes() {
        indeg.insert(n.clone(), 0);
    }
    for (_, to, _) in graph.edges() {
        *indeg.get_mut(to).unwrap() += 1;
    }
    let mut queue: VecDeque<String> = VecDeque::new();
    for n in graph.nodes() {
        if indeg[n] == 0 {
            queue.push_back(n.clone());
        }
    }
    let mut order = Vec::new();
    while let Some(n) = queue.pop_front() {
        order.push(n.clone());
        for (next, _) in neighbors_of(graph, &n) {
            let d = indeg.get_mut(next).unwrap();
            *d -= 1;
            if *d == 0 {
                queue.push_back(next.clone());
            }
        }
    }
    if order.len() == graph.node_count() {
        Some(order)
    } else {
        None
    }
}

/// Detecta ciclo: dirigido via coloração DFS; não dirigido via DFS
/// com o pai ignorado.
pub fn has_cycle(graph: &Graph) -> bool {
    if graph.directed {
        // 0 = branco, 1 = cinza, 2 = preto.
        let mut color: HashMap<String, u8> = HashMap::new();
        for n in graph.nodes() {
            color.insert(n.clone(), 0);
        }
        for n in graph.nodes() {
            if color[n] == 0 && dfs_cycle_directed(graph, n, &mut color) {
                return true;
            }
        }
        false
    } else {
        let mut seen: HashSet<String> = HashSet::new();
        for n in graph.nodes() {
            if !seen.contains(n) && dfs_cycle_undirected(graph, n, None, &mut seen) {
                return true;
            }
        }
        false
    }
}

fn dfs_cycle_directed(graph: &Graph, node: &str, color: &mut HashMap<String, u8>) -> bool {
    color.insert(node.to_string(), 1);
    for (next, _) in neighbors_of(graph, node) {
        match color[next] {
            1 => return true,
            0 => {
                if dfs_cycle_directed(graph, next, color) {
                    return true;
                }
            }
            _ => {}
        }
    }
    color.insert(node.to_string(), 2);
    false
}

fn dfs_cycle_undirected(
    graph: &Graph,
    node: &str,
    parent: Option<&str>,
    seen: &mut HashSet<String>,
) -> bool {
    seen.insert(node.to_string());
    for (next, _) in neighbors_of(graph, node) {
        if Some(next.as_str()) == parent {
            continue;
        }
        if seen.contains(next) {
            return true;
        }
        if dfs_cycle_undirected(graph, next, Some(node), seen) {
            return true;
        }
    }
    false
}

/// Adjacência não dirigida (vale também para grafos dirigidos).
fn undirected_neighbors(graph: &Graph, node: &str) -> Vec<String> {
    let mut out: Vec<String> = neighbors_of(graph, node)
        .iter()
        .map(|(n, _)| n.clone())
        .collect();
    for (from, to, _) in graph.edges() {
        if to == node && !out.contains(from) {
            out.push(from.clone());
        }
    }
    out
}

/// Componentes conexos (para grafos dirigidos, o componente
/// fracamente conexo). Cada componente é uma lista de nós.
pub fn connected_components(graph: &Graph) -> Vec<Vec<String>> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut comps = Vec::new();
    for n in graph.nodes() {
        if seen.contains(n) {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        seen.insert(n.clone());
        queue.push_back(n.clone());
        while let Some(cur) = queue.pop_front() {
            comp.push(cur.clone());
            for next in undirected_neighbors(graph, &cur) {
                if seen.insert(next.clone()) {
                    queue.push_back(next);
                }
            }
        }
        comps.push(comp);
    }
    comps
}

/// Coloração gulosa na ordem de inserção dos nós: menor cor livre.
/// Devolve mapa nó -> cor (0, 1, 2, ...).
pub fn greedy_coloring(graph: &Graph) -> HashMap<String, usize> {
    let mut colors: HashMap<String, usize> = HashMap::new();
    for n in graph.nodes() {
        let used: HashSet<usize> = undirected_neighbors(graph, n)
            .iter()
            .filter_map(|nb| colors.get(nb).copied())
            .collect();
        let mut c = 0;
        while used.contains(&c) {
            c += 1;
        }
        colors.insert(n.clone(), c);
    }
    colors
}

/// Centralidade de grau: grau / (n - 1). Grafo com 1 nó -> 0.
pub fn degree_centrality(graph: &Graph) -> HashMap<String, f64> {
    let n = graph.node_count();
    let denom = if n > 1 { (n - 1) as f64 } else { 1.0 };
    graph
        .nodes()
        .iter()
        .map(|node| {
            let c = if n > 1 {
                graph.degree(node) as f64 / denom
            } else {
                0.0
            };
            (node.clone(), c)
        })
        .collect()
}

/// Centralidade de proximidade: (n - 1) / soma das distâncias.
/// Nós isolados ficam com 0.
pub fn closeness_centrality(graph: &Graph) -> HashMap<String, f64> {
    let n = graph.node_count();
    let mut out = HashMap::new();
    for node in graph.nodes() {
        let (dist, _) = dijkstra(graph, node);
        let mut sum = 0.0;
        let mut reachable = 0usize;
        for (other, d) in &dist {
            if other != node && d.is_finite() {
                sum += *d;
                reachable += 1;
            }
        }
        let c = if sum > 0.0 && n > 1 {
            reachable as f64 / sum
        } else {
            0.0
        };
        out.insert(node.clone(), c);
    }
    out
}

/// Intermediação exata (algoritmo de Brandes com Dijkstra).
/// Conta, para cada par não ordenado (s, t), a fração dos caminhos
/// mínimos que passa pelo vértice.
pub fn betweenness_centrality(graph: &Graph) -> HashMap<String, f64> {
    let nodes = graph.nodes();
    let mut cb: HashMap<String, f64> = nodes.iter().map(|n| (n.clone(), 0.0)).collect();
    for s in nodes {
        // Dijkstra a partir de s, guardando predecessores e nº de caminhos.
        let mut dist: HashMap<String, f64> = HashMap::new();
        let mut sigma: HashMap<String, f64> = HashMap::new();
        let mut pred: HashMap<String, Vec<String>> = HashMap::new();
        for n in nodes {
            dist.insert(n.clone(), f64::INFINITY);
            sigma.insert(n.clone(), 0.0);
            pred.insert(n.clone(), Vec::new());
        }
        dist.insert(s.clone(), 0.0);
        sigma.insert(s.clone(), 1.0);
        let mut heap = BinaryHeap::new();
        heap.push(DistNode {
            dist: 0.0,
            node: s.clone(),
        });
        let mut stack: Vec<String> = Vec::new();
        while let Some(DistNode { dist: d, node: v }) = heap.pop() {
            if d > dist[&v] {
                continue;
            }
            stack.push(v.clone());
            for (w, weight) in neighbors_of(graph, &v) {
                let nd = d + *weight;
                if nd < dist[w] - 1e-12 {
                    dist.insert(w.clone(), nd);
                    heap.push(DistNode {
                        dist: nd,
                        node: w.clone(),
                    });
                    sigma.insert(w.clone(), sigma[&v]);
                    pred.insert(w.clone(), vec![v.clone()]);
                } else if (nd - dist[w]).abs() <= 1e-12 {
                    *sigma.get_mut(w).unwrap() += sigma[&v];
                    pred.get_mut(w).unwrap().push(v.clone());
                }
            }
        }
        let mut delta: HashMap<String, f64> =
            nodes.iter().map(|n| (n.clone(), 0.0)).collect();
        while let Some(w) = stack.pop() {
            for v in pred[&w].clone() {
                let contrib = (sigma[&v] / sigma[&w]) * (1.0 + delta[&w]);
                *delta.get_mut(&v).unwrap() += contrib;
            }
            if &w != s {
                *cb.get_mut(&w).unwrap() += delta[&w];
            }
        }
    }
    // Cada par não ordenado foi contado duas vezes (s->t e t->s).
    for v in cb.values_mut() {
        *v /= 2.0;
    }
    cb
}

/// Vértices de grau ímpar (não dirigido), na ordem de inserção.
pub fn odd_degree_nodes(graph: &Graph) -> Vec<String> {
    graph
        .nodes()
        .iter()
        .filter(|n| graph.degree(n) % 2 == 1)
        .cloned()
        .collect()
}

/// Tem circuito euleriano? (não dirigido, conexo, todos os graus pares)
pub fn is_eulerian(graph: &Graph) -> bool {
    if graph.directed || graph.node_count() == 0 {
        return false;
    }
    let non_isolated: Vec<&String> = graph
        .nodes()
        .iter()
        .filter(|n| graph.degree(n) > 0)
        .collect();
    if non_isolated.is_empty() {
        return false;
    }
    let comps = connected_components(graph);
    let main = comps
        .iter()
        .filter(|c| c.iter().any(|n| graph.degree(n) > 0))
        .count();
    main == 1 && odd_degree_nodes(graph).is_empty()
}

/// Tem caminho euleriano? (não dirigido, conexo, 0 ou 2 graus ímpares)
pub fn has_eulerian_path(graph: &Graph) -> bool {
    if graph.directed || graph.node_count() == 0 {
        return false;
    }
    let comps = connected_components(graph);
    let main = comps
        .iter()
        .filter(|c| c.iter().any(|n| graph.degree(n) > 0))
        .count();
    if main != 1 {
        return false;
    }
    let odd = odd_degree_nodes(graph).len();
    odd == 0 || odd == 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{
        cyclic_graph, demo_dag, demo_graph, negative_cycle_graph,
    };

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn bfs_demo_order() {
        let g = demo_graph();
        assert_eq!(bfs(&g, "A"), vec!["A", "B", "C", "D", "E", "F", "G"]);
    }

    #[test]
    fn bfs_unknown_start_is_empty() {
        let g = demo_graph();
        assert!(bfs(&g, "Z").is_empty());
    }

    #[test]
    fn dfs_demo_order() {
        let g = demo_graph();
        assert_eq!(dfs(&g, "A"), vec!["A", "B", "C", "D", "E", "F", "G"]);
    }

    #[test]
    fn dijkstra_demo_a_to_g_is_14() {
        let g = demo_graph();
        let (path, dist) = shortest_path(&g, "A", "G").expect("há caminho");
        assert!(approx(dist, 14.0));
        assert_eq!(path, vec!["A", "C", "B", "D", "E", "F", "G"]);
    }

    #[test]
    fn dijkstra_distances_from_a() {
        let g = demo_graph();
        let (dist, _) = dijkstra(&g, "A");
        assert!(approx(dist["A"], 0.0));
        assert!(approx(dist["B"], 3.0));
        assert!(approx(dist["C"], 2.0));
        assert!(approx(dist["D"], 8.0));
        assert!(approx(dist["E"], 10.0));
        assert!(approx(dist["F"], 13.0));
        assert!(approx(dist["G"], 14.0));
    }

    #[test]
    fn shortest_path_unknown_node_is_none() {
        let g = demo_graph();
        assert!(shortest_path(&g, "A", "Z").is_none());
        assert!(shortest_path(&g, "Z", "G").is_none());
    }

    #[test]
    fn bellman_ford_dag_with_negative_edge() {
        let g = demo_dag();
        let (dist, _) = bellman_ford(&g, "X").expect("sem ciclo negativo");
        assert!(approx(dist["X"], 0.0));
        assert!(approx(dist["Y"], 3.0));
        assert!(approx(dist["Z"], 1.0));
        assert!(approx(dist["W"], 2.0));
    }

    #[test]
    fn bellman_ford_detects_negative_cycle() {
        let g = negative_cycle_graph();
        let err = bellman_ford(&g, "M").expect_err("deveria detectar o ciclo");
        assert!(err.contains("ciclo negativo"));
    }

    #[test]
    fn floyd_warshall_demo_a_to_g_is_14() {
        let g = demo_graph();
        let d = floyd_warshall(&g);
        assert!(approx(d[&("A".to_string(), "G".to_string())], 14.0));
        assert!(approx(d[&("A".to_string(), "A".to_string())], 0.0));
        assert!(approx(d[&("B".to_string(), "E".to_string())], 7.0));
    }

    #[test]
    fn floyd_warshall_dag_x_to_w_is_2() {
        let g = demo_dag();
        let d = floyd_warshall(&g);
        assert!(approx(d[&("X".to_string(), "W".to_string())], 2.0));
        assert!(d[&("W".to_string(), "X".to_string())].is_infinite());
    }

    #[test]
    fn kruskal_demo_total_is_14() {
        let g = demo_graph();
        let (total, edges) = kruskal(&g);
        assert!(approx(total, 14.0));
        assert_eq!(edges.len(), 6);
        // Soma dos pesos das arestas escolhidas confere.
        let sum: f64 = edges.iter().map(|(_, _, w)| *w).sum();
        assert!(approx(sum, 14.0));
    }

    #[test]
    fn prim_demo_total_is_14() {
        let g = demo_graph();
        let (total, edges) = prim(&g, "A");
        assert!(approx(total, 14.0));
        assert_eq!(edges.len(), 6);
    }

    #[test]
    fn topological_sort_dag_is_valid() {
        let g = demo_dag();
        let order = topological_sort(&g).expect("DAG tem ordem");
        assert_eq!(order.len(), 4);
        let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
        assert!(pos("X") < pos("Y"));
        assert!(pos("X") < pos("Z"));
        assert!(pos("Y") < pos("Z"));
        assert!(pos("Y") < pos("W"));
        assert!(pos("Z") < pos("W"));
    }

    #[test]
    fn topological_sort_cyclic_is_none() {
        let g = cyclic_graph();
        assert!(topological_sort(&g).is_none());
    }

    #[test]
    fn has_cycle_cases() {
        assert!(has_cycle(&cyclic_graph()));
        assert!(!has_cycle(&demo_dag()));
        // O demo tem triângulos (A-B-C-A), logo tem ciclo.
        assert!(has_cycle(&demo_graph()));
        let mut tree = Graph::new(false);
        tree.add_edge("A", "B", 1.0);
        tree.add_edge("B", "C", 1.0);
        assert!(!has_cycle(&tree));
    }

    #[test]
    fn connected_components_demo_is_one() {
        let g = demo_graph();
        let comps = connected_components(&g);
        assert_eq!(comps.len(), 1);
        assert_eq!(comps[0].len(), 7);
    }

    #[test]
    fn connected_components_with_isolated_node() {
        let mut g = demo_graph();
        g.add_node("H");
        let comps = connected_components(&g);
        assert_eq!(comps.len(), 2);
    }

    #[test]
    fn greedy_coloring_demo_is_valid() {
        let g = demo_graph();
        let colors = greedy_coloring(&g);
        for (a, b, _) in g.edges() {
            assert_ne!(colors[a], colors[b], "aresta {}-{} com mesma cor", a, b);
        }
        let max_color = *colors.values().max().unwrap();
        assert_eq!(max_color, 2); // 3 cores no total
        assert_eq!(colors["A"], 0);
        assert_eq!(colors["B"], 1);
        assert_eq!(colors["C"], 2);
    }

    #[test]
    fn degree_centrality_values() {
        let g = demo_graph();
        let c = degree_centrality(&g);
        assert!(approx(c["C"], 4.0 / 6.0));
        assert!(approx(c["A"], 2.0 / 6.0));
        assert!(approx(c["B"], 3.0 / 6.0));
    }

    #[test]
    fn closeness_centrality_values() {
        let g = demo_graph();
        let c = closeness_centrality(&g);
        assert!(approx(c["A"], 6.0 / 50.0));
        assert!(approx(c["C"], 6.0 / 40.0));
        assert!(approx(c["D"], 6.0 / 32.0));
    }

    #[test]
    fn betweenness_centrality_values() {
        let g = demo_graph();
        let c = betweenness_centrality(&g);
        assert!(approx(c["A"], 0.0));
        assert!(approx(c["G"], 0.0));
        assert!(approx(c["B"], 8.0));
        assert!(approx(c["C"], 5.0));
        assert!(approx(c["D"], 9.0));
        assert!(approx(c["E"], 8.0));
        assert!(approx(c["F"], 5.0));
    }

    #[test]
    fn eulerian_demo_has_path_but_no_circuit() {
        let g = demo_graph();
        assert!(!is_eulerian(&g));
        assert!(has_eulerian_path(&g));
        assert_eq!(odd_degree_nodes(&g), vec!["B", "F"]);
    }

    #[test]
    fn eulerian_triangle_has_circuit() {
        let mut g = Graph::new(false);
        g.add_edge("A", "B", 1.0);
        g.add_edge("B", "C", 1.0);
        g.add_edge("C", "A", 1.0);
        assert!(is_eulerian(&g));
        assert!(has_eulerian_path(&g));
    }
}
