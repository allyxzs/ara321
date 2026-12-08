//! Renderização SVG do grafo — função pura e testável.
//!
//! Layout circular: os nós ficam sobre um círculo e as arestas são
//! linhas com o peso no meio. Um caminho pode ser destacado em verde
//! e nós visitados, em roxo.

use std::collections::HashSet;

use crate::graph::{fmt_weight, Graph};

/// Posição (x, y) de cada nó no layout circular.
pub fn layout_positions(graph: &Graph, width: f64, height: f64) -> Vec<(String, f64, f64)> {
    let n = graph.nodes().len();
    let cx = width / 2.0;
    let cy = height / 2.0;
    let radius = (width.min(height) / 2.0 - 50.0).max(30.0);
    graph
        .nodes()
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let angle = -std::f64::consts::FRAC_PI_2 + 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            (
                name.clone(),
                cx + radius * angle.cos(),
                cy + radius * angle.sin(),
            )
        })
        .collect()
}

/// Renderiza o grafo como SVG.
///
/// - `highlight_path`: caminho destacado em verde (lista de nós em ordem);
/// - `visited`: nós marcados em roxo.
pub fn render_svg(
    graph: &Graph,
    highlight_path: Option<&[String]>,
    visited: Option<&[String]>,
) -> String {
    let width = 600.0;
    let height = 440.0;
    let positions = layout_positions(graph, width, height);
    let pos = |name: &str| -> (f64, f64) {
        positions
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, x, y)| (*x, *y))
            .unwrap_or((width / 2.0, height / 2.0))
    };

    // Arestas do caminho destacado, nos dois sentidos.
    let mut path_edges: HashSet<(String, String)> = HashSet::new();
    if let Some(path) = highlight_path {
        for pair in path.windows(2) {
            path_edges.insert((pair[0].clone(), pair[1].clone()));
            path_edges.insert((pair[1].clone(), pair[0].clone()));
        }
    }
    let visited_set: HashSet<String> = visited
        .map(|v| v.iter().cloned().collect())
        .unwrap_or_default();
    let path_set: HashSet<String> = highlight_path
        .map(|p| p.iter().cloned().collect())
        .unwrap_or_default();

    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"Grafo\">",
        width as i64, height as i64, width as i64, height as i64
    ));
    out.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#1b1829\"/>");

    // Arestas (primeiro, para ficarem atrás dos nós).
    for (from, to, w) in graph.edges() {
        let (x1, y1) = pos(from);
        let (x2, y2) = pos(to);
        let highlighted = path_edges.contains(&(from.clone(), to.clone()));
        let (stroke, sw) = if highlighted {
            ("#00c853", "4")
        } else {
            ("#6b5f80", "2")
        };
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{}\"/>",
            x1, y1, x2, y2, stroke, sw
        ));
        let mx = (x1 + x2) / 2.0;
        let my = (y1 + y2) / 2.0;
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#c9a9e9\" font-family=\"Arial\" font-size=\"13\" text-anchor=\"middle\">{}</text>",
            mx,
            my - 5.0,
            fmt_weight(*w)
        ));
    }

    // Nós.
    for (name, x, y) in &positions {
        let fill = if path_set.contains(name) {
            "#00c853"
        } else if visited_set.contains(name) {
            "#7c4dff"
        } else {
            "#2b2542"
        };
        out.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"22\" fill=\"{}\" stroke=\"#a78bfa\" stroke-width=\"2\"/>",
            x, y, fill
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#ffffff\" font-family=\"Arial\" font-size=\"16\" font-weight=\"bold\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>",
            x,
            y + 1.0,
            name
        ));
    }
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::demo_graph;

    #[test]
    fn svg_contains_all_node_labels() {
        let g = demo_graph();
        let svg = render_svg(&g, None, None);
        for n in ["A", "B", "C", "D", "E", "F", "G"] {
            assert!(svg.contains(&format!(">{}<", n)), "falta o nó {}", n);
        }
    }

    #[test]
    fn svg_contains_edge_weights() {
        let g = demo_graph();
        let svg = render_svg(&g, None, None);
        // Pesos das arestas A-B (4), A-C (2) e F-G (1) aparecem.
        assert!(svg.contains(">4<"));
        assert!(svg.contains(">2<"));
        assert!(svg.contains(">1<"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn svg_highlights_path_in_green() {
        let g = demo_graph();
        let path = vec![
            "A".to_string(),
            "C".to_string(),
            "B".to_string(),
            "D".to_string(),
            "E".to_string(),
            "F".to_string(),
            "G".to_string(),
        ];
        let svg = render_svg(&g, Some(&path), None);
        assert!(svg.contains("stroke=\"#00c853\""));
    }

    #[test]
    fn svg_marks_visited_in_purple() {
        let g = demo_graph();
        let visited = vec!["A".to_string(), "B".to_string()];
        let svg = render_svg(&g, None, Some(&visited));
        assert!(svg.contains("fill=\"#7c4dff\""));
    }

    #[test]
    fn layout_has_one_position_per_node() {
        let g = demo_graph();
        let pos = layout_positions(&g, 600.0, 440.0);
        assert_eq!(pos.len(), 7);
        assert_eq!(pos[0].0, "A");
    }
}
