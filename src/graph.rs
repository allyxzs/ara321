//! Grafo com nós nomeados e arestas ponderadas.
//!
//! O grafo guarda os nós na ordem de inserção e as arestas como foram
//! adicionadas. Em grafos não dirigidos, cada aresta é registrada nos
//! dois sentidos na lista de adjacência, mas uma única vez na lista
//! de arestas.

use std::collections::HashMap;

/// Um grafo dirigido ou não dirigido, com arestas ponderadas.
#[derive(Debug, Clone)]
pub struct Graph {
    /// `true` para grafos dirigidos, `false` para não dirigidos.
    pub directed: bool,
    /// Nós na ordem em que foram inseridos.
    nodes: Vec<String>,
    /// Adjacência: nó -> lista de (vizinho, peso), na ordem de inserção.
    adj: HashMap<String, Vec<(String, f64)>>,
    /// Arestas na ordem em que foram adicionadas: (origem, destino, peso).
    edges: Vec<(String, String, f64)>,
}

impl Graph {
    /// Cria um grafo vazio.
    pub fn new(directed: bool) -> Self {
        Graph {
            directed,
            nodes: Vec::new(),
            adj: HashMap::new(),
            edges: Vec::new(),
        }
    }

    /// Adiciona um nó, se ainda não existir.
    pub fn add_node(&mut self, name: &str) {
        if !self.adj.contains_key(name) {
            self.nodes.push(name.to_string());
            self.adj.insert(name.to_string(), Vec::new());
        }
    }

    /// Adiciona uma aresta ponderada.
    ///
    /// Em grafos não dirigidos a aresta é registrada nos dois sentidos.
    /// Panics se `weight` for NaN (peso inválido).
    pub fn add_edge(&mut self, from: &str, to: &str, weight: f64) {
        assert!(!weight.is_nan(), "peso NaN não é permitido");
        self.add_node(from);
        self.add_node(to);
        self.adj.get_mut(from).unwrap().push((to.to_string(), weight));
        if !self.directed {
            self.adj.get_mut(to).unwrap().push((from.to_string(), weight));
        }
        self.edges.push((from.to_string(), to.to_string(), weight));
    }

    /// Nós do grafo, na ordem de inserção.
    pub fn nodes(&self) -> &[String] {
        &self.nodes
    }

    /// Número de nós.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Vizinhos de um nó, com os pesos, na ordem de inserção.
    /// Devolve uma lista vazia se o nó não existir.
    pub fn neighbors(&self, node: &str) -> &[(String, f64)] {
        match self.adj.get(node) {
            Some(list) => list.as_slice(),
            None => &[],
        }
    }

    /// Arestas na ordem em que foram adicionadas.
    pub fn edges(&self) -> &[(String, String, f64)] {
        &self.edges
    }

    /// Número de arestas (cada aresta não dirigida conta uma vez).
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Grau de um nó (em grafos dirigidos, grau de saída + grau de entrada).
    pub fn degree(&self, node: &str) -> usize {
        let out = self.neighbors(node).len();
        if self.directed {
            let inn: usize = self
                .edges
                .iter()
                .filter(|(_, to, _)| to == node)
                .count();
            out + inn
        } else {
            out
        }
    }

    /// Peso da aresta direta `from -> to`, se existir.
    pub fn edge_weight(&self, from: &str, to: &str) -> Option<f64> {
        self.neighbors(from)
            .iter()
            .find(|(n, _)| n == to)
            .map(|(_, w)| *w)
    }

    /// Serialização JSON manual (sem serde): um objeto com `directed`,
    /// `nodes` e `edges`.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\"directed\":");
        out.push_str(if self.directed { "true" } else { "false" });
        out.push_str(",\"nodes\":[");
        for (i, n) in self.nodes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&json_escape(n));
        }
        out.push_str("],\"edges\":[");
        for (i, (from, to, w)) in self.edges.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"from\":{},\"to\":{},\"weight\":{}}}",
                json_escape(from),
                json_escape(to),
                fmt_weight(*w)
            ));
        }
        out.push_str("]}");
        out
    }
}

/// Escapa uma string para JSON (aspas, barra invertida e controles).
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Formata um peso como número JSON: `4` em vez de `4.0` quando inteiro.
pub fn fmt_weight(w: f64) -> String {
    if w == w.trunc() && w.abs() < 1e15 {
        format!("{}", w as i64)
    } else {
        format!("{}", w)
    }
}

