//! ARA 321 — agente de teoria dos grafos em Rust.
//!
//! CLI sem dependências externas:
//! - `ara321 --version` — imprime a versão
//! - `ara321` ou `ara321 demo` — relatório completo no grafo demo
//! - `ara321 shortest <DE> <PARA>` — Dijkstra no grafo demo
//! - `ara321 mst` — árvore geradora mínima do grafo demo
//! - `ara321 serve [--port 3210]` — servidor web local

mod algorithms;
mod graph;
mod svg;
mod web;

use std::process::ExitCode;

use algorithms::*;
use graph::{cyclic_graph, demo_dag, demo_graph, negative_cycle_graph};

const VERSION: &str = "1.0.0";

fn print_usage() {
    println!("ARA 321 {VERSION} — agente de teoria dos grafos");
    println!();
    println!("Uso:");
    println!("  ara321                  relatório demo (padrão)");
    println!("  ara321 demo             relatório completo no grafo demo");
    println!("  ara321 shortest <DE> <PARA>   caminho mínimo (Dijkstra)");
    println!("  ara321 mst              árvore geradora mínima (Kruskal)");
    println!("  ara321 serve [--port 3210]    servidor web em 127.0.0.1");
    println!("  ara321 --version        imprime a versão");
    println!("  ara321 --help           esta ajuda");
}

fn join_arrow(items: &[String]) -> String {
    items.join(" -> ")
}

/// Relatório completo no grafo demo fixo.
fn cmd_demo() -> ExitCode {
    let g = demo_graph();
    println!("ARA 321 — Teoria dos Grafos (demo)");
    println!(
        "Grafo demo: {} nós, {} arestas (não dirigido, ponderado)",
        g.node_count(),
        g.edge_count()
    );
    println!();

    let bfs_order = bfs(&g, "A");
    println!("BFS a partir de A: {}", join_arrow(&bfs_order));
    let dfs_order = dfs(&g, "A");
    println!("DFS a partir de A: {}", join_arrow(&dfs_order));
    println!();

    match shortest_path(&g, "A", "G") {
        Some((path, dist)) => {
            println!(
                "Dijkstra A -> G: {} ({})",
                fmt_dist(dist),
                join_arrow(&path)
            );
        }
        None => println!("Dijkstra A -> G: sem caminho"),
    }
    let fw = floyd_warshall(&g);
    println!(
        "Floyd-Warshall A -> G: {}",
        fmt_dist(fw[&("A".to_string(), "G".to_string())])
    );

    let (mst_total, mst_edges) = kruskal(&g);
    println!("MST (Kruskal): peso total {}", fmt_dist(mst_total));
    for (a, b, w) in &mst_edges {
        println!("  {} - {} ({})", a, b, fmt_dist(*w));
    }
    let (prim_total, _) = prim(&g, "A");
    println!("MST (Prim): peso total {}", fmt_dist(prim_total));
    println!();

    let comps = connected_components(&g);
    println!("Componentes conexos: {}", comps.len());
    println!(
        "Tem ciclo: {}",
        if has_cycle(&g) { "sim" } else { "não" }
    );
    println!();

    let colors = greedy_coloring(&g);
    let num_colors = colors.values().max().map(|m| m + 1).unwrap_or(0);
    let mut color_list: Vec<String> = g
        .nodes()
        .iter()
        .map(|n| format!("{}={}", n, colors[n]))
        .collect();
    color_list.sort();
    println!(
        "Coloração gulosa ({} cores): {}",
        num_colors,
        color_list.join(", ")
    );
    println!();

    let degree = degree_centrality(&g);
    let mut deg_list: Vec<(String, f64)> = degree.into_iter().collect();
    deg_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let deg_str: Vec<String> = deg_list
        .iter()
        .map(|(n, v)| format!("{}={:.2}", n, v))
        .collect();
    println!("Centralidade de grau: {}", deg_str.join(", "));

    let close = closeness_centrality(&g);
    let mut clo_list: Vec<(String, f64)> = close.into_iter().collect();
    clo_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let clo_str: Vec<String> = clo_list
        .iter()
        .map(|(n, v)| format!("{}={:.4}", n, v))
        .collect();
    println!("Centralidade de proximidade: {}", clo_str.join(", "));

    let betw = betweenness_centrality(&g);
    let mut bet_list: Vec<(String, f64)> = betw.into_iter().collect();
    bet_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let bet_str: Vec<String> = bet_list
        .iter()
        .map(|(n, v)| format!("{}={:.1}", n, v))
        .collect();
    println!("Centralidade de intermediação: {}", bet_str.join(", "));
    println!();

    let odd = odd_degree_nodes(&g);
    println!(
        "Euleriano: circuito: {} | caminho: {} (graus ímpares: {})",
        if is_eulerian(&g) { "sim" } else { "não" },
        if has_eulerian_path(&g) { "sim" } else { "não" },
        if odd.is_empty() {
            "nenhum".to_string()
        } else {
            odd.join(", ")
        }
    );
    println!();

    // O DAG dirigido, para topologia e Bellman-Ford.
    let dag = demo_dag();
    match topological_sort(&dag) {
        Some(order) => println!("Ordem topológica (DAG): {}", join_arrow(&order)),
        None => println!("Ordem topológica (DAG): há ciclo"),
    }
    match bellman_ford(&dag, "X") {
        Ok((dist, _)) => {
            println!(
                "Bellman-Ford a partir de X: Y={}, Z={}, W={}",
                fmt_dist(dist["Y"]),
                fmt_dist(dist["Z"]),
                fmt_dist(dist["W"])
            );
        }
        Err(e) => println!("Bellman-Ford: {}", e),
    }

    // Casos de ciclo: um dirigido cíclico e um com ciclo negativo.
    let cyclic = cyclic_graph();
    println!(
        "Grafo cíclico P->Q->R->P tem ciclo: {}",
        if has_cycle(&cyclic) { "sim" } else { "não" }
    );
    match bellman_ford(&negative_cycle_graph(), "M") {
        Ok(_) => println!("Ciclo negativo M->N->O->M: não detectado"),
        Err(e) => println!("Ciclo negativo M->N->O->M: {}", e),
    }
    ExitCode::SUCCESS
}

