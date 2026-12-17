
// nucleo.rs — local-history connection graph (pure, testable, stdlib only).
use crate::json::{escape, parse, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[derive(Debug, Clone)]
pub struct Node { pub id: String, pub label: String, pub kind: String, pub year: i64 }
pub struct Graph { pub name: String, pub nodes: Vec<Node>, pub edges: Vec<(String, String, String)>,
    pub adj: BTreeMap<String, BTreeSet<String>> }
pub fn build(input: &Value) -> Result<Graph, String> {
    let nodes_v = input.get("nodes").and_then(|v| v.as_arr()).ok_or("nodes must be an array")?;
    if nodes_v.is_empty() { return Err("nodes must be non-empty".into()); }
    let mut nodes = Vec::new(); let mut ids = BTreeSet::new();
    for nv in nodes_v {
        let id = nv.get("id").and_then(|v| v.as_str()).ok_or("every node needs id")?.to_string();
        if !ids.insert(id.clone()) { return Err(format!("duplicate node id: {id}")); }
        nodes.push(Node { label: nv.get("label").and_then(|v| v.as_str()).unwrap_or(&id).to_string(),
            kind: nv.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
            year: nv.get("year").and_then(|v| v.as_num()).unwrap_or(0.0) as i64, id });
    }
    let mut adj: BTreeMap<String, BTreeSet<String>> = ids.iter().map(|i| (i.clone(), BTreeSet::new())).collect();
    let mut edges = Vec::new(); let mut seen = BTreeSet::new();
    if let Some(evs) = input.get("edges").and_then(|v| v.as_arr()) {
        for ev in evs {
            let a = ev.get("a").and_then(|v| v.as_str()).ok_or("every edge needs a")?.to_string();
            let b = ev.get("b").and_then(|v| v.as_str()).ok_or("every edge needs b")?.to_string();
            if !ids.contains(&a) || !ids.contains(&b) { return Err(format!("edge references unknown node: {a}-{b}")); }
            if a == b { return Err(format!("self-loop not allowed: {a}")); }
            let key = if a < b { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) };
            if seen.insert(key) {
                adj.get_mut(&a).unwrap().insert(b.clone());
                adj.get_mut(&b).unwrap().insert(a.clone());
                edges.push((a, b, ev.get("relation").and_then(|v| v.as_str()).unwrap_or("").to_string()));
            }
        }
    }
    Ok(Graph { name: input.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(), nodes, edges, adj })
}
impl Graph {
    pub fn degree(&self, id: &str) -> usize { self.adj.get(id).map(|s| s.len()).unwrap_or(0) }
    pub fn hubs(&self) -> Vec<&Node> {
        let mut v: Vec<&Node> = self.nodes.iter().collect();
        v.sort_by(|x, y| self.degree(&y.id).cmp(&self.degree(&x.id)).then(x.id.cmp(&y.id)));
        v.into_iter().filter(|nd| self.degree(&nd.id) >= 3).collect()
    }
    pub fn isolated(&self) -> Vec<&Node> { self.nodes.iter().filter(|nd| self.degree(&nd.id) == 0).collect() }
    pub fn components(&self) -> Vec<Vec<String>> {
        let mut done = BTreeSet::new(); let mut out = Vec::new();
        for nd in &self.nodes {
            if done.contains(&nd.id) { continue; }
            let mut comp = Vec::new(); let mut q = VecDeque::from([nd.id.clone()]);
            done.insert(nd.id.clone());
            while let Some(cur) = q.pop_front() {
                comp.push(cur.clone());
                for nb in &self.adj[&cur] { if done.insert(nb.clone()) { q.push_back(nb.clone()); } }
            }
            comp.sort(); out.push(comp);
        }
        out.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b))); out
    }
    pub fn shortest_path(&self, from: &str, to: &str) -> Option<Vec<String>> {
        if !self.adj.contains_key(from) || !self.adj.contains_key(to) { return None; }
        let mut prev: BTreeMap<String, String> = BTreeMap::new();
        let mut q = VecDeque::from([from.to_string()]); prev.insert(from.into(), from.into());
        while let Some(cur) = q.pop_front() {
            if cur == to { break; }
            for nb in &self.adj[&cur] {
                if !prev.contains_key(nb) { prev.insert(nb.clone(), cur.clone()); q.push_back(nb.clone()); }
            }
        }
        if !prev.contains_key(to) { return None; }
        let mut path = vec![to.to_string()]; let mut cur = to.to_string();
        while cur != from { cur = prev[&cur].clone(); path.push(cur.clone()); }
        path.reverse(); Some(path)
    }
    pub fn triangles(&self) -> usize {
        let mut count = 0;
        for nd in &self.nodes {
            let nbs: Vec<&String> = self.adj[&nd.id].iter().filter(|x| *x > &nd.id).collect();
            for i in 0..nbs.len() { for j in i+1..nbs.len() {
                if self.adj[nbs[i]].contains(nbs[j]) { count += 1; } } }
        }
        count
    }
    pub fn cross_kind_edges(&self) -> usize {
        let kind: BTreeMap<&str, &str> = self.nodes.iter().map(|nd| (nd.id.as_str(), nd.kind.as_str())).collect();
        self.edges.iter().filter(|(a, b, _)| kind[a.as_str()] != kind[b.as_str()]).count()
    }
}
fn str_arr(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|s| escape(s)).collect::<Vec<_>>().join(","))
}
pub fn explore(input: &Value) -> Result<String, String> {
    let g = build(input)?;
    let mut ranked: Vec<&Node> = g.nodes.iter().collect();
    ranked.sort_by(|x, y| g.degree(&y.id).cmp(&g.degree(&x.id)).then(x.id.cmp(&y.id)));
    let hubs = g.hubs(); let isolated = g.isolated(); let comps = g.components();
    let from = input.get("from").and_then(|v| v.as_str()).unwrap_or("");
    let to = input.get("to").and_then(|v| v.as_str()).unwrap_or("");
    let path = if !from.is_empty() && !to.is_empty() { g.shortest_path(from, to) } else { None };
    let kinds: BTreeSet<&str> = g.nodes.iter().map(|nd| nd.kind.as_str()).collect();
    let oldest = g.nodes.iter().filter(|nd| nd.year > 0).min_by_key(|nd| nd.year);
    let mut curiosities: Vec<String> = Vec::new();
    if let Some(h) = hubs.first() { curiosities.push(format!("biggest hub: {} ({} connections)", h.label, g.degree(&h.id))); }
    for nd in &isolated { curiosities.push(format!("isolated curiosity: {} ({})", nd.label, nd.kind)); }
    if let Some(o) = oldest { curiosities.push(format!("oldest entity: {} ({})", o.label, o.year)); }
    if comps.len() > 1 { curiosities.push(format!("{} separate story islands", comps.len())); }
    let node_json = ranked.iter().map(|nd| format!(
        "{{\"id\":{},\"label\":{},\"kind\":{},\"year\":{},\"degree\":{}}}",
        escape(&nd.id), escape(&nd.label), escape(&nd.kind), nd.year, g.degree(&nd.id)))
        .collect::<Vec<_>>().join(",");
    let comp_json = comps.iter().map(|c| str_arr(c)).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"name\":{},\"entities\":{},\"connections\":{},\"kinds\":{},\"hubs\":{},\"isolated\":{},\"components\":[{}],\"componentCount\":{},\"triangles\":{},\"crossKindEdges\":{},\"ranked\":[{}],\"pathFrom\":{},\"pathTo\":{},\"shortestPath\":{},\"curiosities\":{}}}",
        escape(&g.name), g.nodes.len(), g.edges.len(), kinds.len(),
        str_arr(&hubs.iter().map(|nd| nd.id.clone()).collect::<Vec<_>>()),
        str_arr(&isolated.iter().map(|nd| nd.id.clone()).collect::<Vec<_>>()),
        comp_json, comps.len(), g.triangles(), g.cross_kind_edges(), node_json,
        escape(from), escape(to),
        path.as_ref().map(|p| str_arr(p)).unwrap_or_else(|| "null".into()),
        str_arr(&curiosities)))
}
pub fn explore_json(text: &str) -> Result<String, String> { explore(&parse(text)?) }
pub const DEMO_JSON: &str = include_str!("demo.json");
