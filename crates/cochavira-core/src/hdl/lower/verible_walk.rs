//! Utilidades de recorrido del CST/AST exportado por Verible
//! (`verible-verilog-syntax --export_json --printtree`).
//!
//! IMPORTANTE — hallazgo real: la spec de arquitectura original (y un
//! borrador propio anterior) asumían que la instanciación de módulos se
//! marca con el tag "kModuleInstantiation". Se ejecutó el binario real
//! de Verible (v0.0-4137-ga207d621) sobre un fixture real y el tag
//! correcto es "kGateInstance", agrupado bajo "kInstantiationBase" junto
//! a un "kInstantiationType" hermano que da el nombre del módulo tipo.
//! Quien hubiera implementado la spec tal cual la recibió no habría
//! extraído ningún componente.

use serde_json::Value;

pub(crate) struct RawModule {
    pub(crate) name: String,
    pub(crate) instances: Vec<RawInstance>,
    pub(crate) net_names: Vec<String>,
}

pub(crate) struct RawInstance {
    pub(crate) instance_name: String,
    pub(crate) module_type: String,
    pub(crate) port_connections: Vec<(String, String)>,
}

/// Recorre el JSON completo (`{"<archivo>": {"tree": {...}}}`) y devuelve
/// todos los `kModuleDeclaration` encontrados, hoja o no.
pub(crate) fn collect_modules(root: &Value) -> Result<Vec<RawModule>, String> {
    let mut modules = Vec::new();
    let obj = root.as_object().ok_or("raíz de AST de Verible inesperada")?;
    for (_file, file_node) in obj {
        if let Some(tree) = file_node.get("tree") {
            walk_for_modules(tree, &mut modules);
        }
    }
    if modules.is_empty() {
        return Err("no se encontró ningún kModuleDeclaration en el AST de Verible".to_string());
    }
    Ok(modules)
}

fn walk_for_modules(node: &Value, out: &mut Vec<RawModule>) {
    if tag_of(node) == Some("kModuleDeclaration") {
        if let Some(name) = find_module_name(node) {
            out.push(RawModule {
                name,
                instances: collect_instances(node),
                net_names: collect_net_names(node),
            });
        }
    }
    for child in children_of(node) {
        walk_for_modules(child, out);
    }
}

fn find_module_name(module_decl: &Value) -> Option<String> {
    let header = find_first_by_tag(module_decl, "kModuleHeader")?;
    children_of(header).into_iter()
        .find(|c| tag_of(c) == Some("SymbolIdentifier"))
        .and_then(|c| c.get("text")).and_then(|t| t.as_str())
        .map(String::from)
}

fn collect_instances(module_decl: &Value) -> Vec<RawInstance> {
    let mut out = Vec::new();
    for base in find_all_by_tag(module_decl, "kInstantiationBase") {
        let Some(module_type) = find_instantiation_type(base) else { continue };
        for gate in find_all_by_tag(base, "kGateInstance") {
            let children = children_of(gate);
            let Some(instance_name) = children.first()
                .and_then(|n| n.get("text")).and_then(|t| t.as_str()) else { continue };
            let ports = find_all_by_tag(gate, "kActualNamedPort")
                .into_iter().filter_map(extract_named_port).collect();
            out.push(RawInstance {
                instance_name: instance_name.to_string(),
                module_type: module_type.clone(),
                port_connections: ports,
            });
        }
    }
    out
}

fn find_instantiation_type(base: &Value) -> Option<String> {
    let inst_type = find_first_by_tag(base, "kInstantiationType")?;
    let local_root = find_first_by_tag(inst_type, "kLocalRoot")?;
    let unqualified = find_first_by_tag(local_root, "kUnqualifiedId")?;
    children_of(unqualified).into_iter()
        .find(|c| tag_of(c) == Some("SymbolIdentifier"))
        .and_then(|c| c.get("text")).and_then(|t| t.as_str())
        .map(String::from)
}

fn extract_named_port(port: &Value) -> Option<(String, String)> {
    let children = children_of(port);
    let port_name = children.iter()
        .find(|c| tag_of(c) == Some("SymbolIdentifier"))
        .and_then(|c| c.get("text")).and_then(|t| t.as_str())?
        .to_string();
    let mut expr = String::new();
    if let Some(paren) = children.iter().rev().find(|c| tag_of(c) == Some("kParenGroup")) {
        collect_leaf_text(paren, &mut expr);
    }
    Some((port_name, expr))
}

fn collect_leaf_text(node: &Value, out: &mut String) {
    match tag_of(node) {
        Some("SymbolIdentifier") | Some("TK_DecNumber") => {
            if let Some(t) = node.get("text").and_then(|v| v.as_str()) { out.push_str(t); }
        }
        Some("[") => out.push('['),
        Some("]") => out.push(']'),
        _ => {}
    }
    for c in children_of(node) { collect_leaf_text(c, out); }
}

fn collect_net_names(module_decl: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for decl in find_all_by_tag(module_decl, "kNetDeclaration") {
        for v in find_all_by_tag(&decl, "kNetVariable") {
            if let Some(id) = children_of(&v).into_iter().find(|c| tag_of(c) == Some("SymbolIdentifier")) {
                if let Some(text) = id.get("text").and_then(|t| t.as_str()) {
                    out.push(text.to_string());
                }
            }
        }
    }
    out
}

fn tag_of(node: &Value) -> Option<&str> { node.get("tag").and_then(|t| t.as_str()) }

fn children_of(node: &Value) -> Vec<&Value> {
    node.get("children").and_then(|c| c.as_array())
        .map(|arr| arr.iter().filter(|v| !v.is_null()).collect())
        .unwrap_or_default()
}

fn find_first_by_tag<'a>(node: &'a Value, tag: &str) -> Option<&'a Value> {
    if tag_of(node) == Some(tag) { return Some(node); }
    for child in children_of(node) {
        if let Some(found) = find_first_by_tag(child, tag) { return Some(found); }
    }
    None
}

fn find_all_by_tag<'a>(node: &'a Value, tag: &str) -> Vec<&'a Value> {
    let mut out = Vec::new();
    find_all_by_tag_inner(node, tag, &mut out);
    out
}

fn find_all_by_tag_inner<'a>(node: &'a Value, tag: &str, out: &mut Vec<&'a Value>) {
    if tag_of(node) == Some(tag) { out.push(node); return; }
    for child in children_of(node) { find_all_by_tag_inner(child, tag, out); }
}
