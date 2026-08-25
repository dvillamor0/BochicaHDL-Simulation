use serde_json::Value;

/// Internal wrapper over the AST JSON exportado por
/// `verible-verilog-syntax --export_json --printtree`.
///
/// Reemplaza al wrapper de `sv_parser::SyntaxTree` (retirado, ver
/// Cargo.toml) — Verible pasa a ser la única fuente de verdad para
/// parsing HDL (plan v2, sección 1). Este tipo nunca sale de la capa HDL.
pub(crate) struct SvAst {
    json: Value,
}

impl SvAst {
    pub(crate) fn new(json: Value) -> Self {
        Self { json }
    }

    pub(crate) fn json(&self) -> &Value {
        &self.json
    }
}