/// Grafo demo fixo da ARA 321 (não dirigido e ponderado).
///
/// Nós A–G; arestas: A-B 4, A-C 2, B-C 1, B-D 5, C-D 8, C-E 10,
/// D-E 2, D-F 6, E-F 3, E-G 7, F-G 1.
///
/// Valores conhecidos: Dijkstra A→G = 14 pelo caminho
/// A-C-B-D-E-F-G; MST com peso total 14; grafo conexo (1 componente).
pub fn demo_graph() -> Graph {
    let mut g = Graph::new(false);
    for n in ["A", "B", "C", "D", "E", "F", "G"] {
        g.add_node(n);
    }
    for (a, b, w) in [
        ("A", "B", 4.0),
        ("A", "C", 2.0),
        ("B", "C", 1.0),
        ("B", "D", 5.0),
        ("C", "D", 8.0),
        ("C", "E", 10.0),
        ("D", "E", 2.0),
        ("D", "F", 6.0),
        ("E", "F", 3.0),
        ("E", "G", 7.0),
        ("F", "G", 1.0),
    ] {
        g.add_edge(a, b, w);
    }
    g
}

/// DAG dirigido pequeno, com uma aresta negativa sem ciclo negativo.
///
/// X→Y 3, X→Z 2, Y→Z -2, Y→W 4, Z→W 1.
/// Bellman-Ford a partir de X: Y=3, Z=1, W=2.
/// Ordenações topológicas válidas: X, Y, Z, W ou X, Z, Y, W.
pub fn demo_dag() -> Graph {
    let mut g = Graph::new(true);
    for n in ["X", "Y", "Z", "W"] {
        g.add_node(n);
    }
    g.add_edge("X", "Y", 3.0);
    g.add_edge("X", "Z", 2.0);
    g.add_edge("Y", "Z", -2.0);
    g.add_edge("Y", "W", 4.0);
    g.add_edge("Z", "W", 1.0);
    g
}

/// Grafo dirigido com ciclo: P→Q→R→P.
pub fn cyclic_graph() -> Graph {
    let mut g = Graph::new(true);
    for n in ["P", "Q", "R"] {
        g.add_node(n);
    }
    g.add_edge("P", "Q", 1.0);
    g.add_edge("Q", "R", 1.0);
    g.add_edge("R", "P", 1.0);
    g
}

/// Grafo dirigido com ciclo negativo: M→N 1, N→O -2, O→M -2 (soma -3).
pub fn negative_cycle_graph() -> Graph {
    let mut g = Graph::new(true);
    for n in ["M", "N", "O"] {
        g.add_node(n);
    }
    g.add_edge("M", "N", 1.0);
    g.add_edge("N", "O", -2.0);
    g.add_edge("O", "M", -2.0);
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_graph_is_empty() {
        let g = Graph::new(false);
        assert_eq!(g.node_count(), 0);
        assert_eq!(g.edge_count(), 0);
        assert!(g.nodes().is_empty());
    }

    #[test]
    fn add_node_does_not_duplicate() {
        let mut g = Graph::new(false);
        g.add_node("A");
        g.add_node("A");
        assert_eq!(g.node_count(), 1);
        assert_eq!(g.nodes(), ["A"]);
    }

    #[test]
    fn undirected_edge_is_bidirectional() {
        let mut g = Graph::new(false);
        g.add_edge("A", "B", 4.0);
        assert_eq!(g.neighbors("A"), [("B".to_string(), 4.0)]);
        assert_eq!(g.neighbors("B"), [("A".to_string(), 4.0)]);
        assert_eq!(g.edge_count(), 1);
    }

    #[test]
    fn directed_edge_is_one_way() {
        let mut g = Graph::new(true);
        g.add_edge("A", "B", 4.0);
        assert_eq!(g.neighbors("A").len(), 1);
        assert!(g.neighbors("B").is_empty());
        assert_eq!(g.edge_count(), 1);
    }

    #[test]
    fn demo_graph_shape() {
        let g = demo_graph();
        assert_eq!(g.node_count(), 7);
        assert_eq!(g.edge_count(), 11);
        assert_eq!(g.edge_weight("A", "B"), Some(4.0));
        assert_eq!(g.edge_weight("B", "A"), Some(4.0));
        assert_eq!(g.degree("C"), 4);
        assert_eq!(g.degree("A"), 2);
    }

    #[test]
    #[should_panic(expected = "NaN")]
    fn nan_weight_is_rejected() {
        let mut g = Graph::new(false);
        g.add_edge("A", "B", f64::NAN);
    }

    #[test]
    fn to_json_contains_nodes_and_edges() {
        let g = demo_graph();
        let json = g.to_json();
        assert!(json.contains("\"directed\":false"));
        assert!(json.contains("\"A\""));
        assert!(json.contains("\"weight\":4"));
    }

    #[test]
    fn neighbors_of_unknown_node_is_empty() {
        let g = demo_graph();
        assert!(g.neighbors("Z").is_empty());
    }
}