/// Formata distância: `14` em vez de `14.0` quando inteira.
fn fmt_dist(d: f64) -> String {
    graph::fmt_weight(d)
}

fn cmd_shortest(from: &str, to: &str) -> ExitCode {
    let g = demo_graph();
    if !g.nodes().contains(&from.to_string()) {
        eprintln!("erro: nó inexistente: {}", from);
        return ExitCode::from(1);
    }
    if !g.nodes().contains(&to.to_string()) {
        eprintln!("erro: nó inexistente: {}", to);
        return ExitCode::from(1);
    }
    match shortest_path(&g, from, to) {
        Some((path, dist)) => {
            println!(
                "Caminho mínimo {} -> {}: {} ({})",
                from,
                to,
                fmt_dist(dist),
                join_arrow(&path)
            );
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("erro: sem caminho entre {} e {}", from, to);
            ExitCode::from(1)
        }
    }
}

fn cmd_mst() -> ExitCode {
    let g = demo_graph();
    let (total, edges) = kruskal(&g);
    println!("MST (Kruskal): peso total {}", fmt_dist(total));
    for (a, b, w) in &edges {
        println!("  {} - {} ({})", a, b, fmt_dist(*w));
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return cmd_demo();
    }
    match args[0].as_str() {
        "--version" => {
            println!("ARA 321 {VERSION}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" => {
            print_usage();
            ExitCode::SUCCESS
        }
        "demo" => cmd_demo(),
        "mst" => cmd_mst(),
        "shortest" => {
            if args.len() < 3 {
                eprintln!("uso: ara321 shortest <DE> <PARA>");
                return ExitCode::from(2);
            }
            cmd_shortest(&args[1], &args[2])
        }
        "serve" => {
            let mut port: u16 = 3210;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--port" && i + 1 < args.len() {
                    match args[i + 1].parse::<u16>() {
                        Ok(p) => port = p,
                        Err(_) => {
                            eprintln!("erro: porta inválida: {}", args[i + 1]);
                            return ExitCode::from(2);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("erro: argumento desconhecido: {}", args[i]);
                    return ExitCode::from(2);
                }
            }
            match web::serve(port) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("erro: não foi possível iniciar o servidor: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        other => {
            eprintln!("erro: comando desconhecido: {}", other);
            print_usage();
            ExitCode::from(2)
        }
    }
}
