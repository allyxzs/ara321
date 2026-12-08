//! Servidor web local (só std) — 127.0.0.1:3210.
//!
//! Rotas:
//! - `GET /` — página HTML com o grafo demo em SVG e botões de algoritmos
//! - `GET /api/graph` — grafo demo em JSON
//! - `GET /api/graph.svg` — SVG do grafo (`?path=A,C,B,...` destaca um caminho)
//! - `GET /api/shortest?from=A&to=G` — Dijkstra com caminho e distância
//! - `GET /api/traversal?algo=bfs|dfs&start=A` — ordem de visita
//! - `GET /api/mst` — árvore geradora mínima (Kruskal)
//! - `GET /api/coloring` — coloração gulosa
//! - `GET /api/centrality` — centralidades de grau, proximidade e intermediação
//! - `GET /api/eulerian` — veredito euleriano
//!
//! A função [`handle_request`] é pura e testável; o loop de accept
//! vive em [`serve`].

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::algorithms;
use crate::graph::{demo_graph, fmt_weight, json_escape};

/// Página HTML do Studio (embutida, sem arquivos externos).
const INDEX_HTML: &str = r##"<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 321 · Teoria dos Grafos</title>
<style>
*{box-sizing:border-box}
body{margin:0;background:#14101f;color:#e9e2f5;font-family:Inter,ui-sans-serif,system-ui,Arial,sans-serif}
header{padding:28px 32px 0}
header small{color:#a78bfa;letter-spacing:2px;font-weight:800;font-size:11px}
h1{font-family:Georgia,serif;font-size:40px;margin:8px 0 4px}
h1 em{color:#c9a9e9;font-style:normal}
p.sub{color:#9e8db2;margin:0 0 24px}
main{padding:0 32px 32px;max-width:1100px}
.card{background:#1e1830;border:1px solid #352b4d;border-radius:16px;padding:20px;margin-bottom:18px}
.card h2{margin:0 0 12px;font-size:18px;color:#d8c8f5}
.buttons{display:flex;flex-wrap:wrap;gap:8px}
button{background:#7c4dff;color:#fff;border:0;border-radius:9px;padding:11px 16px;font-weight:700;cursor:pointer}
button:hover{background:#6a3df0}
button.secondary{background:#2e2547;color:#d8c8f5}
input,select{background:#14101f;border:1px solid #453a5e;color:#e9e2f5;border-radius:9px;padding:10px 12px}
pre{background:#100c1a;border:1px solid #352b4d;border-radius:12px;padding:16px;overflow:auto;font-size:13px;line-height:1.5;min-height:60px}
img.graph{width:100%;max-width:640px;border-radius:12px}
footer{color:#6b5f80;font-size:12px;padding:0 32px 28px}
</style>
</head>
<body>
<header>
<small>ARA 321 · GRAPH THEORY AGENT · 1.0</small>
<h1>Cada vértice <em>conta uma história.</em></h1>
<p class="sub">Grafo demo: 7 nós, 11 arestas ponderadas. Explore os algoritmos abaixo — o resultado aparece em JSON.</p>
</header>
<main>
<section class="card">
<h2>Grafo demo</h2>
<img class="graph" src="/api/graph.svg?path=A,C,B,D,E,F,G" alt="Grafo demo com o caminho mínimo A-G destacado">
</section>
<section class="card">
<h2>Algoritmos</h2>
<div class="buttons">
<button onclick="call('/api/traversal?algo=bfs&amp;start=A')">BFS a partir de A</button>
<button onclick="call('/api/traversal?algo=dfs&amp;start=A')">DFS a partir de A</button>
<button onclick="call('/api/shortest?from=A&amp;to=G')">Dijkstra A → G</button>
<button onclick="call('/api/mst')">MST (Kruskal)</button>
<button onclick="call('/api/coloring')">Coloração gulosa</button>
<button onclick="call('/api/centrality')">Centralidades</button>
<button onclick="call('/api/eulerian')">Euleriano</button>
</div>
<p>
<label>De <input id="from" value="A" size="3"></label>
<label>Para <input id="to" value="G" size="3"></label>
<button class="secondary" onclick="call('/api/shortest?from='+encodeURIComponent(document.getElementById('from').value)+'&amp;to='+encodeURIComponent(document.getElementById('to').value))">Caminho mínimo</button>
</p>
<pre id="out">Clique em um algoritmo para ver o resultado.</pre>
</section>
<section class="card">
<h2>API</h2>
<pre>GET /api/graph        grafo demo em JSON
GET /api/graph.svg    SVG do grafo (?path=A,C,B,... destaca)
GET /api/shortest?from=A&amp;to=G
GET /api/traversal?algo=bfs&amp;start=A
GET /api/mst          GET /api/coloring
GET /api/centrality   GET /api/eulerian</pre>
</section>
</main>
<footer>ARA 321 · teoria dos grafos em Rust · rode local: cargo run -- serve</footer>
<script>
async function call(path){
  const el = document.getElementById('out');
  el.textContent = 'Carregando...';
  try {
    const r = await fetch(path);
    const t = await r.text();
    el.textContent = r.ok ? t : ('Erro ' + r.status + ': ' + t);
  } catch (e) { el.textContent = 'Falha: ' + e; }
}
</script>
</body>
</html>"##;

/// Decodifica `%XX` e `+` de um componente de query.
fn url_decode(s: &str) -> String {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| -> Option<u8> {
                    match b {
                        b'0'..=b'9' => Some(b - b'0'),
                        b'a'..=b'f' => Some(b - b'a' + 10),
                        b'A'..=b'F' => Some(b - b'A' + 10),
                        _ => None,
                    }
                };
                if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    out.push(h * 16 + l);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Separa caminho e query: ("/api/shortest", {"from": "A", "to": "G"}).
fn parse_path(raw: &str) -> (String, HashMap<String, String>) {
    let mut parts = raw.splitn(2, '?');
    let path = parts.next().unwrap_or("/").to_string();
    let mut query = HashMap::new();
    if let Some(q) = parts.next() {
        for pair in q.split('&') {
            if pair.is_empty() {
                continue;
            }
            let mut kv = pair.splitn(2, '=');
            let k = url_decode(kv.next().unwrap_or(""));
            let v = url_decode(kv.next().unwrap_or(""));
            query.insert(k, v);
        }
    }
    (path, query)
}

fn json_str_list(items: &[String]) -> String {
    let parts: Vec<String> = items.iter().map(|s| json_escape(s)).collect();
    format!("[{}]", parts.join(","))
}

fn json_f64(v: f64) -> String {
    if v.is_infinite() {
        "null".to_string()
    } else {
        fmt_weight(v)
    }
}

/// Atende uma requisição: (status, content-type, corpo).
/// Não toca em rede — é a parte testável do servidor.
pub fn handle_request(method: &str, raw_path: &str) -> (u16, &'static str, String) {
    if method != "GET" {
        return (405, "text/plain; charset=utf-8", "Método não permitido".to_string());
    }
    let (path, query) = parse_path(raw_path);
    let g = demo_graph();
    match path.as_str() {
        "/" => (200, "text/html; charset=utf-8", INDEX_HTML.to_string()),
        "/api/graph" => (200, "application/json", g.to_json()),
        "/api/graph.svg" => {
            let highlight: Option<Vec<String>> = query.get("path").map(|p| {
                p.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            });
            let svg = crate::svg::render_svg(&g, highlight.as_deref(), None);
            (200, "image/svg+xml", svg)
        }
        "/api/shortest" => {
            let from = query.get("from").cloned().unwrap_or_default();
            let to = query.get("to").cloned().unwrap_or_default();
            if from.is_empty() || to.is_empty() {
                return (400, "application/json", "{\"error\":\"from e to são obrigatórios\"}".to_string());
            }
            match algorithms::shortest_path(&g, &from, &to) {
                Some((path, dist)) => (
                    200,
                    "application/json",
                    format!(
                        "{{\"from\":{},\"to\":{},\"distance\":{},\"path\":{}}}",
                        json_escape(&from),
                        json_escape(&to),
                        json_f64(dist),
                        json_str_list(&path)
                    ),
                ),
                None => (
                    404,
                    "application/json",
                    "{\"error\":\"sem caminho ou nó inexistente\"}".to_string(),
                ),
            }
        }
        "/api/traversal" => {
            let algo = query.get("algo").cloned().unwrap_or_else(|| "bfs".to_string());
            let start = query.get("start").cloned().unwrap_or_else(|| "A".to_string());
            if !g.nodes().contains(&start) {
                return (400, "application/json", "{\"error\":\"nó inicial inexistente\"}".to_string());
            }
            let order = match algo.as_str() {
                "bfs" => algorithms::bfs(&g, &start),
                "dfs" => algorithms::dfs(&g, &start),
                _ => {
                    return (400, "application/json", "{\"error\":\"algo deve ser bfs ou dfs\"}".to_string());
                }
            };
            (
                200,
                "application/json",
                format!(
                    "{{\"algo\":{},\"start\":{},\"order\":{}}}",
                    json_escape(&algo),
                    json_escape(&start),
                    json_str_list(&order)
                ),
            )
        }
        "/api/mst" => {
            let (total, edges) = algorithms::kruskal(&g);
            let parts: Vec<String> = edges
                .iter()
                .map(|(a, b, w)| {
                    format!(
                        "{{\"from\":{},\"to\":{},\"weight\":{}}}",
                        json_escape(a),
                        json_escape(b),
                        json_f64(*w)
                    )
                })
                .collect();
            (
                200,
                "application/json",
                format!("{{\"total\":{},\"edges\":[{}]}}", json_f64(total), parts.join(",")),
            )
        }
        "/api/coloring" => {
            let colors = algorithms::greedy_coloring(&g);
            let num = colors.values().max().map(|m| m + 1).unwrap_or(0);
            let mut entries: Vec<String> = g
                .nodes()
                .iter()
                .map(|n| format!("{}:{}", json_escape(n), colors[n]))
                .collect();
            entries.sort();
            (
                200,
                "application/json",
                format!("{{\"colors\":{{{}}},\"num_colors\":{}}}", entries.join(","), num),
            )
        }
        "/api/centrality" => {
            let fmt_map = |m: &HashMap<String, f64>| -> String {
                let mut entries: Vec<String> = m
                    .iter()
                    .map(|(k, v)| format!("{}:{}", json_escape(k), json_f64(*v)))
                    .collect();
                entries.sort();
                format!("{{{}}}", entries.join(","))
            };
            (
                200,
                "application/json",
                format!(
                    "{{\"degree\":{},\"closeness\":{},\"betweenness\":{}}}",
                    fmt_map(&algorithms::degree_centrality(&g)),
                    fmt_map(&algorithms::closeness_centrality(&g)),
                    fmt_map(&algorithms::betweenness_centrality(&g))
                ),
            )
        }
        "/api/eulerian" => {
            let odd = algorithms::odd_degree_nodes(&g);
            (
                200,
                "application/json",
                format!(
                    "{{\"circuit\":{},\"path\":{},\"odd_degree_nodes\":{}}}",
                    algorithms::is_eulerian(&g),
                    algorithms::has_eulerian_path(&g),
                    json_str_list(&odd)
                ),
            )
        }
        _ => (404, "application/json", "{\"error\":\"rota desconhecida\"}".to_string()),
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    }
}

fn handle_connection(mut stream: std::net::TcpStream) {
    let mut buf = [0u8; 8192];
    let n = match stream.read(&mut buf) {
        Ok(n) => n,
        Err(_) => return,
    };
    let text = String::from_utf8_lossy(&buf[..n]);
    let mut lines = text.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("/");
    let (status, content_type, body) = handle_request(method, raw_path);
    let response = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        reason(status),
        content_type,
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
}

/// Sobe o servidor em 127.0.0.1:port e serve para sempre.
/// Imprime o endereço real (com porta 0, a porta efêmera escolhida).
pub fn serve(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let addr = listener.local_addr()?;
    println!("ARA 321 — servidor em http://{}", addr);
    println!("Pressione Ctrl+C para encerrar.");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                std::thread::spawn(move || handle_connection(stream));
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_returns_html() {
        let (status, ct, body) = handle_request("GET", "/");
        assert_eq!(status, 200);
        assert!(ct.starts_with("text/html"));
        assert!(body.contains("ARA 321"));
        assert!(body.contains("/api/graph.svg"));
    }

    #[test]
    fn api_graph_returns_json() {
        let (status, ct, body) = handle_request("GET", "/api/graph");
        assert_eq!(status, 200);
        assert!(ct.contains("application/json"));
        assert!(body.contains("\"nodes\""));
        assert!(body.contains("\"A\""));
    }

    #[test]
    fn api_graph_svg_returns_svg() {
        let (status, ct, body) = handle_request("GET", "/api/graph.svg");
        assert_eq!(status, 200);
        assert!(ct.contains("image/svg+xml"));
        assert!(body.contains("<svg"));
        for n in ["A", "B", "C", "D", "E", "F", "G"] {
            assert!(body.contains(&format!(">{}<", n)));
        }
    }

    #[test]
    fn api_shortest_a_to_g() {
        let (status, _, body) = handle_request("GET", "/api/shortest?from=A&to=G");
        assert_eq!(status, 200);
        assert!(body.contains("\"distance\":14"));
        assert!(body.contains("\"A\",\"C\",\"B\",\"D\",\"E\",\"F\",\"G\""));
    }

    #[test]
    fn api_shortest_missing_param_is_400() {
        let (status, _, _) = handle_request("GET", "/api/shortest?from=A");
        assert_eq!(status, 400);
    }

    #[test]
    fn api_shortest_unknown_node_is_404() {
        let (status, _, _) = handle_request("GET", "/api/shortest?from=A&to=Z");
        assert_eq!(status, 404);
    }

    #[test]
    fn api_traversal_bfs_and_dfs() {
        let (status, _, bfs) = handle_request("GET", "/api/traversal?algo=bfs&start=A");
        assert_eq!(status, 200);
        assert!(bfs.contains("\"A\",\"B\",\"C\",\"D\",\"E\",\"F\",\"G\""));
        let (status, _, dfs) = handle_request("GET", "/api/traversal?algo=dfs&start=A");
        assert_eq!(status, 200);
        assert!(dfs.contains("\"A\",\"B\",\"C\",\"D\",\"E\",\"F\",\"G\""));
    }

    #[test]
    fn api_traversal_bad_algo_is_400() {
        let (status, _, _) = handle_request("GET", "/api/traversal?algo=x&start=A");
        assert_eq!(status, 400);
    }

    #[test]
    fn api_mst_total_is_14() {
        let (status, _, body) = handle_request("GET", "/api/mst");
        assert_eq!(status, 200);
        assert!(body.contains("\"total\":14"));
    }

    #[test]
    fn api_coloring_has_3_colors() {
        let (status, _, body) = handle_request("GET", "/api/coloring");
        assert_eq!(status, 200);
        assert!(body.contains("\"num_colors\":3"));
    }

    #[test]
    fn api_centrality_contains_all_nodes() {
        let (status, _, body) = handle_request("GET", "/api/centrality");
        assert_eq!(status, 200);
        assert!(body.contains("\"degree\""));
        assert!(body.contains("\"betweenness\""));
        assert!(body.contains("\"C\""));
    }

    #[test]
    fn api_eulerian_verdict() {
        let (status, _, body) = handle_request("GET", "/api/eulerian");
        assert_eq!(status, 200);
        assert!(body.contains("\"circuit\":false"));
        assert!(body.contains("\"path\":true"));
        assert!(body.contains("\"B\",\"F\""));
    }

    #[test]
    fn unknown_route_is_404() {
        let (status, _, _) = handle_request("GET", "/api/nada");
        assert_eq!(status, 404);
    }

    #[test]
    fn post_is_405() {
        let (status, _, _) = handle_request("POST", "/");
        assert_eq!(status, 405);
    }
}
